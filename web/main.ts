import initWasm, {
  import_level_file,
  set_sound_enabled,
  start_game,
  switch_language_data,
  trigger_action,
} from "./pkg/tim2_web.js";

const overlay = document.getElementById("loading-overlay") as HTMLDivElement;
const progressFill = document.getElementById("progress-fill") as HTMLDivElement;
const progressStatus = document.getElementById("progress-status") as HTMLDivElement;
const canvas = document.getElementById("tim2-canvas") as HTMLCanvasElement;
const canvasFrame = document.getElementById("canvas-frame") as HTMLDivElement;
const langSelect = document.getElementById("lang-select") as HTMLSelectElement;
const btnAudio = document.getElementById("btn-audio") as HTMLButtonElement;
const btnFullscreen = document.getElementById("btn-fullscreen") as HTMLButtonElement;

// Web Audio API engine for original 8-bit unsigned 11025 Hz SX_*.RAW sound effects.
// Includes AudioBuffer caching, DC-offset removal + 2ms fade ramps (no clicks/pops),
// DynamicsCompressorNode limiting, per-ID cooldown, polyphony cap, and reliable unlock.
const SFX_SAMPLE_RATE = 11025;
const SFX_COOLDOWN_MS = 70;
const SFX_MAX_VOICES = 4;

let audioCtx: AudioContext | null = null;
let masterGain: GainNode | null = null;
let compressor: DynamicsCompressorNode | null = null;
let audioEnabled = true;

const bufferCache = new Map<number, AudioBuffer>();
const lastPlayedMs = new Map<number, number>();
const activeVoices: AudioBufferSourceNode[] = [];

function ensureAudio(): AudioContext | null {
  if (!audioEnabled) return null;
  if (!audioCtx) {
    const Ctx = window.AudioContext || (window as any).webkitAudioContext;
    if (!Ctx) return null;
    audioCtx = new Ctx();
    compressor = audioCtx.createDynamicsCompressor();
    compressor.threshold.value = -12;
    compressor.knee.value = 18;
    compressor.ratio.value = 6;
    compressor.attack.value = 0.003;
    compressor.release.value = 0.1;

    masterGain = audioCtx.createGain();
    masterGain.gain.value = 0.6;
    compressor.connect(masterGain);
    masterGain.connect(audioCtx.destination);
  }
  if (audioCtx.state === "suspended") {
    void audioCtx.resume();
  }
  return audioCtx;
}

function decodeRawPcm(ctx: AudioContext, pcm: Uint8Array): AudioBuffer {
  // Estimate silence DC offset (TIM2 RAW files often sit at 129 instead of 128).
  const edge = Math.min(32, pcm.length);
  let sum = 0;
  for (let i = 0; i < edge; i++) sum += pcm[i];
  const edgeMean = edge > 0 ? sum / edge : 128;
  const dc = edgeMean >= 120 && edgeMean <= 136 ? edgeMean : 128;

  // Build normalized float samples with 2ms fade-in / fade-out to avoid DC pops.
  const samples = new Float32Array(pcm.length);
  const fadeLen = Math.min(22, Math.floor(pcm.length / 4));
  for (let i = 0; i < pcm.length; i++) {
    let s = (pcm[i] - dc) / 128;
    if (i < fadeLen) {
      s *= i / fadeLen;
    } else if (i >= pcm.length - fadeLen) {
      s *= (pcm.length - 1 - i) / fadeLen;
    }
    samples[i] = s;
  }

  try {
    const buf = ctx.createBuffer(1, samples.length, SFX_SAMPLE_RATE);
    buf.getChannelData(0).set(samples);
    return buf;
  } catch {
    // Fallback: linearly resample to ctx.sampleRate if browser rejects 11025 Hz.
    const ratio = ctx.sampleRate / SFX_SAMPLE_RATE;
    const outLen = Math.max(1, Math.round(samples.length * ratio));
    const buf = ctx.createBuffer(1, outLen, ctx.sampleRate);
    const dst = buf.getChannelData(0);
    for (let i = 0; i < outLen; i++) {
      const pos = i / ratio;
      const idx = Math.floor(pos);
      const frac = pos - idx;
      const a = samples[idx] ?? 0;
      const b = samples[Math.min(idx + 1, samples.length - 1)] ?? a;
      dst[i] = a + (b - a) * frac;
    }
    return buf;
  }
}

