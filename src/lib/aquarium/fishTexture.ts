import { Texture } from 'pixi.js';
import type { FishShape } from '../types';

function hexStr(color: number): string {
  return '#' + color.toString(16).padStart(6, '0');
}

function shadeHex(color: number, factor: number): string {
  const r = Math.min(255, Math.max(0, Math.round(((color >> 16) & 255) * factor)));
  const g = Math.min(255, Math.max(0, Math.round(((color >> 8) & 255) * factor)));
  const b = Math.min(255, Math.max(0, Math.round((color & 255) * factor)));
  return `rgb(${r},${g},${b})`;
}

const textureCache = new Map<string, Texture>();
const dataUrlCache = new Map<string, string>();

function renderPresetFishCanvas(color: number, shape: FishShape): HTMLCanvasElement {

  const w = 136;
  const h = 88;
  const canvas = document.createElement('canvas');
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext('2d')!;

  const main = hexStr(color);
  const light = shadeHex(color, 1.28);
  const dark = shadeHex(color, 0.72);
  const outline = '#121926';

  ctx.lineJoin = 'round';
  ctx.lineCap = 'round';

  // Helper to fill with soft vertical gradient
  const bodyGrad = ctx.createLinearGradient(0, 18, 0, 72);
  bodyGrad.addColorStop(0, light);
  bodyGrad.addColorStop(0.55, main);
  bodyGrad.addColorStop(1, dark);

  // 1. Tail Fin (left side, x: 8..40)
  ctx.beginPath();
  if (shape === 'tropical') {
    ctx.moveTo(42, 44);
    ctx.quadraticCurveTo(22, 16, 8, 18);
    ctx.quadraticCurveTo(22, 44, 8, 70);
    ctx.quadraticCurveTo(22, 72, 42, 44);
  } else if (shape === 'long') {
    ctx.moveTo(36, 44);
    ctx.quadraticCurveTo(18, 26, 6, 28);
    ctx.quadraticCurveTo(18, 44, 6, 60);
    ctx.quadraticCurveTo(18, 62, 36, 44);
  } else {
    ctx.moveTo(40, 44);
    ctx.quadraticCurveTo(20, 20, 10, 24);
    ctx.quadraticCurveTo(22, 44, 10, 64);
    ctx.quadraticCurveTo(20, 68, 40, 44);
  }
  ctx.closePath();
  ctx.fillStyle = dark;
  ctx.fill();
  ctx.lineWidth = 3;
  ctx.strokeStyle = outline;
  ctx.stroke();

  // 2. Dorsal & Ventral Fins
  ctx.beginPath();
  if (shape === 'tropical') {
    ctx.moveTo(48, 30);
    ctx.quadraticCurveTo(68, 2, 92, 22);
    ctx.lineTo(82, 34);
  } else if (shape === 'long') {
    ctx.moveTo(42, 34);
    ctx.quadraticCurveTo(72, 16, 100, 32);
    ctx.lineTo(90, 38);
  } else {
    ctx.moveTo(52, 28);
    ctx.quadraticCurveTo(72, 8, 92, 26);
    ctx.lineTo(84, 34);
  }
  ctx.closePath();
  ctx.fillStyle = light;
  ctx.fill();
  ctx.stroke();

  // Bottom fin
  ctx.beginPath();
  ctx.moveTo(56, 58);
  ctx.quadraticCurveTo(68, 76, 82, 62);
  ctx.closePath();
  ctx.fillStyle = dark;
  ctx.fill();
  ctx.stroke();

  // 3. Main Body
  ctx.beginPath();
  if (shape === 'tropical') {
    ctx.moveTo(36, 44);
    ctx.quadraticCurveTo(72, 8, 122, 44);
    ctx.quadraticCurveTo(72, 80, 36, 44);
  } else if (shape === 'long') {
    ctx.moveTo(30, 44);
    ctx.bezierCurveTo(44, 24, 104, 22, 126, 44);
    ctx.bezierCurveTo(104, 66, 44, 64, 30, 44);
  } else {
    ctx.ellipse(78, 44, 44, 25, 0, 0, Math.PI * 2);
  }
  ctx.closePath();
  ctx.fillStyle = bodyGrad;
  ctx.fill();
  ctx.lineWidth = 3.2;
  ctx.strokeStyle = outline;
  ctx.stroke();

  // 4. Cozy Stripes & Belly Highlight (clipped inside body)
  ctx.save();
  ctx.clip();

  // Soft belly glow
  ctx.beginPath();
  ctx.ellipse(82, 58, 34, 12, 0, 0, Math.PI * 2);
  ctx.fillStyle = 'rgba(255,255,255,0.22)';
  ctx.fill();

  // Decorative stripes
  ctx.fillStyle = 'rgba(255,255,255,0.28)';
  ctx.fillRect(62, 12, 8, 64);
  ctx.fillRect(82, 12, 6, 64);

  // Subtle scale dots
  ctx.fillStyle = 'rgba(0,0,0,0.08)';
  for (let i = 0; i < 4; i++) {
    ctx.beginPath();
    ctx.arc(54 + i * 11, 44 + (i % 2) * 5, 4, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.restore();

  // 5. Side Pectoral Fin
  ctx.beginPath();
  ctx.moveTo(86, 48);
  ctx.quadraticCurveTo(72, 58, 70, 46);
  ctx.quadraticCurveTo(78, 42, 86, 48);
  ctx.fillStyle = light;
  ctx.fill();
  ctx.lineWidth = 2;
  ctx.strokeStyle = outline;
  ctx.stroke();

  // 6. Cute Expressive Eye & Smile
  const ex = shape === 'long' ? 108 : 102;
  const ey = 39;
  ctx.beginPath();
  ctx.arc(ex, ey, 7.5, 0, Math.PI * 2);
  ctx.fillStyle = '#ffffff';
  ctx.fill();
  ctx.lineWidth = 2.2;
  ctx.strokeStyle = outline;
  ctx.stroke();

  ctx.beginPath();
  ctx.arc(ex + 2, ey, 4, 0, Math.PI * 2);
  ctx.fillStyle = '#0a0f18';
  ctx.fill();

  // Eye sparkle
  ctx.beginPath();
  ctx.arc(ex + 3.5, ey - 2, 1.7, 0, Math.PI * 2);
  ctx.fillStyle = '#ffffff';
  ctx.fill();

  // Cute tiny smile
  ctx.beginPath();
  ctx.arc(ex + 8, ey + 7, 4, 0.1 * Math.PI, 0.75 * Math.PI);
  ctx.lineWidth = 2;
  ctx.strokeStyle = outline;
  ctx.stroke();

  return canvas;
}

export function getPresetFishTexture(color: number, shape: FishShape): Texture {
  const key = `${shape}_${color}`;
  const cached = textureCache.get(key);
  if (cached) return cached;

  const canvas = renderPresetFishCanvas(color, shape);
  const tex = Texture.from(canvas);
  textureCache.set(key, tex);
  return tex;
}

export function getPresetFishDataUrl(color: number, shape: FishShape): string {
  const key = `${shape}_${color}`;
  const cached = dataUrlCache.get(key);
  if (cached) return cached;

  const canvas = renderPresetFishCanvas(color, shape);
  const url = canvas.toDataURL('image/png');
  dataUrlCache.set(key, url);
  return url;
}

/**
 * Loads a custom PNG/dataURL image normalized to 136x88 canvas so custom-drawn
 * fish get the exact same MeshPlane swimming & train-car U-turn as preset fish.
 */
export async function loadCustomFishTexture(dataUrl: string): Promise<Texture> {
  const cached = textureCache.get(dataUrl);
  if (cached) return cached;

  return new Promise((resolve, reject) => {
    const img = new Image();
    img.onload = () => {
      const w = 136;
      const h = 88;
      const canvas = document.createElement('canvas');
      canvas.width = w;
      canvas.height = h;
      const ctx = canvas.getContext('2d')!;
      const scale = Math.min((w - 8) / img.width, (h - 8) / img.height);
      const dw = img.width * scale;
      const dh = img.height * scale;
      ctx.drawImage(img, (w - dw) / 2, (h - dh) / 2, dw, dh);
      const tex = Texture.from(canvas);
      textureCache.set(dataUrl, tex);
      resolve(tex);
    };
    img.onerror = (err) => reject(err);
    img.src = dataUrl;
  });
}
