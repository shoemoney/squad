// The page background: a real WebGPU render of a drifting blueprint grid. It is quiet on purpose (this is a
// tool people read in), and it is wired to real data: deltas of streamed text stir it, finished stages and
// milestones send a ring across it, and the grid warms from the accent toward red as today's budget fills.
// Reduced motion: one still frame. No WebGPU, or the device is lost: a static CSS grid, and the footer says so.
import { motion } from './ui.js';

const WGSL = /* wgsl */ `
struct U {
  res: vec2f, time: f32, energy: f32,
  pulse_age: f32, pulse_amp: f32, cell: f32, pad: f32,
  accent: vec4f, bg: vec4f,
};
@group(0) @binding(0) var<uniform> u: U;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  var p = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
  return vec4f(p[i], 0.0, 1.0);
}

@fragment fn fs(@builtin(position) frag: vec4f) -> @location(0) vec4f {
  let q = frag.xy;
  let t = u.time;
  let warp = u.cell * 0.14 * (1.0 + u.energy * 1.6);
  let w = q + vec2f(sin(q.y * 0.006 + t * 0.17), cos(q.x * 0.006 - t * 0.13)) * warp;
  let g = abs(fract(w / u.cell - 0.5) - 0.5) * u.cell;
  let line = 1.0 - smoothstep(0.0, 1.1, min(g.x, g.y));
  let big = u.cell * 4.0;
  let g4 = abs(fract(w / big - 0.5) - 0.5) * big;
  let major = 1.0 - smoothstep(0.0, 1.5, min(g4.x, g4.y));

  let c = q / u.res - 0.5;
  let edge = smoothstep(0.12, 0.85, length(c * vec2f(u.res.x / u.res.y, 1.0)));

  let origin = vec2f(u.res.x * 0.5, u.res.y * 0.16);
  let d = distance(q, origin);
  let r = u.pulse_age * 0.6 * max(u.res.x, u.res.y);
  let ringw = 0.04 * u.res.y + 10.0;
  let ring = exp(-pow((d - r) / ringw, 2.0)) * u.pulse_amp * exp(-u.pulse_age * 0.9);

  var a = (line * 0.075 + major * 0.09) * (0.3 + 0.7 * edge);
  a = a * (0.85 + 0.9 * u.energy) + ring * (line * 0.35 + major * 0.35 + 0.025);
  a = clamp(a, 0.0, 0.34);
  return vec4f(u.accent.rgb * a, a);
}
`;

let backend = 'starting';
let device = null;
let raf = 0;
let frames = 0;
let hidden = false;
let state = { energy: 0, pulseAge: 9, pulseAmp: 0, heat: 0, busy: 0, beat: 0 };
let draw = null;

export const gpuBackend = () => backend + (backend.startsWith('WebGPU') && motion.reduced ? ' (still frame, effects off or reduced motion)' : '');
let rerun = null;
/** Call after Effects is turned on or off: stops the GPU loop (one calm frame stays) or starts it again. */
export function gpuRefresh() { rerun && rerun(); }

/** Real activity stirs the field: pass a text delta, or a budget percentage as the second argument. */
let burst = { t: 0, n: 0 };
export function gpuLevel(delta, pct) {
  if (delta && delta.text) {
    state.energy = Math.min(1, state.energy + Math.min(0.12, delta.text.length / 900));
    // a burst of chunks (not a timer) sends a soft ring: 300 characters inside a second, at most one ring every 4 s
    const now = performance.now();
    if (now - burst.t > 1000) burst = { t: now, n: 0 };
    burst.n += delta.text.length;
    if (burst.n >= 300 && state.pulseAge > 4) { state.pulseAge = 0; state.pulseAmp = 0.3; burst.n = 0; }
  }
  if (typeof pct === 'number') state.heat = Math.max(0, Math.min(1, pct / 100));
}
/** How many calls are in flight: the grid keeps a low swell while any are open, and rings on real events (a stage change, a burst of chunks). */
export function gpuBusy(n) { state.busy = Math.max(0, Math.min(8, n | 0)); }
export function gpuPulse(amp = 0.6) {
  state.pulseAge = 0;
  state.pulseAmp = Math.max(0.2, Math.min(1, amp));
  if (motion.reduced && draw) draw(4.0, 0.15);
}

const hex = (s) => {
  const m = /^#?([0-9a-f]{6})/i.exec((s || '').trim());
  if (!m) return null;
  const v = parseInt(m[1], 16);
  return [(v >> 16) / 255, ((v >> 8) & 255) / 255, (v & 255) / 255];
};
function readColors() {
  const cs = getComputedStyle(document.documentElement);
  const accent = hex(cs.getPropertyValue('--accent-text')) || hex(cs.getPropertyValue('--accent')) || [0.29, 0.62, 0.96];
  const warn = hex(cs.getPropertyValue('--yellow')) || [0.95, 0.77, 0.35];
  const red = hex(cs.getPropertyValue('--red')) || [1, 0.42, 0.42];
  const k = state.heat;
  const toward = k < 0.7 ? null : k < 0.9 ? [warn, (k - 0.7) / 0.2 * 0.6] : [red, 0.6 + (k - 0.9) / 0.1 * 0.4];
  const out = accent.slice();
  if (toward) for (let i = 0; i < 3; i++) out[i] = accent[i] * (1 - toward[1]) + toward[0][i] * toward[1];
  return out;
}