function startVoice(ctx: AudioContext, buf: AudioBuffer) {
  if (!compressor) return;
  while (activeVoices.length >= SFX_MAX_VOICES) {
    const oldest = activeVoices.shift();
    try {
      oldest?.stop();
    } catch {
      // ignore
    }
  }
  const src = ctx.createBufferSource();
  src.buffer = buf;
  src.connect(compressor);
  activeVoices.push(src);
  src.onended = () => {
    const idx = activeVoices.indexOf(src);
    if (idx >= 0) activeVoices.splice(idx, 1);
  };
  src.start();
}

(window as any).__tim2PlayRawSfx = (id: number, pcm: Uint8Array) => {
  const ctx = ensureAudio();
  if (!ctx || pcm.length === 0) return;

  const now = performance.now();
  const prev = lastPlayedMs.get(id) ?? 0;
  if (now - prev < SFX_COOLDOWN_MS) return;
  lastPlayedMs.set(id, now);

  let buf = bufferCache.get(id);
  if (!buf) {
    buf = decodeRawPcm(ctx, pcm);
    bufferCache.set(id, buf);
  }

  if (ctx.state === "running") {
    startVoice(ctx, buf);
  } else {
    void ctx.resume().then(() => {
      if (audioEnabled && ctx.state === "running") {
        startVoice(ctx, buf!);
      }
    });
  }
};

(window as any).__tim2StopAllSfx = () => {
  while (activeVoices.length > 0) {
    const src = activeVoices.pop();
    try {
      src?.stop();
    } catch {
      // ignore
    }
  }
};

