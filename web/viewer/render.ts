import type { Viewer } from "../viewer-pkg/tim2_viewer";
import { Asset, u16 } from "./library";
import { waveform, Clip, notes } from "./audio";

export const audioAsset = (a: Asset) => ["music", "sounds", "voices", "scores"].includes(a.group);
export const isPart = (a: Asset) => ["parts", "mechanics"].includes(a.group);
export const raster = (a: Asset) =>
  isPart(a) ||
  ["sprites", "interfaces", "levels", "animations", "fonts", "screens", "palettes", "replays"].includes(
    a.group,
  );
export const animName = (a: Asset) => (isPart(a) ? "PART" + a.meta.id + ".ANM" : a.file);
export function canvas(w: number, h: number) {
  const c = document.createElement("canvas");
  c.width = w;
  c.height = h;
  return c;
}
export function plot(canvas: HTMLCanvasElement, peaks: number[], progress = 0) {
  const ctx = canvas.getContext("2d")!,
    { width: w, height: h } = canvas;
  ctx.clearRect(0, 0, w, h);
  const step = w / peaks.length;
  peaks.forEach((v, i) => {
    const y = Math.max(2, v * h * 0.92);
    ctx.fillStyle = i / peaks.length < progress ? "#fa682e" : "#467fa2";
    ctx.fillRect(i * step, (h - y) / 2, Math.max(1, step * 0.68), y);
  });
}
export class Renderer {
  palettes = new Map<string, Uint8Array>();
  replay = new Map<string, number[][]>();
  constructor(public core: Viewer) {}
  palette(name: string) {
    if (!this.palettes.has(name)) this.palettes.set(name, this.core.palette(name));
    return this.palettes.get(name)!;
  }
  colorize(p: Uint8Array, pal: string) {
    const c = canvas(u16(p, 0), u16(p, 2));
    if (!c.width || !c.height) return canvas(1, 1);
    const ctx = c.getContext("2d")!,
      im = ctx.createImageData(c.width, c.height);
    const rgb = this.palette(pal);
    const colors = new Uint32Array(rgb.buffer, rgb.byteOffset, 256);
    const out = new Uint32Array(im.data.buffer);
    for (let i = 0; i < out.length; i++) if (p[4 + i] !== 255) out[i] = colors[p[i + 4]];
    ctx.putImageData(im, 0, 0);
    return c;
  }
  defaultPalette(a: Asset) {
    return a.group === "screens" ? a.file.replace(".SCR", ".PAL") : "TIM.PAL";
  }
  still(a: Asset, frame = 0, bounds = false, pal = this.defaultPalette(a), outline = 0) {
    const { meta: m, group: g, file } = a;
    if (g === "palettes") {
      const c = canvas(256, 256),
        ctx = c.getContext("2d")!,
        rgb = this.palette(file);
      for (let i = 0; i < 256; i++) {
        ctx.fillStyle = "rgb(" + rgb.subarray(i * 4, i * 4 + 3).join(",") + ")";
        ctx.fillRect((i % 16) * 16, (i >> 4) * 16, 16, 16);
      }
      return c;
    }
    if (g === "replays") {
      if (!this.replay.has(file)) this.replay.set(file, JSON.parse(this.core.replay(file)));
      const events = this.replay.get(file)!;
      const c = canvas(640, 480),
        ctx = c.getContext("2d")!;
      ctx.beginPath();
      ctx.lineWidth = 3;
      for (const [x, y] of events) ctx.lineTo(x, y);
      ctx.strokeStyle = "#7fa8bd";
      ctx.stroke();
      ctx.beginPath();
      for (const [x, y] of events.slice(0, frame + 1)) ctx.lineTo(x, y);
      ctx.strokeStyle = "#fa672d";
      ctx.stroke();
      const p = events[frame];
      if (p) {
        ctx.beginPath();
        ctx.arc(p[0], p[1], p[2] ? 14 : 8, 0, Math.PI * 2);
        ctx.fillStyle = "#ff5a14";
        ctx.fill();
      }
      return c;
    }
    if (g === "levels") return this.colorize(this.core.scene(file, 0, bounds), pal);
    let data: Uint8Array;
    const name = animName(a);
    // The belt has a tag but no frames. Use the actual parts-bin image.
    if (g === "animations" && !m.frames && m.part != null)
      data = this.core.frame("PART" + m.part + ".PAR", 0);
    else if (isPart(a) && m.iconOnly) data = this.core.frame("PART" + m.id + ".PAR", 0);
    else data = this.core.frame(name, frame);
    let c = this.colorize(data, pal);
    if (isPart(a) && bounds && m.outlines?.length) {
      // PAR vertices live in part coordinates. ANM frames have individual
      // crop origins, and multiple motion frames can share one outline.
      const shape: number[][] = m.outlines[outline];
      const [x0, y0] = m.origins?.[frame] ?? [0, 0];
      const xs = shape.map((p) => p[0]),
        ys = shape.map((p) => p[1]);
      const left = Math.min(x0, ...xs) - 2,
        top = Math.min(y0, ...ys) - 2;
      const w = Math.max(x0 + c.width, ...xs) - left + 2,
        h = Math.max(y0 + c.height, ...ys) - top + 2;
      const mask = canvas(w * 4, h * 4),
        ctx = mask.getContext("2d")!;
      ctx.imageSmoothingEnabled = false;
      ctx.scale(4, 4);
      ctx.translate(-left, -top);
      ctx.drawImage(c, x0, y0);
      ctx.beginPath();
      for (const [x, y] of shape) ctx.lineTo(x, y);
      ctx.closePath();
      ctx.fillStyle = "#ff652d36";
      ctx.fill();
      ctx.strokeStyle = "#fff";
      ctx.lineWidth = 1.6;
      ctx.stroke();
      ctx.strokeStyle = "#fb491a";
      ctx.lineWidth = 0.8;
      ctx.stroke();
      for (const [x, y] of shape) {
        ctx.fillStyle = "#fff";
        ctx.fillRect(x - 1, y - 1, 2, 2);
        ctx.strokeRect(x - 1, y - 1, 2, 2);
      }
      c = mask;
    }
    if (g === "interfaces") {
      const ctx = c.getContext("2d")!;
      for (const [id, , x, y, w, h, tag] of m.widgets) {
        if (!tag || bounds) {
          ctx.strokeStyle = "#f46226";
          ctx.strokeRect(x, y, w, h);
        }
        if (bounds) {
          ctx.fillStyle = "#192532";
          ctx.fillRect(x, y, 40, 13);
          ctx.fillStyle = "white";
          ctx.fillText(String(id), x + 2, y + 10);
        }
      }
    }
    return c;
  }
  async thumbnail(a: Asset) {
    if (a.group === "scores") {
      const events = notes(a, 7),
        c = canvas(300, 126),
        ctx = c.getContext("2d")!;
      const ticks = events.reduce((max, n) => Math.max(max, n.end), 1);
      const low = events.reduce((min, n) => Math.min(min, n.key), 127);
      const high = events.reduce((max, n) => Math.max(max, n.key), low + 1);
      for (const n of events) {
        ctx.fillStyle = ["#2483ae", "#6561a2", "#f26722", "#00836f"][n.channel % 4];
        ctx.fillRect(
          (n.start / ticks) * 300,
          ((high - n.key) / (high - low)) * 116,
          Math.max(3, ((n.end - n.start) / ticks) * 300),
          7,
        );
      }
      return c;
    }
    if (a.group === "sounds") {
      const c = canvas(300, 126);
      const clip: Clip = { pcm: await a.bytes(), bits: 8, channels: 1, rate: 11025 };
      plot(c, waveform(clip, 60));
      return c;
    }
    // Thumbnails must never replace a running simulation in the inspector.
    if (a.group === "levels") return this.colorize(this.core.thumbnail(a.file), "TIM.PAL");
    return this.still(a);
  }
}
