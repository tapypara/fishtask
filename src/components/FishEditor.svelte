<script lang="ts">
  import { onMount } from 'svelte';
  import { deleteCustomFish, pickPath, readImageDataUrl, saveCustomFish } from '../lib/api';
  import type { CustomFish } from '../lib/types';

  interface Props {
    customFishes: CustomFish[];
    onClose: () => void;
    onChanged: () => void;
  }

  let { customFishes, onClose, onChanged }: Props = $props();

  const W = 272;
  const H = 176;

  type Tool = 'brush' | 'eraser' | 'fill' | 'stamp';
  type StampId = 'eye' | 'wink' | 'star' | 'heart';

  const PALETTE = [
    '#ff8a3d', '#ffd23f', '#7bd389', '#4ecdc4', '#3a86ff', '#b28dff', '#ff5c8a',
    '#ff4757', '#ffa502', '#2ed573', '#1e90ff', '#ffffff', '#636e72', '#121926',
  ];

  let tab = $state<'draw' | 'library'>('draw');
  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let tool = $state<Tool>('brush');
  let activeStamp = $state<StampId>('eye');
  let color = $state('#ff8a3d');
  let brushSize = $state(8);
  let fishName = $state('');
  let editingId = $state<string | null>(null);
  let statusMsg = $state('');
  let errorMsg = $state('');
  let drawing = false;
  let lastX = 0;
  let lastY = 0;
  let undoStack: ImageData[] = [];

  function ctx(): CanvasRenderingContext2D | null {
    return canvasEl?.getContext('2d', { willReadFrequently: true }) ?? null;
  }

  function pushUndo() {
    const c = ctx();
    if (!c) return;
    undoStack.push(c.getImageData(0, 0, W, H));
    if (undoStack.length > 25) undoStack.shift();
  }

  function undo() {
    const c = ctx();
    const prev = undoStack.pop();
    if (c && prev) {
      c.putImageData(prev, 0, 0);
    }
  }

  function clearCanvas() {
    const c = ctx();
    if (!c) return;
    pushUndo();
    c.clearRect(0, 0, W, H);
  }

  function canvasCoords(e: PointerEvent): { x: number; y: number } {
    const rect = canvasEl!.getBoundingClientRect();
    return {
      x: ((e.clientX - rect.left) / rect.width) * W,
      y: ((e.clientY - rect.top) / rect.height) * H,
    };
  }

  function onPointerDown(e: PointerEvent) {
    const c = ctx();
    if (!c || !canvasEl) return;
    canvasEl.setPointerCapture(e.pointerId);
    const { x, y } = canvasCoords(e);

    if (tool === 'fill') {
      pushUndo();
      floodFill(c, Math.round(x), Math.round(y), color);
      return;
    }

    if (tool === 'stamp') {
      pushUndo();
      drawStamp(c, x, y, activeStamp);
      return;
    }

    pushUndo();
    drawing = true;
    lastX = x;
    lastY = y;
    drawDot(c, x, y);
  }

  function onPointerMove(e: PointerEvent) {
    if (!drawing) return;
    const c = ctx();
    if (!c) return;
    const { x, y } = canvasCoords(e);
    c.save();
    c.lineCap = 'round';
    c.lineJoin = 'round';
    c.lineWidth = brushSize;
    if (tool === 'eraser') {
      c.globalCompositeOperation = 'destination-out';
      c.strokeStyle = 'rgba(0,0,0,1)';
    } else {
      c.strokeStyle = color;
    }
    c.beginPath();
    c.moveTo(lastX, lastY);
    c.lineTo(x, y);
    c.stroke();
    c.restore();
    lastX = x;
    lastY = y;
  }

  function onPointerUp() {
    drawing = false;
  }

  function drawDot(c: CanvasRenderingContext2D, x: number, y: number) {
    c.save();
    if (tool === 'eraser') {
      c.globalCompositeOperation = 'destination-out';
      c.fillStyle = 'rgba(0,0,0,1)';
    } else {
      c.fillStyle = color;
    }
    c.beginPath();
    c.arc(x, y, brushSize / 2, 0, Math.PI * 2);
    c.fill();
    c.restore();
  }

  function drawStamp(c: CanvasRenderingContext2D, x: number, y: number, kind: StampId) {
    c.save();
    if (kind === 'eye') {
      c.beginPath();
      c.arc(x, y, 13, 0, Math.PI * 2);
      c.fillStyle = '#ffffff';
      c.fill();
      c.lineWidth = 3;
      c.strokeStyle = '#121926';
      c.stroke();
      c.beginPath();
      c.arc(x + 3, y, 6.5, 0, Math.PI * 2);
      c.fillStyle = '#121926';
      c.fill();
      c.beginPath();
      c.arc(x + 5, y - 3, 2.5, 0, Math.PI * 2);
      c.fillStyle = '#ffffff';
      c.fill();
    } else if (kind === 'wink') {
      c.beginPath();
      c.arc(x, y + 4, 11, Math.PI * 1.15, Math.PI * 1.85);
      c.lineWidth = 4;
      c.strokeStyle = '#121926';
      c.lineCap = 'round';
      c.stroke();
    } else if (kind === 'star') {
      c.fillStyle = color;
      c.strokeStyle = '#121926';
      c.lineWidth = 2;
      c.beginPath();
      for (let i = 0; i < 10; i++) {
        const r = i % 2 === 0 ? 14 : 6;
        const a = (i * Math.PI) / 5 - Math.PI / 2;
        const px = x + Math.cos(a) * r;
        const py = y + Math.sin(a) * r;
        if (i === 0) c.moveTo(px, py);
        else c.lineTo(px, py);
      }
      c.closePath();
      c.fill();
      c.stroke();
    } else if (kind === 'heart') {
      c.fillStyle = color;
      c.strokeStyle = '#121926';
      c.lineWidth = 2;
      c.beginPath();
      c.moveTo(x, y + 10);
      c.bezierCurveTo(x - 16, y - 2, x - 10, y - 16, x, y - 6);
      c.bezierCurveTo(x + 10, y - 16, x + 16, y - 2, x, y + 10);
      c.fill();
      c.stroke();
    }
    c.restore();
  }

  function applyTemplate(kind: 'round' | 'tropical' | 'long') {
    const c = ctx();
    if (!c) return;
    pushUndo();
    c.save();
    c.strokeStyle = '#121926';
    c.lineWidth = 5;
    c.lineJoin = 'round';
    c.lineCap = 'round';

    // Tail (left)
    c.beginPath();
    c.moveTo(82, 88);
    c.quadraticCurveTo(42, 38, 20, 44);
    c.quadraticCurveTo(44, 88, 20, 132);
    c.quadraticCurveTo(42, 138, 82, 88);
    c.closePath();
    c.stroke();

    // Body (head on right)
    c.beginPath();
    if (kind === 'tropical') {
      c.moveTo(74, 88);
      c.quadraticCurveTo(148, 12, 246, 88);
      c.quadraticCurveTo(148, 164, 74, 88);
    } else if (kind === 'long') {
      c.moveTo(64, 88);
      c.bezierCurveTo(96, 44, 210, 40, 254, 88);
      c.bezierCurveTo(210, 136, 96, 132, 64, 88);
    } else {
      c.ellipse(158, 88, 88, 52, 0, 0, Math.PI * 2);
    }
    c.closePath();
    c.stroke();

    // Top fin
    c.beginPath();
    c.moveTo(116, 46);
    c.quadraticCurveTo(152, 12, 186, 44);
    c.stroke();

    c.restore();
  }

  function hexToRgba(hex: string): [number, number, number, number] {
    const clean = hex.replace('#', '');
    const n = parseInt(clean, 16);
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255, 255];
  }

  function floodFill(c: CanvasRenderingContext2D, sx: number, sy: number, fillHex: string) {
    if (sx < 0 || sy < 0 || sx >= W || sy >= H) return;
    const img = c.getImageData(0, 0, W, H);
    const d = img.data;
    const startIdx = (sy * W + sx) * 4;
    const tr = d[startIdx], tg = d[startIdx + 1], tb = d[startIdx + 2], ta = d[startIdx + 3];
    const [fr, fg, fb, fa] = hexToRgba(fillHex);
    if (tr === fr && tg === fg && tb === fb && ta === fa) return;

    const tol = 28;
    const match = (idx: number) =>
      Math.abs(d[idx] - tr) <= tol &&
      Math.abs(d[idx + 1] - tg) <= tol &&
      Math.abs(d[idx + 2] - tb) <= tol &&
      Math.abs(d[idx + 3] - ta) <= tol;

    const visited = new Uint8Array(W * H);
    const stack: number[] = [sx, sy];
    while (stack.length > 0) {
      const y = stack.pop()!;
      const x = stack.pop()!;
      const pos = y * W + x;
      if (visited[pos]) continue;
      const idx = pos * 4;
      if (!match(idx)) continue;
      visited[pos] = 1;
      d[idx] = fr;
      d[idx + 1] = fg;
      d[idx + 2] = fb;
      d[idx + 3] = fa;
      if (x > 0) stack.push(x - 1, y);
      if (x < W - 1) stack.push(x + 1, y);
      if (y > 0) stack.push(x, y - 1);
      if (y < H - 1) stack.push(x, y + 1);
    }
    c.putImageData(img, 0, 0);
  }

  async function handleImportPng() {
    errorMsg = '';
    try {
      const p = await pickPath('image');
      if (!p) return;
      const dataUrl = await readImageDataUrl(p);
      await drawImageCentered(dataUrl);
      if (!fishName) {
        const fname = p.split(/[\\/]/).pop()?.replace(/\.[^.]+$/, '') ?? 'Imported Fish';
        fishName = fname;
      }
    } catch (err) {
      errorMsg = String(err);
    }
  }

  function drawImageCentered(dataUrl: string): Promise<void> {
    return new Promise((resolve, reject) => {
      const img = new Image();
      img.onload = () => {
        const c = ctx();
        if (!c) return resolve();
        pushUndo();
        c.clearRect(0, 0, W, H);
        const scale = Math.min((W - 12) / img.width, (H - 12) / img.height);
        const dw = img.width * scale;
        const dh = img.height * scale;
        c.drawImage(img, (W - dw) / 2, (H - dh) / 2, dw, dh);
        resolve();
      };
      img.onerror = (e) => reject(e);
      img.src = dataUrl;
    });
  }

  async function handleSaveFish() {
    errorMsg = '';
    statusMsg = '';
    if (!canvasEl) return;
    const name = fishName.trim() || `My Fish #${customFishes.length + 1}`;
    try {
      const dataUrl = canvasEl.toDataURL('image/png');
      const saved = await saveCustomFish(editingId, name, dataUrl);
      editingId = saved.id;
      fishName = saved.name;
      statusMsg = `Saved "${saved.name}" to Fish Library!`;
      onChanged();
    } catch (err) {
      errorMsg = String(err);
    }
  }

  async function editExisting(fish: CustomFish) {
    tab = 'draw';
    editingId = fish.id;
    fishName = fish.name;
    statusMsg = '';
    errorMsg = '';
    // Wait a tick for canvas to mount if switching tabs
    setTimeout(() => {
      drawImageCentered(fish.imageData);
    }, 20);
  }

  function startNewFish() {
    editingId = null;
    fishName = '';
    statusMsg = '';
    errorMsg = '';
    clearCanvas();
  }

  async function removeExisting(id: string) {
    try {
      await deleteCustomFish(id);
      if (editingId === id) {
        editingId = null;
      }
      onChanged();
    } catch (err) {
      errorMsg = String(err);
    }
  }

  onMount(() => {
    // Give kids a gentle outline to start or blank canvas
  });
