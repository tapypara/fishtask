import { Application, Container, Graphics, MeshPlane, Text, TextStyle } from 'pixi.js';
import type { OceanThemeId, TaskItem } from '../types';
import { getPresetFishTexture, loadCustomFishTexture } from './fishTexture';

interface Swimmer {
  task: TaskItem;
  root: Container;
  meshWrap: Container;
  mesh: MeshPlane;
  origPos: Float32Array;
  meshW: number;
  x: number;
  y: number;
  vx: number;
  vy: number;
  dir: number;          // current swim direction: 1 (right) or -1 (left)
  pendingDir: number;   // requested new direction (waits until pitch is level before turning)
  turnFromDir: number;  // direction at start of turn
  turnProgress: number; // 0..1 train-car turn progress (1 = not turning)
  pitch: number;        // current swim tilt angle (can tilt up/down while cruising, levels to 0 to turn)
  targetY: number;      // vertical cruising target
  cruiseSpeed: number;
  baseScale: number;
  phase: number;
  turnCooldown: number; // seconds before considering a voluntary turn
  burstTimer: number;
  hovered: boolean;
}

interface Bubble {
  gfx: Graphics;
  speed: number;
  wobble: number;
  temporary?: boolean;
  life?: number;
}

interface Plankton {
  gfx: Graphics;
  vx: number;
  vy: number;
  phase: number;
}

interface KelpStrand {
  gfx: Graphics;
  baseX: number;
  baseY: number;
  segments: number;
  segLen: number;
  color: number;
  phase: number;
}

interface ThemePalette {
  top: number;
  mid: number;
  bottom: number;
  reefFar: number;
  reefNear: number;
  sandBack: number;
  sandFront: number;
  kelp1: number;
  kelp2: number;
  rayColor: number;
  rayAlpha: number;
  moteColor: number;
}

interface BgFish {
  gfx: Graphics;
  vx: number;
  baseY: number;
  phase: number;
}

const THEMES: Record<Exclude<OceanThemeId, 'clear'>, ThemePalette> = {
  reef: {
    top: 0x74e1f7, mid: 0x1c8ec2, bottom: 0x073b63,
    reefFar: 0x14658c, reefNear: 0x0e4c70,
    sandBack: 0xd4ba82, sandFront: 0xf2dda6,
    kelp1: 0x2eb872, kelp2: 0x1b8a5a,
    rayColor: 0xe6fbff, rayAlpha: 0.16, moteColor: 0xe8fdff,
  },
  coral: {
    top: 0x62d0ee, mid: 0x2084b8, bottom: 0x0a4469,
    reefFar: 0x16648f, reefNear: 0x124f75,
    sandBack: 0xcab075, sandFront: 0xe6cf96,
    kelp1: 0x2ca56f, kelp2: 0x1f8058,
    rayColor: 0xffffff, rayAlpha: 0.14, moteColor: 0xd9f9ff,
  },
  deep: {
    top: 0x1f5f87, mid: 0x0f3454, bottom: 0x05182b,
    reefFar: 0x0b2944, reefNear: 0x081f36,
    sandBack: 0x3b4d5e, sandFront: 0x52677a,
    kelp1: 0x1e756c, kelp2: 0x155754,
    rayColor: 0x8fd6ff, rayAlpha: 0.08, moteColor: 0x79e2ff,
  },
  night: {
    top: 0x18254d, mid: 0x0c1433, bottom: 0x040717,
    reefFar: 0x0b122e, reefNear: 0x070c21,
    sandBack: 0x252d47, sandFront: 0x353f5e,
    kelp1: 0x2e857a, kelp2: 0x205f66,
    rayColor: 0x99b8ff, rayAlpha: 0.06, moteColor: 0x8ef5e4,
  },
  sunset: {
    top: 0xff9b6a, mid: 0x94487e, bottom: 0x1e2554,
    reefFar: 0x452d63, reefNear: 0x2d1e47,
    sandBack: 0x9e7468, sandFront: 0xc99c7c,
    kelp1: 0x357d6e, kelp2: 0x245955,
    rayColor: 0xffe0a3, rayAlpha: 0.12, moteColor: 0xffe4b8,
  },
};

function formatTime(iso: string): string {
  const parts = iso.split('T');
  return parts[1]?.slice(0, 5) ?? iso;
}

export class TankEngine {
  private app: Application;
  private bgLayer = new Container();
  private kelpLayer = new Container();
  private moteLayer = new Container();
  private bubbleLayer = new Container();
  private fishLayer = new Container();