(window as any).__tim2DownloadFile = (filename: string, bytes: Uint8Array) => {
  const blob = new Blob([bytes.slice()], { type: "application/octet-stream" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
};

(window as any).__tim2RequestUpload = () => {
  const input = document.createElement("input");
  input.type = "file";
  input.accept = ".lev,.LEV";
  input.onchange = async () => {
    const file = input.files?.[0];
    if (!file) return;
    const buf = new Uint8Array(await file.arrayBuffer());
    import_level_file(file.name, buf);
    canvas.focus();
  };
  input.click();
};

// Capture-phase listeners ensure canvas prevent_default_event_handling never blocks unlock.
for (const evt of ["pointerdown", "mousedown", "touchstart", "keydown"]) {
  window.addEventListener(evt, () => ensureAudio(), { capture: true, passive: true });
}

function formatMB(bytes: number): string {
  return (bytes / (1024 * 1024)).toFixed(1);
}

async function fetchWithProgress(
  url: string,
  onProgress: (loaded: number, total: number) => void
): Promise<Uint8Array> {
  const resp = await fetch(url);
  if (!resp.ok) {
    throw new Error(`Failed to fetch ${url}: HTTP ${resp.status}`);
  }
  const uncompHeader = Number(resp.headers.get("X-Uncompressed-Length") || 0);
  const contentLen = Number(resp.headers.get("Content-Length") || 0);
  const total = uncompHeader || contentLen || 0;

  if (!resp.body) {
    const buf = new Uint8Array(await resp.arrayBuffer());
    onProgress(buf.length, buf.length);
    return buf;
  }

  const reader = resp.body.getReader();
  const chunks: Uint8Array[] = [];
  let loaded = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    chunks.push(value);
    loaded += value.length;
    onProgress(loaded, total);
  }

  const out = new Uint8Array(loaded);
  let offset = 0;
  for (const chunk of chunks) {
    out.set(chunk, offset);
    offset += chunk.length;
  }
  return out;
}

async function boot() {
  try {
    const wasmUrl = new URL("./pkg/tim2_web_bg.wasm", import.meta.url).toString();
    const archiveFiles = [
      "RESOURCE.MAP",
      "RESOURCE.001",
      "ENGLISH.DAT",
      "RESOURCE.CFG",
      "TIM2.SX",
    ];

    let wasmLoaded = 0;
    let wasmTotal = 0;
    let archivesDone = 0;

    const updateBar = (phaseText?: string) => {
      const wasmFrac = wasmTotal > 0 ? Math.min(1, wasmLoaded / wasmTotal) : wasmLoaded > 0 ? 0.5 : 0;
      const archFrac = archivesDone / archiveFiles.length;
      const pct = Math.round(wasmFrac * 55 + archFrac * 35);
      progressFill.style.width = `${Math.max(3, pct)}%`;
      if (phaseText) {
        progressStatus.textContent = phaseText;
      } else if (wasmTotal > 0) {
        progressStatus.textContent = `Downloading WebAssembly… ${formatMB(wasmLoaded)} / ${formatMB(wasmTotal)} MB  |  Archives ${archivesDone}/${archiveFiles.length}`;
      } else {
        progressStatus.textContent = `Downloading WebAssembly… ${formatMB(wasmLoaded)} MB  |  Archives ${archivesDone}/${archiveFiles.length}`;
      }
    };

    updateBar("Downloading WebAssembly & original archives…");

    const wasmPromise = fetchWithProgress(wasmUrl, (loaded, total) => {
      wasmLoaded = loaded;
      wasmTotal = total;
      updateBar();
    });

    const archivesPromise = Promise.all(
      archiveFiles.map(async (f) => {
        const resp = await fetch(`/game/${encodeURIComponent(f)}`);
        if (!resp.ok) {
          throw new Error(`Failed to load /game/${f}: HTTP ${resp.status}`);
        }
        const buf = new Uint8Array(await resp.arrayBuffer());
        archivesDone += 1;
        updateBar();
        return buf;
      })
    );

    const [wasmBytes, [resMap, res001, engDat, resCfg, tim2Sx]] = await Promise.all([
      wasmPromise,
      archivesPromise,
    ]);

    progressFill.style.width = "92%";
    progressStatus.textContent = "Compiling WebAssembly module…";
    await new Promise((r) => requestAnimationFrame(r));

    await initWasm({ module_or_path: wasmBytes });

    progressFill.style.width = "98%";
    progressStatus.textContent = "Starting Bevy engine…";
    await new Promise((r) => requestAnimationFrame(r));

    overlay.classList.add("hidden");
    canvas.focus();

    // Bevy's app.run() takes over via requestAnimationFrame and may throw
    // winit's control-flow exception intentionally on wasm.
    try {
      start_game(resMap, res001, "ENGLISH.DAT", engDat, resCfg, tim2Sx);
    } catch (err: any) {
      const msg = String(err?.message || err);
      if (!msg.includes("Using exceptions for control flow")) {
        throw err;
      }
    }
  } catch (err: any) {
    overlay.classList.remove("hidden");
    progressStatus.textContent = `Error: ${err?.message || err}`;
    progressFill.style.background = "#e04f5f";
    console.error("TIM2 boot failed:", err);
  }
}

document.getElementById("btn-menu")?.addEventListener("click", () => {
  trigger_action("menu");
  canvas.focus();
});
document.getElementById("btn-picker")?.addEventListener("click", () => {
  trigger_action("picker");
  canvas.focus();
});
document.getElementById("btn-workshop")?.addEventListener("click", () => {
  trigger_action("workshop");
  canvas.focus();
});
document.getElementById("btn-run")?.addEventListener("click", () => {
  trigger_action("run");
  canvas.focus();
});

btnAudio.addEventListener("click", () => {
  audioEnabled = !audioEnabled;
  set_sound_enabled(audioEnabled);
  btnAudio.textContent = audioEnabled ? "SFX: On" : "SFX: Off";
  canvas.focus();
});

btnFullscreen.addEventListener("click", () => {
  if (!document.fullscreenElement) {
    void canvasFrame.requestFullscreen();
  } else {
    void document.exitFullscreen();
  }
  canvas.focus();
});

langSelect.addEventListener("change", async () => {
  const filename = langSelect.value;
  try {
    const resp = await fetch(`/game/${encodeURIComponent(filename)}`);
    if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
    const data = new Uint8Array(await resp.arrayBuffer());
    switch_language_data(filename, data);
    canvas.focus();
  } catch (err) {
    console.error("Failed to switch language:", err);
  }
});

void boot();