</script>

<div
  class="backdrop"
  role="presentation"
  onclick={(e) => {
    if (e.target === e.currentTarget) onClose();
  }}
>
  <section class="px-box panel">
    <div class="head">
      <div class="row">
        <div class="heading">🎨 Fish Studio</div>
        <button class="px-btn sm" class:active={tab === 'draw'} onclick={() => (tab = 'draw')}>
          ✏️ Draw / Import
        </button>
        <button class="px-btn sm" class:active={tab === 'library'} onclick={() => (tab = 'library')}>
          📚 Library ({customFishes.length})
        </button>
      </div>
      <button class="px-btn" onclick={onClose}>← Back</button>
    </div>

    {#if errorMsg}<div class="px-error">{errorMsg}</div>{/if}
    {#if statusMsg}<div class="ok-banner">{statusMsg}</div>{/if}

    {#if tab === 'draw'}
      <div class="editor-grid">
        <!-- Left Tools -->
        <div class="tools-col">
          <div class="lbl">TOOLS</div>
          <button class="px-btn sm" class:active={tool === 'brush'} onclick={() => (tool = 'brush')}>✏️ Brush</button>
          <button class="px-btn sm" class:active={tool === 'eraser'} onclick={() => (tool = 'eraser')}>🧽 Eraser</button>
          <button class="px-btn sm" class:active={tool === 'fill'} onclick={() => (tool = 'fill')}>🪣 Fill</button>
          <button class="px-btn sm" onclick={undo}>↶ Undo</button>
          <button class="px-btn sm" onclick={clearCanvas}>🗑 Clear</button>

          <label class="size-box">
            <span class="lbl">SIZE: {brushSize}px</span>
            <input type="range" min="2" max="28" bind:value={brushSize} />
          </label>

          <div class="lbl">STAMPS</div>
          <div class="stamp-grid">
            <button class="px-btn sm" class:active={tool === 'stamp' && activeStamp === 'eye'} onclick={() => { tool = 'stamp'; activeStamp = 'eye'; }} title="Cute Eye">👁</button>
            <button class="px-btn sm" class:active={tool === 'stamp' && activeStamp === 'wink'} onclick={() => { tool = 'stamp'; activeStamp = 'wink'; }} title="Happy Wink">◡</button>
            <button class="px-btn sm" class:active={tool === 'stamp' && activeStamp === 'star'} onclick={() => { tool = 'stamp'; activeStamp = 'star'; }} title="Star">⭐</button>
            <button class="px-btn sm" class:active={tool === 'stamp' && activeStamp === 'heart'} onclick={() => { tool = 'stamp'; activeStamp = 'heart'; }} title="Heart">♥</button>
          </div>
        </div>

        <!-- Center Canvas -->
        <div class="canvas-col">
          <div class="canvas-wrap">
            <div class="guide-overlay">
              <span>← TAIL</span>
              <span>HEAD →</span>
            </div>
            <canvas
              bind:this={canvasEl}
              width={W}
              height={H}
              class="draw-canvas"
              onpointerdown={onPointerDown}
              onpointermove={onPointerMove}
              onpointerup={onPointerUp}
              onpointercancel={onPointerUp}
            ></canvas>
          </div>

          <div class="save-bar">
            <input class="px-input" bind:value={fishName} placeholder="Name your fish (e.g. Rainbow Koi)" />
            <button class="px-btn" onclick={handleImportPng}>📥 Import PNG</button>
            <button class="px-btn" onclick={startNewFish}>+ New</button>
            <button class="px-btn primary" onclick={handleSaveFish}>
              💾 {editingId ? 'Update Fish' : 'Save Fish'}
            </button>
          </div>
        </div>

        <!-- Right Templates & Palette -->
        <div class="right-col">
          <div class="lbl">OUTLINE TEMPLATES</div>
          <div class="tpl-list">
            <button class="px-btn sm" onclick={() => applyTemplate('round')}>🐟 Round Outline</button>
            <button class="px-btn sm" onclick={() => applyTemplate('tropical')}>🐠 Tropical Outline</button>
            <button class="px-btn sm" onclick={() => applyTemplate('long')}>🦈 Long Outline</button>
          </div>

          <div class="lbl" style="margin-top: 8px;">COLORS</div>
          <div class="palette">
            {#each PALETTE as c}
              <button
                class="swatch"
                class:picked={color.toLowerCase() === c.toLowerCase()}
                style="background: {c}"
                onclick={() => { color = c; if (tool === 'eraser') tool = 'brush'; }}
                title={c}
              ></button>
            {/each}
          </div>
          <label class="custom-color">
            <span class="lbl">PICK ANY COLOR</span>
            <input type="color" bind:value={color} />
          </label>
        </div>
      </div>
    {:else}
      <!-- Fish Library Tab -->
      <div class="library-body">
        {#if customFishes.length === 0}
          <div class="muted">No custom fish yet! Switch to <strong>✏️ Draw / Import</strong> to create your first fish.</div>
        {:else}
          <div class="lib-grid">
            {#each customFishes as fish}
              <div class="lib-card">
                <div class="lib-preview">
                  <img src={fish.imageData} alt={fish.name} />
                </div>
                <div class="lib-name">{fish.name}</div>
                <div class="row">
                  <button class="px-btn sm primary" onclick={() => editExisting(fish)}>✏️ Edit</button>
                  <button class="px-btn sm danger" onclick={() => removeExisting(fish.id)}>🗑</button>
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </div>
    {/if}
  </section>
</div>

<style>
  .backdrop {
    position: absolute;
    inset: 0;
    background: rgba(6, 10, 18, 0.78);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 45;
  }
  .panel {
    width: 920px;
    max-width: 96vw;
    max-height: 90vh;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    overflow: hidden;
  }
  .head,
  .row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
  }
  .heading {
    font-size: 20px;
    font-weight: 700;
  }
  .lbl {
    font-size: 12px;
    color: var(--px-accent);
  }
  .muted {
    font-size: 13px;
    color: var(--px-muted);
  }
  .ok-banner {
    background: rgba(105, 216, 124, 0.2);
    border: 2px solid var(--px-green);
    color: var(--px-green);
    padding: 6px 10px;
    font-size: 13px;
  }
  .px-btn.sm {
    padding: 4px 8px;
    font-size: 12px;
  }
  .editor-grid {
    display: grid;
    grid-template-columns: 112px 1fr 176px;
    gap: 12px;
    align-items: start;
  }
  .tools-col,
  .right-col {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .size-box {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin-top: 4px;
  }
  .stamp-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 4px;
  }
  .canvas-col {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .canvas-wrap {
    position: relative;
    width: 100%;
    aspect-ratio: 272 / 176;
    border: 3px solid var(--px-border);
    background-image: repeating-conic-gradient(rgba(255, 255, 255, 0.08) 0 25%, rgba(0, 0, 0, 0.16) 0 50%);
    background-size: 20px 20px;
  }
  .guide-overlay {
    position: absolute;
    top: 6px;
    left: 10px;
    right: 10px;
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: rgba(255, 255, 255, 0.42);
    pointer-events: none;
  }
  .draw-canvas {
    width: 100%;
    height: 100%;
    display: block;
    cursor: crosshair;
    touch-action: none;
  }
  .save-bar {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .tpl-list {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .palette {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 5px;
  }
  .swatch {
    width: 100%;
    aspect-ratio: 1;
    border: 2px solid var(--px-border);
    cursor: pointer;
  }
  .swatch.picked {
    outline: 2px solid #ffffff;
  }
  .custom-color {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: 4px;
  }
  .library-body {
    flex: 1;
    overflow-y: auto;
    min-height: 260px;
  }
  .lib-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
    gap: 10px;
  }
  .lib-card {
    background: #ffffff;
    border: 2px solid var(--px-border);
    padding: 10px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
  }
  .lib-preview {
    width: 136px;
    height: 88px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: #eaf6ff;
  }
  .lib-preview img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
  }
  .lib-name {
    font-size: 14px;
    font-weight: 600;
    text-align: center;
  }
</style>