  private swimmers: Swimmer[] = [];
  private bubbles: Bubble[] = [];
  private motes: Plankton[] = [];
  private kelps: KelpStrand[] = [];
  private rays: Graphics[] = [];
  private bgFishes: BgFish[] = [];
  private causticBar: Graphics | null = null;
  private sandCaustics: Graphics | null = null;
  private aeratorTimer = 0;

  private theme: OceanThemeId = 'reef';
  private miniMode = false;
  private highlightedTaskId: string | null = null;
  private elapsed = 0;
  private mouseX = -999;
  private mouseY = -999;
  private onSelectFish: (task: TaskItem) => void;
  private destroyed = false;
  private lastTasks: TaskItem[] = [];
  private customImages: Record<string, string> = {};

  constructor(onSelectFish: (task: TaskItem) => void) {
    this.app = new Application();
    this.onSelectFish = onSelectFish;
  }

  async mount(
    host: HTMLElement,
    tasks: TaskItem[],
    theme: OceanThemeId = 'coral',
    options?: { miniMode?: boolean },
  ) {
    this.theme = theme;
    this.miniMode = Boolean(options?.miniMode);
    await this.app.init({
      resizeTo: host,
      antialias: true,
      backgroundAlpha: 0,
      resolution: window.devicePixelRatio || 1,
      autoDensity: true,
    });

    if (this.destroyed) {
      this.app.destroy(true);
      return;
    }

    // Cap Mini Tank at 30 FPS to keep CPU/GPU super light when sitting in the corner!
    if (this.miniMode) {
      this.app.ticker.maxFPS = 30;
    }

    host.appendChild(this.app.canvas);
    this.app.stage.addChild(
      this.bgLayer,
      this.kelpLayer,
      this.moteLayer,
      this.bubbleLayer,
      this.fishLayer,
    );

    if (!this.miniMode) {
      // Interactive water: bubble burst on empty water click
      this.app.stage.eventMode = 'static';
      this.app.stage.hitArea = this.app.screen;
      this.app.stage.on('pointermove', (e) => {
        this.mouseX = e.global.x;
        this.mouseY = e.global.y;
      });
      this.app.stage.on('pointertap', (e) => {
        if (e.target === this.app.stage) {
          this.spawnBubbleBurst(e.global.x, e.global.y);
        }
      });

      this.buildBackground();
      this.buildMotes();
      this.buildBubbles();
    }

    await this.setTasks(tasks);

    this.app.ticker.add((ticker) => this.update(ticker.deltaTime));
    window.addEventListener('resize', this.handleResize);
    document.addEventListener('visibilitychange', this.handleVisibility);
  }

  setHighlightTask(taskId: string | null) {
    this.highlightedTaskId = taskId;
  }

  private handleVisibility = () => {
    if (this.destroyed) return;
    if (document.hidden) {
      this.app.ticker.stop();
    } else {
      this.app.ticker.start();
    }
  };

  private handleResize = () => {
    if (!this.destroyed && !this.miniMode) {
      this.app.stage.hitArea = this.app.screen;
      this.buildBackground();
    }
  };

  setTheme(theme: OceanThemeId) {
    this.theme = theme;
    this.buildBackground();
    this.buildMotes();
  }

  setCustomFishImages(map: Record<string, string>) {
    this.customImages = map;
  }

