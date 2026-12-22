import initWasm, {
  abort_live_drag,
  apply_selected_action,
  begin_live_bin_drag,
  begin_live_workshop_drag,
  cancel_drag,
  export_current_lev,
  export_draft,
  get_overlay_json,
  get_part_catalog_json,
  get_puzzle_catalog_json,
  get_ui_state_json,
  import_draft,
  import_level_file,
  load_puzzle,
  notify_cd_track_ended,
  open_help,
  open_music_box,
  place_from_bin_at,
  place_workshop_part_at,
  pointer_down,
  pointer_move,
  pointer_up,
  rec_play_bytes,
  rec_play_resource,
  rec_start,
  rec_stop_export,
  rec_stop_playback,
  redo,
  render_part_icon_rgba,
  reset_puzzle,
  set_enhanced_mode,
  set_env_param,
  set_input_blocked,
  set_music_volume,
  set_paused,
  set_sfx_volume,
  set_sim_speed,
  set_sound_enabled,
  set_view_transform,
  start_bin_drag,
  start_game,
  step_once,
  switch_language_data,
  toggle_background,
  toggle_hints,
  toggle_pick_background,
  trigger_action,
  undo,
} from "./pkg/tim2_web.js";
import { EnhancedUI } from "./enhanced_ui";
import {
  createLocalCdSource,
  createLocalFolderSource,
  createServerCdSource,
  createServerFolderSource,
  type GameSource,
  type ServerSourceInfo,
} from "./game_source";

const SOURCE_PREF_KEY = "tim2_source_pref";

const overlay = document.getElementById("loading-overlay") as HTMLDivElement;
const overlaySubtitle = overlay.querySelector(".subtitle") as HTMLParagraphElement | null;
const progressFill = document.getElementById("progress-fill") as HTMLDivElement;
const progressStatus = document.getElementById("progress-status") as HTMLDivElement;
const canvas = document.getElementById("tim2-canvas") as HTMLCanvasElement;
const canvasFrame = document.getElementById("canvas-frame") as HTMLDivElement;
const overlayCanvas = document.getElementById("tim2-overlay") as HTMLCanvasElement;
const langSelect = document.getElementById("lang-select") as HTMLSelectElement;
const btnSource = document.getElementById("btn-source") as HTMLButtonElement;
const sourceModal = document.getElementById("source-modal") as HTMLDivElement;
const btnAudio = document.getElementById("btn-audio") as HTMLButtonElement;
const btnFullscreen = document.getElementById("btn-fullscreen") as HTMLButtonElement;
let enhancedUI: EnhancedUI | null = null;
let activeSource: GameSource | null = null;
let serverSourceInfo: ServerSourceInfo | null = null;
let engineStarted = false;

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

// --- Original Red Book CD Audio Streaming (sourced from active GameSource when available) ---
let musicGain: GainNode | null = null;
let musicSource: AudioBufferSourceNode | null = null;
let musicVolume = 0.66;
let activeMusicTrack: number | null = null;
let musicFetchToken = 0;
const cdBufferCache = new Map<number, AudioBuffer>();

function stopMusicSource() {
  musicFetchToken += 1;
  activeMusicTrack = null;
  if (musicSource) {
    try {
      musicSource.onended = null;
      musicSource.stop();
    } catch {
      // ignore
    }
    musicSource = null;
  }
}

function playCdBuffer(ctx: AudioContext, track: number, buf: AudioBuffer) {
  if (!musicGain) {
    musicGain = ctx.createGain();
    musicGain.gain.value = musicVolume * 0.45;
    musicGain.connect(ctx.destination);
  }
  musicGain.gain.value = musicVolume * 0.45;
  const src = ctx.createBufferSource();
  src.buffer = buf;
  src.connect(musicGain);
  src.onended = () => {
    if (activeMusicTrack === track && musicSource === src) {
      activeMusicTrack = null;
      musicSource = null;
      notify_cd_track_ended();
    }
  };
  musicSource = src;
  activeMusicTrack = track;
  src.start();
}

