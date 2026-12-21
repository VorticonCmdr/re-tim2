import initWasm, {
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

// Web Audio API bridge for original 8-bit unsigned 11025 Hz SX_*.RAW sound effects.
let audioCtx: AudioContext | null = null;
let audioEnabled = true;
const activeSources = new Set<AudioBufferSourceNode>();

function ensureAudio(): AudioContext | null {
  if (!audioEnabled) return null;
  if (!audioCtx) {
    const Ctx = window.AudioContext || (window as any).webkitAudioContext;
    if (Ctx) {
      audioCtx = new Ctx();
    }
  }
  if (audioCtx && audioCtx.state === "suspended") {
    void audioCtx.resume();
  }
  return audioCtx;
}

(window as any).__tim2PlayRawSfx = (_id: number, pcm: Uint8Array) => {
  const ctx = ensureAudio();
  if (!ctx || pcm.length === 0) return;
  const sampleRate = 11025;
  const buf = ctx.createBuffer(1, pcm.length, sampleRate);
  const chan = buf.getChannelData(0);
  for (let i = 0; i < pcm.length; i++) {
    chan[i] = (pcm[i] - 128) / 128;
  }
  const src = ctx.createBufferSource();
  src.buffer = buf;
  const gain = ctx.createGain();
  gain.gain.value = 0.45;
  src.connect(gain);
  gain.connect(ctx.destination);
  activeSources.add(src);
  src.onended = () => activeSources.delete(src);
  src.start();
};

(window as any).__tim2StopAllSfx = () => {
  for (const src of activeSources) {
    try {
      src.stop();
    } catch {
      // ignore
    }
  }
  activeSources.clear();
};

window.addEventListener("pointerdown", () => ensureAudio(), { passive: true });
window.addEventListener("keydown", () => ensureAudio(), { passive: true });

async function fetchOriginal(
  filename: string,
  index: number,
  total: number
): Promise<Uint8Array> {
  const url = `/game/${encodeURIComponent(filename)}`;
  progressStatus.textContent = `Loading ${filename} (${index + 1}/${total})…`;
  const resp = await fetch(url);
  if (!resp.ok) {
    throw new Error(`Failed to load ${url}: HTTP ${resp.status}`);
  }
  const buf = await resp.arrayBuffer();
  const pct = Math.round(((index + 1) / total) * 85);
  progressFill.style.width = `${pct}%`;
  return new Uint8Array(buf);
}

async function boot() {
  try {
    progressStatus.textContent = "Initializing WebAssembly module…";
    await initWasm();
    progressFill.style.width = "10%";

    const files = [
      "RESOURCE.MAP",
      "RESOURCE.001",
      "ENGLISH.DAT",
      "RESOURCE.CFG",
      "TIM2.SX",
    ];
    const [resMap, res001, engDat, resCfg, tim2Sx] = await Promise.all(
      files.map((f, i) => fetchOriginal(f, i, files.length))
    );

    progressFill.style.width = "95%";
    progressStatus.textContent = "Starting Bevy engine…";
    await new Promise((r) => requestAnimationFrame(r));

    overlay.classList.add("hidden");
    canvas.focus();

    // Note: Bevy's app.run() takes over via requestAnimationFrame and may throw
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