  private buildBackground() {
    this.bgLayer.removeChildren();
    this.kelpLayer.removeChildren();
    this.rays = [];
    this.kelps = [];
    this.bgFishes = [];
    this.causticBar = null;
    this.sandCaustics = null;

    // Transparent mode: NO ocean background, NO sand, NO kelp — only swimming fish & bubbles!
    if (this.theme === 'clear') {
      return;
    }

    const w = this.app.screen.width;
    const h = this.app.screen.height;
    const pal = THEMES[this.theme];
    const isReef = this.theme === 'reef';

    // 1. Multi-band deep water gradient
    const bands = 24;
    const bg = new Graphics();
    for (let i = 0; i < bands; i++) {
      const t = i / (bands - 1);
      const col =
        t < 0.5
          ? this.lerpColor(pal.top, pal.mid, t * 2)
          : this.lerpColor(pal.mid, pal.bottom, (t - 0.5) * 2);
      bg.rect(0, Math.floor((h / bands) * i), w, Math.ceil(h / bands) + 2);
      bg.fill(col);
    }
    this.bgLayer.addChild(bg);

    // 2. Shimmering surface caustic ribbon
    this.causticBar = new Graphics();
    this.bgLayer.addChild(this.causticBar);

    // 3. Soft diagonal light rays
    for (let i = 0; i < 5; i++) {
      const ray = new Graphics();
      const rx = w * (0.08 + i * 0.21);
      const rw = 55 + (i % 3) * 32;
      ray.poly([rx, 0, rx + rw, 0, rx + rw - 95, h * 0.88, rx - 110, h * 0.88]);
      ray.fill({ color: pal.rayColor, alpha: pal.rayAlpha });
      this.rays.push(ray);
      this.bgLayer.addChild(ray);
    }

    // 4. Distant parallax reef silhouettes
    const floorY = h - Math.max(60, h * 0.12);
    const farReef = new Graphics();
    farReef.moveTo(0, h);
    farReef.lineTo(0, floorY - 32);
    for (let x = 0; x <= w + 80; x += 80) {
      const ridge = Math.sin(x * 0.008) * 26 + Math.cos(x * 0.021) * 14;
      farReef.lineTo(x, floorY - 34 - ridge);
    }
    farReef.lineTo(w, h);
    farReef.closePath();
    farReef.fill({ color: pal.reefFar, alpha: 0.55 });
    this.bgLayer.addChild(farReef);

    const nearReef = new Graphics();
    nearReef.moveTo(0, h);
    nearReef.lineTo(0, floorY - 10);
    for (let x = 0; x <= w + 60; x += 60) {
      const ridge = Math.sin(x * 0.013 + 1.4) * 18 + Math.cos(x * 0.03) * 8;
      nearReef.lineTo(x, floorY - 12 - ridge);
    }
    nearReef.lineTo(w, h);
    nearReef.closePath();
    nearReef.fill({ color: pal.reefNear, alpha: 0.7 });
    this.bgLayer.addChild(nearReef);

    // 4b. In REEF mode: distant background fish silhouettes + rich coral reef arches & sand caustics!
    if (isReef) {
      // Distant ambient tiny fish school for true aquarium depth
      for (let i = 0; i < 9; i++) {
        const bf = new Graphics();
        const sz = 5 + (i % 3) * 2.5;
        bf.ellipse(0, 0, sz * 1.4, sz * 0.65);
        bf.poly([-sz * 1.2, 0, -sz * 2.2, -sz * 0.7, -sz * 2.2, sz * 0.7]);
        bf.fill({ color: 0x0b4b6e, alpha: 0.24 + (i % 3) * 0.06 });
        bf.x = Math.random() * w;
        const by = 80 + Math.random() * Math.max(120, floorY - 140);
        bf.y = by;
        const dir = i % 2 === 0 ? 1 : -1;
        bf.scale.x = dir;
        this.bgLayer.addChild(bf);
        this.bgFishes.push({
          gfx: bf,
          vx: dir * (0.22 + Math.random() * 0.25),
          baseY: by,
          phase: Math.random() * Math.PI * 2,
        });
      }

      // Rich organic coral branches, rocks & sea anemones
      const reefArt = new Graphics();
      // Left rock & pink staghorn coral
      reefArt.ellipse(w * 0.14, floorY + 2, 54, 24);
      reefArt.ellipse(w * 0.18, floorY + 6, 36, 18);
      reefArt.fill(0x526b7a);
      // Branching coral (coral pink)
      const drawBranch = (bx: number, by: number, col: number) => {
        reefArt.moveTo(bx, by);
        reefArt.lineTo(bx - 12, by - 36);
        reefArt.moveTo(bx - 6, by - 18);
        reefArt.lineTo(bx - 24, by - 28);
        reefArt.moveTo(bx, by);
        reefArt.lineTo(bx + 10, by - 42);
        reefArt.moveTo(bx + 5, by - 22);
        reefArt.lineTo(bx + 22, by - 32);
        reefArt.stroke({ width: 7, color: col, cap: 'round' });
      };
      drawBranch(w * 0.13, floorY - 8, 0xff7b89);
      drawBranch(w * 0.19, floorY - 4, 0xffa75e);
      drawBranch(w * 0.82, floorY - 6, 0xc77dff);
      drawBranch(w * 0.87, floorY - 2, 0xff6b8b);

      // Right mossy stone arch
      reefArt.ellipse(w * 0.84, floorY + 4, 62, 26);
      reefArt.fill(0x4a6373);
      // Bubble aerator stone at bottom-left corner
      reefArt.roundRect(w * 0.05 - 12, floorY + 8, 24, 10, 4);
      reefArt.fill(0x637b8a);
      this.bgLayer.addChild(reefArt);
    }

    // 5. Layered sand dunes
    const sandBack = new Graphics();
    sandBack.moveTo(0, h);
    for (let x = 0; x <= w + 40; x += 40) {
      sandBack.lineTo(x, floorY - 6 + Math.sin(x * 0.007) * 10);
    }
    sandBack.lineTo(w, h);
    sandBack.closePath();
    sandBack.fill(pal.sandBack);
    this.bgLayer.addChild(sandBack);

    const sandFront = new Graphics();
    sandFront.moveTo(0, h);
    for (let x = 0; x <= w + 40; x += 40) {
      sandFront.lineTo(x, floorY + 12 + Math.cos(x * 0.009 + 1) * 8);
    }
    sandFront.lineTo(w, h);
    sandFront.closePath();
    sandFront.fill(pal.sandFront);
    this.bgLayer.addChild(sandFront);

    if (isReef) {
      // Animated shimmering sunlight caustics dancing ON TOP of the sand floor
      this.sandCaustics = new Graphics();
      this.bgLayer.addChild(this.sandCaustics);
    }

    // Pebbles & cute starfish on sand
    const decor = new Graphics();
    for (let i = 0; i < 14; i++) {
      const px = ((i * 97 + 43) % 100) / 100 * w;
      const py = floorY + 20 + (i % 4) * 8;
      decor.ellipse(px, py, 6 + (i % 4) * 3, 3 + (i % 2) * 2);
      decor.fill({ color: 0x0a0f18, alpha: 0.15 });
    }
    // Cute coral rocks
    const rockSpots = [0.16, 0.78];
    rockSpots.forEach((p, idx) => {
      const rx = w * p;
      const ry = floorY + 8;
      decor.circle(rx, ry - 8, 16);
      decor.circle(rx + 18, ry - 4, 12);
      decor.circle(rx - 14, ry - 3, 10);
      decor.fill(idx === 0 ? 0xd96b7e : 0xe3965b);
    });
    this.bgLayer.addChild(decor);

    // 6. Organic swaying kelp fronds
    const kelpPositions = [0.06, 0.09, 0.27, 0.3, 0.66, 0.86, 0.9, 0.94];
    kelpPositions.forEach((p, idx) => {
      const gfx = new Graphics();
      this.kelpLayer.addChild(gfx);
      this.kelps.push({
        gfx,
        baseX: w * p,
        baseY: floorY + 14,
        segments: 6 + (idx % 4),
        segLen: 15 + (idx % 3) * 3,
        color: idx % 2 === 0 ? pal.kelp1 : pal.kelp2,
        phase: idx * 0.9,
      });
    });
  }