(window as any).__tim2PlayCdTrack = async (track: number) => {
  if (!activeSource?.hasCdAudio || !activeSource.readCdTrackPcm) return;
  const ctx = ensureAudio();
  if (!ctx) return;
  if (activeMusicTrack === track) return;
  stopMusicSource();
  const token = ++musicFetchToken;
  let buf = cdBufferCache.get(track);
  if (!buf) {
    try {
      const raw = await activeSource.readCdTrackPcm(track);
      if (!raw || raw.byteLength < 4 || token !== musicFetchToken) return;
      const samples = Math.floor(raw.byteLength / 4);
      const ab = ctx.createBuffer(2, samples, 44100);
      const chL = ab.getChannelData(0);
      const chR = ab.getChannelData(1);
      const view = new DataView(raw.buffer, raw.byteOffset, raw.byteLength);
      for (let i = 0; i < samples; i++) {
        chL[i] = view.getInt16(i * 4, true) / 32768;
        chR[i] = view.getInt16(i * 4 + 2, true) / 32768;
      }
      buf = ab;
      // Keep cache bounded to 4 tracks (~60MB PCM max).
      if (cdBufferCache.size >= 4) {
        const oldest = cdBufferCache.keys().next().value;
        if (oldest !== undefined) cdBufferCache.delete(oldest);
      }
      cdBufferCache.set(track, ab);
    } catch {
      return;
    }
  }
  if (token !== musicFetchToken) return;
  if (ctx.state === "running") {
    playCdBuffer(ctx, track, buf);
  } else {
    void ctx.resume().then(() => {
      if (token === musicFetchToken && ctx.state === "running") {
        playCdBuffer(ctx, track, buf!);
      }
    });
  }
};

(window as any).__tim2StopCdTrack = () => {
  stopMusicSource();
};

(window as any).__tim2SetMusicVolume = (v: number) => {
  musicVolume = Math.max(0, Math.min(1, v));
  if (musicGain) {
    musicGain.gain.value = musicVolume * 0.45;
  }
};

