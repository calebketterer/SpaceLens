import { invoke } from '@tauri-apps/api/core';
const iconUrl = new URL('./assets/dock-icon.png', import.meta.url).href;
const mac = /Mac/i.test(navigator.platform);
const animated = mac || /Win/i.test(navigator.platform);
const icon = new Image();
if (animated) icon.src = iconUrl;
const canvas = document.createElement('canvas');
canvas.width = canvas.height = 256;
let activeScan = false;
let target: number | null = null;
let displayed = 0;
let lastTime = 0;
let timer = 0;
let pending: Promise<void> = Promise.resolve();
let last = '';
let started = 0;
let initialPercent = 0;

async function renderFrame(active: boolean, percent: number | null, visual: number, phase: number, opacity = 1, labelOpacity = opacity, complete = false) {
  let png: number[] | null = null;
  if (active && animated) {
    try { await icon.decode(); } catch { /* native fallback */ }
    const ctx = canvas.getContext('2d');
    if (ctx && icon.naturalWidth) {
      ctx.setTransform(0.5, 0, 0, 0.5, 0, 0);
      ctx.clearRect(0, 0, 512, 512);
      if(mac) ctx.drawImage(icon, 0, 0, 512, 512);
      else {ctx.translate(256,256);ctx.scale(1.185,1.185);ctx.translate(-256,-256);ctx.drawImage(icon,0,0,512,512);}
      const x = 256, y = 257, inner = 58, outer = 151;
      // Dim only the original optical rings, leaving the housing and pupil intact.
      const start = -Math.PI / 2 + (percent === null ? phase : 0);
      const sweep = percent === null ? Math.PI / 2 : Math.PI * 2 * Math.max(0, Math.min(100, visual)) / 100;
      if (sweep < Math.PI * 2) {
        ctx.beginPath();
        ctx.arc(x, y, outer, start + sweep, start + Math.PI * 2);
        ctx.arc(x, y, inner, start + Math.PI * 2, start + sweep, true);
        ctx.closePath();
        ctx.fillStyle = `rgba(5, 13, 29, ${0.78 * opacity})`;
        ctx.fill();
      }
      // A fine optical highlight follows the existing outer lens rim.
      if (sweep > 0) {
        ctx.beginPath(); ctx.arc(x, y, 145, start, start + sweep);
        ctx.lineWidth = 5; ctx.lineCap = 'butt';
        const light = ctx.createLinearGradient(100, 90, 390, 420);
        light.addColorStop(0, '#a0f5ff'); light.addColorStop(.5, '#39caff'); light.addColorStop(1, '#7774ff');
        ctx.globalAlpha = opacity; ctx.strokeStyle = light; ctx.stroke(); ctx.globalAlpha = 1;
      }
      ctx.fillStyle = '#eaf7ff';
      ctx.font = mac ? '500 76px -apple-system, sans-serif' : '800 118px Segoe UI, sans-serif';
      ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
      ctx.globalAlpha = labelOpacity;
      if (percent !== null) ctx.fillText(String(complete ? 99 : percent), x, y + 3, mac ? 112 : 125);
      ctx.globalAlpha = 1;
      const blob = await new Promise<Blob | null>(resolve => canvas.toBlob(resolve, 'image/png'));
      if (blob) png = Array.from(new Uint8Array(await blob.arrayBuffer()));
    }
  }
  await invoke('scan_indicator', {active, percent, png});

}

function tick() {
  if (!activeScan) return;
  const now = performance.now();
  const dt = Math.min(100, now - lastTime);
  lastTime = now;
  if (target !== null) displayed += (target - displayed) * (1 - Math.exp(-dt / 180));
  const fade = Math.min(1, (now - started) / 350);
  const label = target === null ? (now - started < 500 ? initialPercent : null) : Math.min(99, Math.round(displayed));
  const key = target === null ? 'unknown' : `${target}:${displayed.toFixed(2)}:${fade.toFixed(2)}`;
  if (key !== last || target === null || fade < 1) {
    last = key;
    pending = renderFrame(true, label, displayed, now / 850, fade).catch(console.warn);
  }
  void pending.then(() => { if (activeScan) timer = window.setTimeout(tick, mac ? 33 : 180); });
}

export async function scanIndicator(active: boolean, percent: number | null = null, completed = false) {
  if (!animated) {
    const key = active ? String(percent) : 'idle';
    if (key !== last) { await renderFrame(active, percent, 0, 0); last = key; }
    return;
  }
  if (!active) {
    if (!activeScan) return;
    activeScan = false;
    clearTimeout(timer);
    await pending;
    if (completed) {
      const from = displayed;
      const begin = performance.now();
      const duration = 750;
      let t = 0;
      do {
        t = Math.min(1, (performance.now() - begin) / duration);
        const v = from + (100 - from) * (1 - Math.pow(1 - t, 2));
        await renderFrame(true, Math.min(99, Math.round(v)), v, 0);
        if (t < 1) await new Promise<void>(r => setTimeout(r, 16));
      } while (t < 1);
      const fadeStart = performance.now();
      do {
        t = Math.min(1, (performance.now() - fadeStart) / 350);
        await renderFrame(true, 99, 100, 0, 1 - t, 1 - t, true);
        if (t < 1) await new Promise<void>(r => setTimeout(r, 16));
      } while (t < 1);
    }
    await renderFrame(false, null, 0, 0);
    last = '';
    return;
  }
  target = percent;
  if (!activeScan) {
    activeScan = true;
    displayed = 0;
    started = performance.now();
    lastTime = performance.now();
    tick();
  }
}