  private buildMotes() {
    this.moteLayer.removeChildren();
    this.motes = [];
    if (this.theme === 'clear') return;
    const w = this.app.screen.width;
    const h = this.app.screen.height;
    const pal = THEMES[this.theme];

    for (let i = 0; i < 28; i++) {
      const gfx = new Graphics();
      const r = 1.2 + Math.random() * 2;
      gfx.circle(0, 0, r);
      gfx.fill({ color: pal.moteColor, alpha: 0.35 + Math.random() * 0.35 });
      gfx.x = Math.random() * w;
      gfx.y = Math.random() * h;
      this.moteLayer.addChild(gfx);
      this.motes.push({
        gfx,
        vx: (Math.random() - 0.5) * 0.16,
        vy: -0.05 - Math.random() * 0.1,
        phase: Math.random() * Math.PI * 2,
      });
    }
  }

  private buildBubbles() {
    this.bubbleLayer.removeChildren();
    this.bubbles = [];
    const w = this.app.screen.width;
    const h = this.app.screen.height;

    for (let i = 0; i < 18; i++) {
      const size = 3 + Math.random() * 5.5;
      const gfx = this.makeBubbleGraphic(size);
      gfx.x = Math.random() * w;
      gfx.y = Math.random() * h;
      this.bubbleLayer.addChild(gfx);
      this.bubbles.push({
        gfx,
        speed: 0.45 + Math.random() * 0.85,
        wobble: Math.random() * Math.PI * 2,
      });
    }
  }

  private makeBubbleGraphic(r: number): Graphics {
    const gfx = new Graphics();
    gfx.circle(0, 0, r);
    gfx.fill({ color: 0xffffff, alpha: 0.12 });
    gfx.stroke({ width: 1.4, color: 0xffffff, alpha: 0.65 });
    gfx.circle(-r * 0.32, -r * 0.32, Math.max(1, r * 0.25));
    gfx.fill({ color: 0xffffff, alpha: 0.85 });
    return gfx;
  }

  private spawnBubbleBurst(x: number, y: number) {
    for (let i = 0; i < 6; i++) {
      const r = 2.5 + Math.random() * 4;
      const gfx = this.makeBubbleGraphic(r);
      gfx.x = x + (Math.random() - 0.5) * 24;
      gfx.y = y + (Math.random() - 0.5) * 16;
      this.bubbleLayer.addChild(gfx);
      this.bubbles.push({
        gfx,
        speed: 0.9 + Math.random() * 0.9,
        wobble: Math.random() * Math.PI * 2,
        temporary: true,
        life: 90 + Math.random() * 50,
      });
    }
  }