(window as any).__tim2SetSfxVolume = (v: number) => {
  const clamped = Math.max(0, Math.min(1, v));
  if (masterGain) {
    masterGain.gain.value = clamped * 0.8;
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

function navigateWithSource(sourceParam: string) {
  const url = new URL(window.location.href);
  url.searchParams.set("source", sourceParam);
  window.location.href = url.pathname + url.search + url.hash;
}

function closeSourceModal() {
  sourceModal.classList.add("hidden");
  if (engineStarted) {
    set_input_blocked(false);
    canvas.focus();
  }
}

function syncLanguageSelect(source: GameSource): string {
  const avail = source.availableLanguages();
  const availSet = new Set(avail.map((l) => l.toUpperCase()));
  for (const opt of Array.from(langSelect.options)) {
    const ok = availSet.size === 0 || availSet.has(opt.value.toUpperCase());
    opt.disabled = !ok;
  }
  const chosen = avail.includes("ENGLISH.DAT") ? "ENGLISH.DAT" : avail[0] ?? "ENGLISH.DAT";
  langSelect.value = chosen;
  return chosen;
}

function openSourceModal(preBoot: boolean, initialError?: string) {
  sourceModal.innerHTML = "";
  const card = document.createElement("div");
  card.className = "source-card";

  const hdr = document.createElement("div");
  hdr.className = "modal-hdr";
  const h2 = document.createElement("h2");
  h2.textContent = "Game Data Source";
  hdr.append(h2);
  if (!preBoot) {
    const closeBtn = document.createElement("button");
    closeBtn.className = "icon-btn";
    closeBtn.type = "button";
    closeBtn.textContent = "✕";
    closeBtn.addEventListener("click", closeSourceModal);
    hdr.append(closeBtn);
  }
  card.append(hdr);

  if (activeSource) {
    const pill = document.createElement("div");
    pill.className = "source-active-pill";
    pill.textContent = `Active: ${activeSource.label}`;
    card.append(pill);
  }

  const errBox = document.createElement("div");
  errBox.className = initialError ? "source-error" : "source-error hidden";
  errBox.textContent = initialError ?? "";
  card.append(errBox);

  const showErr = (msg: string) => {
    errBox.textContent = msg;
    errBox.classList.remove("hidden");
  };

  const options = document.createElement("div");
  options.className = "source-options";

  const addOption = (
    title: string,
    desc: string,
    tag: string,
    tagMuted: boolean,
    disabled: boolean,
    onClick: () => void
  ) => {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "source-option";
    btn.disabled = disabled;
    const left = document.createElement("div");
    const st = document.createElement("strong");
    st.textContent = title;
    const sm = document.createElement("small");
    sm.textContent = desc;
    left.append(st, sm);
    const badge = document.createElement("span");
    badge.className = tagMuted ? "source-tag muted" : "source-tag";
    badge.textContent = tag;
    btn.append(left, badge);
    btn.addEventListener("click", onClick);
    options.append(btn);
  };

  // Server sources (if detected by /game-source.json).
  if (serverSourceInfo?.hasCdImage) {
    const binName = decodeURIComponent(serverSourceInfo.cdBin?.split("/").pop() || "tim2.bin");
    const hasCue = Boolean(serverSourceInfo.cdCue);
    addOption(
      `Server CD Image (${binName})`,
      hasCue
        ? "Reads ISO9660 files directly via HTTP Range requests + Red Book music."
        : "Reads ISO9660 files directly via HTTP Range requests (no .cue found).",
      hasCue ? "CD Audio On" : "No CD Audio",
      !hasCue,
      false,
      async () => {
        localStorage.setItem(SOURCE_PREF_KEY, "cd");
        if (!preBoot) {
          navigateWithSource("cd");
          return;
        }
        try {
          const src = await createServerCdSource(serverSourceInfo!);
          closeSourceModal();
          await bootWithSource(src);
        } catch (err: any) {
          showErr(String(err?.message || err));
        }
      }
    );
  }

  if (serverSourceInfo?.hasLooseFiles) {
    addOption(
      "Server Game Folder (/game/)",
      "Loads loose original files from the server folder (RESOURCE.MAP, RESOURCE.001, *.DAT).",
      "No CD Audio",
      true,
      false,
      () => {
        localStorage.setItem(SOURCE_PREF_KEY, "folder");
        if (!preBoot) {
          navigateWithSource("folder");
          return;
        }
        closeSourceModal();
        void bootWithSource(createServerFolderSource(serverSourceInfo!.availableLooseLanguages));
      }
    );
  }

  // Local browser file pickers (zero server upload).
  const cdInput = document.createElement("input");
  cdInput.type = "file";
  cdInput.multiple = true;
  cdInput.accept = ".bin,.cue,.iso,.BIN,.CUE,.ISO";
  cdInput.onchange = async () => {
    if (!cdInput.files || cdInput.files.length === 0) return;
    try {
      const src = await createLocalCdSource(cdInput.files);
      closeSourceModal();
      await bootWithSource(src);
    } catch (err: any) {
      showErr(String(err?.message || err));
    }
  };

  const folderInput = document.createElement("input");
  folderInput.type = "file";
  folderInput.multiple = true;
  (folderInput as any).webkitdirectory = true;
  folderInput.onchange = async () => {
    if (!folderInput.files || folderInput.files.length === 0) return;
    try {
      const src = createLocalFolderSource(folderInput.files);
      closeSourceModal();
      await bootWithSource(src);
    } catch (err: any) {
      showErr(String(err?.message || err));
    }
  };

  addOption(
    "Open Local CD Image (.bin + .cue or .iso)",
    preBoot
      ? "Select your .bin/.cue pair (or .iso) directly in the browser — nothing is uploaded."
      : "Reloads into the source picker so you can select a local CD image.",
    "Local File",
    false,
    false,
    () => {
      if (!preBoot) {
        navigateWithSource("pick");
      } else {
        cdInput.click();
      }
    }
  );

  addOption(
    "Open Local Game Folder",
    preBoot
      ? "Select a folder containing RESOURCE.MAP, RESOURCE.001, and *.DAT files (no CD music)."
      : "Reloads into the source picker so you can select a local game folder.",
    "No CD Audio",
    true,
    false,
    () => {
      if (!preBoot) {
        navigateWithSource("pick");
      } else {
        folderInput.click();
      }
    }
  );

  card.append(options);

  if (preBoot) {
    const drop = document.createElement("div");
    drop.className = "source-dropzone";
    drop.textContent = "Drag & drop a .bin + .cue pair (or .iso) here";
    drop.addEventListener("dragover", (e) => {
      e.preventDefault();
      drop.classList.add("dragover");
    });
    drop.addEventListener("dragleave", () => drop.classList.remove("dragover"));
    drop.addEventListener("drop", async (e) => {
      e.preventDefault();
      drop.classList.remove("dragover");
      const files = e.dataTransfer?.files;
      if (!files || files.length === 0) return;
      try {
        const src = await createLocalCdSource(files);
        closeSourceModal();
        await bootWithSource(src);
      } catch (err: any) {
        showErr(String(err?.message || err));
      }
    });
    card.append(drop);
  } else {
    const note = document.createElement("div");
    note.className = "source-note";
    note.textContent = "Switching game source reloads the engine cleanly with your saved progress preserved.";
    card.append(note);
  }

  sourceModal.append(card);
  sourceModal.classList.remove("hidden");
  if (engineStarted) {
    set_input_blocked(true);
  }
}

async function fetchServerSourceInfo(): Promise<ServerSourceInfo | null> {
  try {
    const resp = await fetch("./game-source.json", { cache: "no-store" });
    if (!resp.ok) return null;
    return (await resp.json()) as ServerSourceInfo;
  } catch {
    return null;
  }
}

async function bootWithSource(source: GameSource) {
  activeSource = source;
  btnSource.textContent = source.hasCdAudio ? "Source: CD" : "Source: Folder";
  btnSource.title = `Active: ${source.label} (click to switch)`;
  if (overlaySubtitle) {
    overlaySubtitle.textContent = source.hasCdAudio
      ? `Loading unmodified DOS files from ${source.label} (ISO9660 + Red Book audio)`
      : `Loading unmodified DOS files from ${source.label} (no CD audio music)`;
  }

  try {
    overlay.classList.remove("hidden");
    const defaultLang = syncLanguageSelect(source);
    const wasmUrl = new URL("./pkg/tim2_web_bg.wasm", import.meta.url).toString();
    const totalFiles = 5;

    let wasmLoaded = 0;
    let wasmTotal = 0;
    let archivesDone = 0;

    const updateBar = (phaseText?: string) => {
      const wasmFrac = wasmTotal > 0 ? Math.min(1, wasmLoaded / wasmTotal) : wasmLoaded > 0 ? 0.5 : 0;
      const archFrac = archivesDone / totalFiles;
      const pct = Math.round(wasmFrac * 55 + archFrac * 35);
      progressFill.style.width = `${Math.max(3, pct)}%`;
      progressFill.style.background = "";
      if (phaseText) {
        progressStatus.textContent = phaseText;
      } else if (wasmTotal > 0) {
        progressStatus.textContent = `Downloading WebAssembly… ${formatMB(wasmLoaded)} / ${formatMB(wasmTotal)} MB  |  Archives ${archivesDone}/${totalFiles}`;
      } else {
        progressStatus.textContent = `Downloading WebAssembly… ${formatMB(wasmLoaded)} MB  |  Archives ${archivesDone}/${totalFiles}`;
      }
    };

    updateBar(`Loading WebAssembly & ${source.label}…`);

    const wasmPromise = fetchWithProgress(wasmUrl, (loaded, total) => {
      wasmLoaded = loaded;
      wasmTotal = total;
      updateBar();
    });

    const loadReq = async (name: string) => {
      const buf = await source.readFile(name);
      archivesDone += 1;
      updateBar();
      return buf;
    };
    const loadOpt = async (name: string) => {
      const buf = await source.readOptionalFile(name);
      archivesDone += 1;
      updateBar();
      return buf;
    };

    const archivesPromise = Promise.all([
      loadReq("RESOURCE.MAP"),
      loadReq("RESOURCE.001"),
      loadReq(defaultLang),
      loadOpt("RESOURCE.CFG"),
      loadOpt("TIM2.SX"),
    ]);

    const [wasmBytes, [resMap, res001, langDat, resCfg, tim2Sx]] = await Promise.all([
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
    engineStarted = true;
    try {
      start_game(resMap, res001, defaultLang, langDat, resCfg, tim2Sx);
    } catch (err: any) {
      const msg = String(err?.message || err);
      if (!msg.includes("Using exceptions for control flow")) {
        throw err;
      }
    }

    // Initialize Enhanced Mode UI controller after the engine is live.
    enhancedUI = new EnhancedUI(
      {
        set_enhanced_mode,
        set_input_blocked,
        set_sim_speed,
        set_paused,
        step_once,
        undo,
        redo,
        reset_puzzle,
        load_puzzle,
        start_bin_drag,
        place_from_bin_at,
        place_workshop_part_at,
        begin_live_bin_drag,
        begin_live_workshop_drag,
        abort_live_drag,
        apply_selected_action,
        cancel_drag,
        set_view_transform,
        pointer_move,
        pointer_down,
        pointer_up,
        get_ui_state_json,
        get_overlay_json,
        get_puzzle_catalog_json,
        get_part_catalog_json,
        render_part_icon_rgba,
        export_draft,
        import_draft,
        export_current_lev,
        rec_start,
        rec_stop_export,
        rec_play_resource,
        rec_play_bytes,
        rec_stop_playback,
        set_music_volume,
        set_sfx_volume,
        set_env_param,
        toggle_hints,
        toggle_background,
        toggle_pick_background,
        open_music_box,
        open_help,
        trigger_action,
        set_sound_enabled,
        import_level_file,
      },
      canvas,
      canvasFrame,
      overlayCanvas,
      { hasCdAudio: source.hasCdAudio, label: source.label }
    );
  } catch (err: any) {
    overlay.classList.remove("hidden");
    progressStatus.textContent = `Error: ${err?.message || err}`;
    progressFill.style.background = "#e04f5f";
    console.error("TIM2 boot failed:", err);
  }
}

async function boot() {
  serverSourceInfo = await fetchServerSourceInfo();
  const params = new URLSearchParams(window.location.search);
  const urlSource = params.get("source");
  const pref = urlSource ?? localStorage.getItem(SOURCE_PREF_KEY);

  if (urlSource === "pick") {
    progressStatus.textContent = "Choose a game data source…";
    openSourceModal(true);
    return;
  }

  try {
    if (pref === "folder" && serverSourceInfo?.hasLooseFiles) {
      await bootWithSource(createServerFolderSource(serverSourceInfo.availableLooseLanguages));
      return;
    }
    if (pref === "cd" && serverSourceInfo?.hasCdImage) {
      const src = await createServerCdSource(serverSourceInfo);
      await bootWithSource(src);
      return;
    }
    if (serverSourceInfo?.hasCdImage) {
      const src = await createServerCdSource(serverSourceInfo);
      await bootWithSource(src);
      return;
    }
    if (serverSourceInfo?.hasLooseFiles) {
      await bootWithSource(createServerFolderSource(serverSourceInfo.availableLooseLanguages));
      return;
    }
  } catch (err: any) {
    openSourceModal(true, String(err?.message || err));
    return;
  }

  progressStatus.textContent = "Choose a CD image or game folder…";
  openSourceModal(true);
}

btnSource.addEventListener("click", () => {
  openSourceModal(!engineStarted);
});
sourceModal.addEventListener("click", (e) => {
  if (e.target === sourceModal && engineStarted) {
    closeSourceModal();
  }
});

document.getElementById("btn-menu")?.addEventListener("click", () => {
  trigger_action("menu");
  canvas.focus();
});
document.getElementById("btn-picker")?.addEventListener("click", () => {
  if (enhancedUI) {
    enhancedUI.handlePuzzlesButton();
  } else {
    trigger_action("picker");
    canvas.focus();
  }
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
  enhancedUI?.setSoundEnabledFromOutside(audioEnabled);
  btnAudio.textContent = audioEnabled ? "SFX: On" : "SFX: Off";
  canvas.focus();
});

btnFullscreen.addEventListener("click", () => {
  if (!document.fullscreenElement) {
    const target = enhancedUI?.isEnhanced() ? document.documentElement : canvasFrame;
    void target.requestFullscreen();
  } else {
    void document.exitFullscreen();
  }
  canvas.focus();
});

document.addEventListener("fullscreenchange", () => {
  btnFullscreen.textContent = document.fullscreenElement ? "Exit FS" : "Fullscreen";
  enhancedUI?.onResize();
});

(window as any).__tim2SwitchLanguage = async (filename: string) => {
  if (!activeSource) return;
  try {
    const data = await activeSource.readFile(filename);
    switch_language_data(filename, data);
    langSelect.value = filename;
    setTimeout(() => enhancedUI?.refreshCatalog(), 200);
  } catch (err) {
    console.error("Failed to switch language:", err);
  }
};

langSelect.addEventListener("change", async () => {
  if (!activeSource) return;
  const filename = langSelect.value;
  try {
    const data = await activeSource.readFile(filename);
    switch_language_data(filename, data);
    setTimeout(() => enhancedUI?.refreshCatalog(), 200);
    canvas.focus();
  } catch (err) {
    console.error("Failed to switch language:", err);
  }
});

void boot();
