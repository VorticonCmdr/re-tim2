import { Asset, range, u32 } from "./library";

export type Clip = { pcm: Uint8Array; rate: number; channels: number; bits: number };
export type Note = {
  key: number;
  start: number;
  end: number;
  velocity: number;
  channel: number;
  program: number;
};

// SSM uses a delay before each MIDI event. F8 extends the delay by 240 ticks.
// Track offsets are relative to the device directory after the 84h header.
export function notes(a: Asset, device: number): Note[] {
  const b: Uint8Array = a.meta.score,
    result: Note[] = [];
  for (const [offset, len] of a.meta.devices[device]) {
    const active = new Map<number, Note>();
    let tick = 0,
      status = 0,
      program = 0,
      volume = 100;
    for (let i = offset + 2; i < offset + len && i < b.length;) {
      while (b[i] === 248) {
        tick += 240;
        i++;
      }
      tick += b[i++];
      if (b[i] >= 128) status = b[i++];
      if (!status || status >= 240) break;
      const cmd = status >> 4,
        channel = status & 15;
      const key = b[i++],
        val = cmd === 12 || cmd === 13 ? 0 : b[i++];
      if (channel === 15) continue;
      if (cmd === 12) program = key;
      if (cmd === 11 && key === 7) volume = val;
      if (cmd !== 8 && cmd !== 9) continue;
      const old = active.get(key);
      if (old) {
        old.end = Math.max(old.start + 1, tick);
        active.delete(key);
      }
      if (cmd === 9 && val > 0) {
        const n = { key, start: tick, end: tick + 24, velocity: (val * volume) / 127 ** 2, channel, program };
        result.push(n);
        active.set(key, n);
      }
    }
  }
  return result;
}

// A lightweight software instrument for auditioning the score data. The
// original recordings use the CD path and never pass through the synthesizer.
function synth(a: Asset, device: number): Clip {
  const events = notes(a, device);
  if (!events.length) throw Error("This arrangement has no note events.");
  const rate = 22050;
  const length = Math.min(600, events.reduce((v, n) => Math.max(v, n.end), 0) / 60 + 0.25);
  const buffer = new Float32Array(Math.ceil(rate * length));
  const wave = Float32Array.from({ length: 2048 }, (_, i) => Math.sin((Math.PI * i) / 1024));
  for (const n of events) {
    const first = Math.round((n.start * rate) / 60);
    const drum = n.channel === 9;
    const duration = Math.min(drum ? 0.18 : 12, (n.end - n.start) / 60);
    const gate = Math.round(duration * rate),
      release = Math.round(0.09 * rate);
    const inc = (440 * 2 ** ((n.key - 69) / 12) * 2048) / rate;
    const decay = Math.exp(-(drum ? 21 : n.program < 32 ? 1.8 : 0.35) / rate);
    let amp = 0.34 * n.velocity;
    for (let j = 0; j < gate + release && j + first < buffer.length; j++) {
      const p = inc * j;
      const tone = drum
        ? Math.random() * 2 - 1
        : wave[p & 2047] + 0.23 * wave[(p * (2 + ((n.program >> 3) % 3))) & 2047];
      buffer[first + j] += tone * amp * Math.min(1, j / 65, (gate + release - j) / release);
      amp *= decay;
    }
  }
  return {
    pcm: new Uint8Array(Int16Array.from(buffer, (s) => Math.tanh(s * 1.6) * 31000).buffer),
    rate,
    channels: 1,
    bits: 16,
  };
}

export async function clip(
  a: Asset,
  device: number,
  signal?: AbortSignal,
  progress?: (n: number) => void,
): Promise<Clip> {
  if (a.group === "scores") return synth(a, device);
  if (a.group === "music")
    return { pcm: await range(a.offset, a.size, signal, progress), channels: 2, rate: 44100, bits: 16 };
  const data = await a.bytes();
  let pcm = data;
  if (a.group === "voices") {
    const p = 4 + u32(data, 0);
    pcm = data.subarray(p + 4, p + 4 + u32(data, p));
    if (!pcm.length) throw Error("No speech recorded for this entry.");
  }
  return { pcm, channels: 1, rate: 11025, bits: 8 };
}
export function wav(c: Clip) {
  const header = new DataView(new ArrayBuffer(44));
  const put = (pos: number, s: string) =>
    [...s].forEach((ch, i) => header.setUint8(pos + i, ch.charCodeAt(0)));
  const w = (p: number, n: number) => header.setUint16(p, n, true);
  const d = (p: number, n: number) => header.setUint32(p, n, true);
  const stride = (c.channels * c.bits) / 8;
  put(0, "RIFF");
  d(4, c.pcm.length + 36);
  put(8, "WAVEfmt ");
  d(16, 16);
  w(20, 1);
  w(22, c.channels);
  d(24, c.rate);
  d(28, c.rate * stride);
  w(32, stride);
  w(34, c.bits);
  put(36, "data");
  d(40, c.pcm.length);
  return new Blob([header, c.pcm as BlobPart], { type: "audio/wav" });
}
export function waveform(c: Clip, bars: number) {
  const stride = (c.bits * c.channels) / 8;
  const v = new DataView(c.pcm.buffer, c.pcm.byteOffset, c.pcm.byteLength);
  const n = Math.floor(c.pcm.length / stride),
    step = n / bars;
  return Array.from({ length: bars }, (_, i) => {
    let peak = 0;
    for (
      let j = Math.floor(i * step);
      j < Math.min(n, (i + 1) * step);
      j += Math.max(1, Math.floor(step / 500))
    ) {
      peak = Math.max(
        peak,
        Math.abs(c.bits === 8 ? (v.getUint8(j) - 128) / 128 : v.getInt16(j * stride, true) / 32768),
      );
    }
    return peak;
  });
}