  async setTasks(tasks: TaskItem[]) {
    this.lastTasks = tasks;
    const prevById = new Map(this.swimmers.map((s) => [s.task.id, s]));

    this.fishLayer.removeChildren();
    this.swimmers = [];

    const w = this.app.screen.width || (this.miniMode ? 340 : 900);
    const h = this.app.screen.height || (this.miniMode ? 220 : 600);
    const baseScale = this.miniMode
      ? (tasks.length > 6 ? 0.46 : 0.56)
      : (tasks.length > 14 ? 0.72 : tasks.length > 8 ? 0.84 : 0.96);

    const labelStyle = new TextStyle({
      fontFamily: 'Pixelify Sans, monospace',
      fontSize: this.miniMode ? 11 : 13,
      fill: 0xffffff,
      stroke: { color: 0x0a0f18, width: this.miniMode ? 2.5 : 3 },
    });

    for (const task of tasks) {
      const root = new Container();
      root.eventMode = 'static';
      root.cursor = 'pointer';

      const color = task.activeSlot.status === 'missed' ? 0x7c8799 : task.fishColor;
      const customUrl = task.customFishImage ?? this.customImages[task.id];
      const texture = customUrl
        ? await loadCustomFishTexture(customUrl)
        : getPresetFishTexture(color, task.fishShape);

      const mesh = new MeshPlane({ texture, verticesX: 12, verticesY: 5 });
      const meshW = texture.width;
      const meshH = texture.height;
      mesh.pivot.set(meshW / 2, meshH / 2);

      // Copy original flat vertex positions for wave deformation
      const posBuf = mesh.geometry.getBuffer('aPosition');
      const origPos = new Float32Array(posBuf.data as Float32Array);

      const meshWrap = new Container();
      meshWrap.scale.set(baseScale);

      // Golden glow ring behind fish if slot is currently ACTIVE
      if (task.activeSlot.status === 'active') {
        const aura = new Graphics();
        aura.ellipse(0, 0, meshW * 0.56, meshH * 0.54);
        aura.fill({ color: 0xffe484, alpha: 0.22 });
        meshWrap.addChild(aura);
      }

      meshWrap.addChild(mesh);
      root.addChild(meshWrap);

      const suffix = task.activeSlot.status === 'missed' ? ' [MISSED]' : '';
      const labelText = `${task.shortName} · ${formatTime(task.activeSlot.startAt)}-${formatTime(task.activeSlot.endAt)}${suffix}`;
      const label = new Text({ text: labelText, style: labelStyle });
      label.anchor.set(0.5, 0);
      label.y = Math.round((meshH * baseScale) * 0.52);
      root.addChild(label);

      if (task.activeSlot.status === 'done' || task.activeSlot.status === 'missed') {
        root.alpha = 0.48;
      }

      const prev = prevById.get(task.id);
      const padX = this.miniMode ? 52 : 110;
      const padTop = this.miniMode ? 48 : 100;
      const padBot = this.miniMode ? 60 : 130;
      const x = prev ? prev.x : padX + Math.random() * Math.max(80, w - padX * 2);
      const y = prev ? prev.y : padTop + Math.random() * Math.max(60, h - padTop - padBot);
      const dir = prev ? prev.dir : (Math.random() < 0.5 ? -1 : 1);
      const cruiseSpeed = this.miniMode ? (0.38 + Math.random() * 0.28) : (0.55 + Math.random() * 0.45);

      const swimmer: Swimmer = {
        task,
        root,
        meshWrap,
        mesh,
        origPos,
        meshW,
        x,
        y,
        vx: prev ? prev.vx : dir * cruiseSpeed,
        vy: 0,
        dir,
        pendingDir: dir,
        turnFromDir: dir,
        turnProgress: 1,
        pitch: 0,
        targetY: y,
        cruiseSpeed,
        baseScale,
        phase: prev ? prev.phase : Math.random() * Math.PI * 2,
        turnCooldown: 4 + Math.random() * 6,
        burstTimer: Math.random() * 4,
        hovered: false,
      };

      root.on('pointerover', () => {
        swimmer.hovered = true;
      });
      root.on('pointerout', () => {
        swimmer.hovered = false;
      });
      root.on('pointertap', () => {
        this.onSelectFish(task);
      });

      root.x = x;
      root.y = y;
      this.fishLayer.addChild(root);
      this.swimmers.push(swimmer);
    }
  }