function fallback(canvas, why, onReady) {
  cancelAnimationFrame(raf);
  document.documentElement.dataset.bg = 'css';
  canvas.hidden = true;
  backend = `static CSS grid (${why})`;
  onReady && onReady();
}

export async function gpuStart(canvas, onReady) {
  if (!canvas) return;
  if (!('gpu' in navigator)) return fallback(canvas, 'WebGPU is not available in this browser', onReady);
  let adapter;
  try { adapter = await navigator.gpu.requestAdapter(); } catch { adapter = null; }
  if (!adapter) return fallback(canvas, 'no WebGPU adapter', onReady);
  // A software adapter (SwiftShader and the like) draws nothing useful at this size: treat it as no GPU.
  if (adapter.isFallbackAdapter || (adapter.info && adapter.info.isFallbackAdapter)) return fallback(canvas, 'only a software adapter', onReady);
  try {
    device = await adapter.requestDevice();
    const ctx = canvas.getContext('webgpu');
    const format = navigator.gpu.getPreferredCanvasFormat();
    ctx.configure({ device, format, alphaMode: 'premultiplied' });
    const module = device.createShaderModule({ code: WGSL });
    const blend = { color: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha', operation: 'add' }, alpha: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha', operation: 'add' } };
    const pipeline = device.createRenderPipeline({
      layout: 'auto',
      vertex: { module, entryPoint: 'vs' },
      fragment: { module, entryPoint: 'fs', targets: [{ format, blend }] },
      primitive: { topology: 'triangle-list' },
    });
    const buffer = device.createBuffer({ size: 64, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST });
    const group = device.createBindGroup({ layout: pipeline.getBindGroupLayout(0), entries: [{ binding: 0, resource: { buffer } }] });
    const data = new Float32Array(16);
    const adapterInfo = adapter.info || {};
    device.lost.then((info) => { if (info.reason !== 'destroyed') fallback(canvas, 'the GPU device was lost', onReady); });

    const scale = 0.7;
    const fit = () => {
      const dpr = Math.min(1.5, window.devicePixelRatio || 1) * scale;
      const w = Math.max(2, Math.floor(window.innerWidth * dpr));
      const h = Math.max(2, Math.floor(window.innerHeight * dpr));
      if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
      return dpr;
    };
    let colors = readColors();
    draw = (time, energy) => {
      const dpr = fit();
      data[0] = canvas.width; data[1] = canvas.height; data[2] = time; data[3] = energy;
      data[4] = state.pulseAge; data[5] = state.pulseAmp; data[6] = 52 * dpr; data[7] = 0;
      data.set([colors[0], colors[1], colors[2], 1], 8);
      data.set([0, 0, 0, 1], 12);
      device.queue.writeBuffer(buffer, 0, data);
      const enc = device.createCommandEncoder();
      const pass = enc.beginRenderPass({ colorAttachments: [{ view: ctx.getCurrentTexture().createView(), clearValue: { r: 0, g: 0, b: 0, a: 0 }, loadOp: 'clear', storeOp: 'store' }] });
      pass.setPipeline(pipeline); pass.setBindGroup(0, group); pass.draw(3); pass.end();
      device.queue.submit([enc.finish()]);
    };

    let last = performance.now();
    let acc = 0;
    const loop = (now) => {
      raf = requestAnimationFrame(loop);
      if (hidden) return;
      const dt = Math.min(0.1, (now - last) / 1000);
      last = now;
      acc += dt;
      if (acc < 1 / 30) return; // 30 frames a second is plenty for a background
      state.energy *= Math.exp(-acc * 0.7);
      if (state.busy) {
        state.energy = Math.max(state.energy, 0.18 + 0.05 * state.busy); // the calls are open: the field keeps breathing
      }
      state.pulseAge += acc;
      acc = 0;
      frames += 1;
      if (frames % 20 === 0) { colors = readColors(); document.documentElement.dataset.gpuFrames = String(frames); }
      draw(now / 1000, state.energy);
    };
    const run = () => {
      cancelAnimationFrame(raf);
      if (motion.reduced) { colors = readColors(); draw(4.0, 0.15); }
      else { last = performance.now(); raf = requestAnimationFrame(loop); }
    };
    document.addEventListener('visibilitychange', () => { hidden = document.hidden; if (!hidden) run(); });
    motion.media.addEventListener('change', run);
    rerun = run;
    window.addEventListener('resize', () => { if (motion.reduced) draw(4.0, 0.15); });
    window.addEventListener('pagehide', () => { cancelAnimationFrame(raf); device && device.destroy(); });
    canvas.dataset.backend = 'webgpu';
    document.documentElement.dataset.bg = 'webgpu';
    backend = `WebGPU${adapterInfo.description ? ' on ' + adapterInfo.description : adapterInfo.vendor ? ' on ' + adapterInfo.vendor : ''}`;
    onReady && onReady();
    run();
  } catch (e) {
    fallback(canvas, 'WebGPU failed to start: ' + (e && e.message ? e.message.slice(0, 60) : 'unknown'), onReady);
  }
}