  private update(delta: number) {
    const dt = Math.min(delta, 2.5);
    this.elapsed += dt * 0.03;
    const w = this.app.screen.width;
    const h = this.app.screen.height;
    const pal = this.theme === 'clear' ? THEMES.coral : THEMES[this.theme];

    // 1. Shimmering surface caustics
    if (this.causticBar) {
      this.causticBar.clear();
      this.causticBar.moveTo(0, 0);
      for (let x = 0; x <= w + 40; x += 40) {
        const y = 16 + Math.sin(x * 0.015 + this.elapsed * 2.2) * 6 + Math.cos(x * 0.03 - this.elapsed * 1.4) * 4;
        this.causticBar.lineTo(x, y);
      }
      this.causticBar.lineTo(w, 0);
      this.causticBar.closePath();
      this.causticBar.fill({ color: pal.rayColor, alpha: pal.rayAlpha * 1.3 });
    }

    // 1b. In REEF mode: animate sand floor caustic highlights, distant fish school & bubble aerator
    if (this.theme === 'reef' && !this.miniMode) {
      const floorY = h - Math.max(60, h * 0.12);
      if (this.sandCaustics) {
        this.sandCaustics.clear();
        for (let i = 0; i < 9; i++) {
          const cx = ((i + 0.5) / 9) * w + Math.sin(this.elapsed * 1.3 + i * 1.1) * 26;
          const cy = floorY + 18 + (i % 3) * 9;
          const rx = 24 + Math.sin(this.elapsed * 2.1 + i) * 10;
          this.sandCaustics.ellipse(cx, cy, rx, 4.5);
          this.sandCaustics.fill({ color: 0xfff9db, alpha: 0.22 + Math.sin(this.elapsed * 1.8 + i) * 0.08 });
        }
      }
      for (const bf of this.bgFishes) {
        bf.gfx.x += bf.vx * dt;
        bf.gfx.y = bf.baseY + Math.sin(this.elapsed * 1.4 + bf.phase) * 5;
        if (bf.vx > 0 && bf.gfx.x > w + 30) bf.gfx.x = -30;
        if (bf.vx < 0 && bf.gfx.x < -30) bf.gfx.x = w + 30;
      }
      this.aeratorTimer -= dt * 0.016;
      if (this.aeratorTimer <= 0 && this.bubbles.length < 48) {
        this.aeratorTimer = 0.22 + Math.random() * 0.22;
        const r = 2 + Math.random() * 3.5;
        const gfx = this.makeBubbleGraphic(r);
        gfx.x = w * 0.05 + (Math.random() - 0.5) * 14;
        gfx.y = floorY + 6;
        this.bubbleLayer.addChild(gfx);
        this.bubbles.push({
          gfx,
          speed: 0.95 + Math.random() * 0.75,
          wobble: Math.random() * Math.PI * 2,
          temporary: true,
          life: 240,
        });
      }
    }

    // 2. Light ray gentle pulse
    this.rays.forEach((ray, i) => {
      ray.alpha = 0.65 + Math.sin(this.elapsed * 0.8 + i * 1.3) * 0.35;
      ray.x = Math.sin(this.elapsed * 0.35 + i) * 14;
    });

    // 3. Organic multi-segment swaying kelp
    for (const k of this.kelps) {
      k.gfx.clear();
      let cx = k.baseX;
      let cy = k.baseY;
      for (let s = 1; s <= k.segments; s++) {
        const sway = Math.sin(this.elapsed * 1.4 + k.phase + s * 0.45) * (s * 2.6);
        const nx = k.baseX + sway;
        const ny = k.baseY - s * k.segLen;
        const thickness = Math.max(3, 11 - s * 1.1);
        k.gfx.moveTo(cx, cy);
        k.gfx.lineTo(nx, ny);
        k.gfx.stroke({ width: thickness, color: k.color, cap: 'round' });
        cx = nx;
        cy = ny;
      }
    }

    // 4. Floating plankton motes
    for (const m of this.motes) {
      m.gfx.x += (m.vx + Math.sin(this.elapsed + m.phase) * 0.12) * dt;
      m.gfx.y += m.vy * dt;
      if (m.gfx.y < -6) { m.gfx.y = h + 6; m.gfx.x = Math.random() * w; }
      if (m.gfx.x < -6) m.gfx.x = w + 6;
      if (m.gfx.x > w + 6) m.gfx.x = -6;
    }

    // 5. Rising bubbles (ambient + click-burst)
    for (let i = this.bubbles.length - 1; i >= 0; i--) {
      const b = this.bubbles[i];
      b.gfx.y -= b.speed * dt;
      b.gfx.x += Math.sin(this.elapsed * 2.0 + b.wobble) * 0.32 * dt;
      if (b.temporary && b.life !== undefined) {
        b.life -= dt;
        b.gfx.alpha = Math.max(0, Math.min(1, b.life / 35));
        if (b.life <= 0 || b.gfx.y < -12) {
          this.bubbleLayer.removeChild(b.gfx);
          b.gfx.destroy();
          this.bubbles.splice(i, 1);
          continue;
        }
      } else if (b.gfx.y < -14) {
        b.gfx.y = h - 36;
        b.gfx.x = Math.random() * w;
      }
    }

    // 6. Swimming: natural up/down pitch while cruising; level out before turning; train-car sequential U-turn!
    const minX = this.miniMode ? 46 : 95;
    const maxX = Math.max(minX + 60, w - minX);
    const minY = this.miniMode ? 48 : 95;
    const maxY = Math.max(minY + 45, h - (this.miniMode ? 58 : 125));

    for (let i = 0; i < this.swimmers.length; i++) {
      const s = this.swimmers[i];
      const sec = dt * 0.016;
      s.turnCooldown -= sec;
      s.burstTimer -= sec;

      const isTurning = s.turnProgress < 1;

      // Occasional voluntary turn or altitude dive/climb
      if (s.turnCooldown <= 0 && !isTurning) {
        s.turnCooldown = 5.0 + Math.random() * 7.0;
        if (Math.random() < 0.45) {
          s.pendingDir = -s.dir;
        }
        s.targetY = Math.max(minY, Math.min(maxY, s.y + (Math.random() - 0.5) * 200));
      }

      // Request turn before hitting left/right tank walls
      if (s.x < minX + 45 && s.dir < 0 && s.pendingDir < 0) {
        s.pendingDir = 1;
        s.turnCooldown = 4 + Math.random() * 5;
      } else if (s.x > maxX - 45 && s.dir > 0 && s.pendingDir > 0) {
        s.pendingDir = -1;
        s.turnCooldown = 4 + Math.random() * 5;
      }

      const wantsTurn = s.pendingDir !== s.dir;

      // Vertical cruising: can swim up/down freely normally, but flattens out when preparing to turn or turning
      const dyToTarget = s.targetY - s.y;
      const desiredVy = (wantsTurn || isTurning)
        ? 0
        : Math.max(-0.55, Math.min(0.55, dyToTarget * 0.012));
      s.vy += (desiredVy - s.vy) * Math.min(1, 0.05 * dt);

      // Natural swim pitch (up to ±18° when cruising up/down), smoothly levels toward 0° when preparing to turn
      const targetPitch = (wantsTurn || isTurning)
        ? 0
        : Math.max(-0.32, Math.min(0.32, s.vy * 0.55));
      s.pitch += (targetPitch - s.pitch) * Math.min(1, (wantsTurn || isTurning ? 0.14 : 0.06) * dt);

      // Only START the turn once pitch is within a moderate level range (|pitch| < 0.12 rad ≈ 7°)
      if (wantsTurn && !isTurning && Math.abs(s.pitch) < 0.12) {
        s.turnFromDir = s.dir;
        s.dir = s.pendingDir;
        s.turnProgress = 0;
      }

      // Gentle burst-and-glide horizontal speed
      const isActive = s.task.activeSlot.status === 'active';
      if (s.burstTimer <= 0) {
        s.burstTimer = 2.6 + Math.random() * 2.8;
      }
      const burst = s.burstTimer < 0.7 ? 1.38 : 0.85;
      const desiredVx = s.dir * s.cruiseSpeed * (isActive ? 1.2 : 1.0) * burst;
      s.vx += (desiredVx - s.vx) * Math.min(1, 0.04 * dt);

      // Subtle vertical separation from nearby fish when cruising
      if (!wantsTurn && !isTurning) {
        for (let j = 0; j < this.swimmers.length; j++) {
          if (i === j) continue;
          const other = this.swimmers[j];
          const dx = s.x - other.x;
          const dy = s.y - other.y;
          const d2 = dx * dx + dy * dy;
          if (d2 > 1 && d2 < 5200) {
            s.vy += (dy >= 0 ? 0.014 : -0.014) * dt;
          }
        }
      }

      // Slow down only slightly on hover; during U-turn the fish keeps swimming smoothly around the bend!
      const isTurningNow = s.turnProgress < 1;
      const moveDamp = s.hovered ? 0.3 : 1.0;
      const turnArcLen = s.meshW * 0.38;
      const totalTurnDist = s.meshW + turnArcLen;
      const turnSpeedPx = Math.max(1.0, s.cruiseSpeed * 1.65) * moveDamp;

      if (isTurningNow) {
        // Advance head continuously along the U-turn track (head NEVER pauses!)
        s.turnProgress = Math.min(1, s.turnProgress + (turnSpeedPx * dt) / totalTurnDist);
        s.y = Math.max(minY, Math.min(maxY, s.y + Math.sin(this.elapsed * 1.6 + s.phase) * 0.08 * dt * moveDamp));
      } else {
        s.x = Math.max(minX, Math.min(maxX, s.x + s.vx * dt * moveDamp));
        s.y = Math.max(minY, Math.min(maxY, s.y + (s.vy + Math.sin(this.elapsed * 1.6 + s.phase) * 0.08) * dt * moveDamp));
      }

      const hoverBoost = s.hovered || this.highlightedTaskId === s.task.id ? 1.12 : 1.0;
      const scale = s.baseScale * hoverBoost;
      s.meshWrap.scale.set(scale, scale);

      // Apply pitch ONLY while cruising (0 during turn!)
      s.meshWrap.rotation = isTurningNow ? 0 : (s.dir >= 0 ? s.pitch : -s.pitch);

      // True Train-Car U-Turn Projection + Head (steady) / Tail (wagging) on MeshPlane
      const speedMag = Math.abs(s.vx);
      const waveFreq = 5.0 + speedMag * 4.0;
      const waveAmp = 2.8 + speedMag * 4.5;
      const posBuf = s.mesh.geometry.getBuffer('aPosition');
      const data = posBuf.data as Float32Array;
      const orig = s.origPos;
      const invW = 1 / Math.max(1, s.meshW);
      const cx = s.meshW * 0.5;

      const oldDir = s.turnFromDir;
      const newDir = s.dir;
      const p = s.turnProgress * totalTurnDist; // distance head has traveled past the U-turn apex
      const radius = turnArcLen / Math.PI;

      // Helper: 1D projection of a point at distance `d` past the U-turn apex
      const trackX = (d: number): number => {
        if (d <= 0) return oldDir * d;
        if (d < turnArcLen) return oldDir * radius * Math.sin((d / turnArcLen) * Math.PI);
        return newDir * (d - turnArcLen);
      };

      // Anchor root at the midpoint of the fish along the U-turn so fish glides seamlessly across the bend
      if (isTurningNow) {
        const apexWorldX = s.x + oldDir * cx * scale;
        const headLocalX = trackX(p);
        const tailLocalX = trackX(p - s.meshW);
        const midLocalX = (headLocalX + tailLocalX) * 0.5;
        s.root.x = apexWorldX + midLocalX * scale;
        s.root.y = s.y;

        // When turn completes, hand off world s.x seamlessly to the new center position!
        if (s.turnProgress >= 1) {
          s.x = s.root.x;
        }

        for (let v = 0; v < data.length; v += 2) {
          const ox = orig[v];
          const oy = orig[v + 1];
          const u = Math.max(0, Math.min(1, 1 - ox * invW));
          const d = p - u * s.meshW;
          const xOnTrack = trackX(d) - midLocalX;

          const tailT = Math.max(0, (u - 0.32) / 0.68);
          const flex = tailT * tailT;
          const wave = Math.sin(this.elapsed * waveFreq + s.phase - u * 4.2) * waveAmp * flex;

          data[v] = cx + xOnTrack;
          data[v + 1] = oy + wave;
        }
      } else {
        s.root.x = s.x;
        s.root.y = s.y;
        const dirSign = s.dir >= 0 ? 1 : -1;

        for (let v = 0; v < data.length; v += 2) {
          const ox = orig[v];
          const oy = orig[v + 1];
          const u = Math.max(0, Math.min(1, 1 - ox * invW));

          const tailT = Math.max(0, (u - 0.32) / 0.68);
          const flex = tailT * tailT;
          const wave = Math.sin(this.elapsed * waveFreq + s.phase - u * 4.2) * waveAmp * flex;

          data[v] = cx + (ox - cx) * dirSign;
          data[v + 1] = oy + wave;
        }
      }
      posBuf.update();
    }
  }

  private lerpColor(a: number, b: number, t: number): number {
    const ar = (a >> 16) & 255, ag = (a >> 8) & 255, ab = a & 255;
    const br = (b >> 16) & 255, bg = (b >> 8) & 255, bb = b & 255;
    const rr = Math.round(ar + (br - ar) * t);
    const rg = Math.round(ag + (bg - ag) * t);
    const rb = Math.round(ab + (bb - ab) * t);
    return (rr << 16) | (rg << 8) | rb;
  }

  getLastTasks(): TaskItem[] {
    return this.lastTasks;
  }

  destroy() {
    this.destroyed = true;
    window.removeEventListener('resize', this.handleResize);
    document.removeEventListener('visibilitychange', this.handleVisibility);
    if (this.app.renderer) {
      this.app.destroy(true, { children: true });
    }
  }
}
