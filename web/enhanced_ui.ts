import {
  clearIconCache,
  getPartEntry,
  getPartIconDataUrl,
  getWorkshopCatalogEntries,
  PART_CATEGORIES,
  type PartCategory,
  setLocalizedCatalog,
} from "./part_catalog";
import {
  computeTransform,
  type OverlayData,
  PlayfieldOverlay,
  screenToWorld,
  worldToScreen,
} from "./overlay";

export interface WasmBridge {
  set_enhanced_mode(enabled: boolean): void;
  set_input_blocked(blocked: boolean): void;
  set_sim_speed(speed: number): void;
  set_paused(paused: boolean): void;
  step_once(): void;
  undo(): boolean;
  redo(): boolean;
  reset_puzzle(): void;
  load_puzzle(index: number, puzzle_mode: boolean): boolean;
  start_bin_drag(slot_idx: number): void;
  place_from_bin_at(slot_idx: number, wx: number, wy: number): boolean;
  place_workshop_part_at(part_type: number, wx: number, wy: number): boolean;
  begin_live_bin_drag(slot_idx: number, wx: number, wy: number): boolean;
  begin_live_workshop_drag(part_type: number, wx: number, wy: number): boolean;
  abort_live_drag(): void;
  apply_selected_action(action: string): boolean;
  cancel_drag(): void;
  set_view_transform(zoom: number, pan_x: number, pan_y: number): void;
  pointer_move(lx: number, ly: number): void;
  pointer_down(lx: number, ly: number, right_button: boolean): void;
  pointer_up(lx: number, ly: number): void;
  get_ui_state_json(): string;
  get_overlay_json(): string;
  get_puzzle_catalog_json(): string;
  get_part_catalog_json(): string;
  render_part_icon_rgba(part_type: number, size: number): Uint8Array;
  export_draft(): Uint8Array;
  import_draft(puzzle_idx: number, bytes: Uint8Array): void;
  export_current_lev(): Uint8Array;
  rec_start(): void;
  rec_stop_export(): Uint8Array;
  rec_play_resource(name: string): boolean;
  rec_play_bytes(bytes: Uint8Array): boolean;
  rec_stop_playback(): void;
  set_music_volume(vol: number): void;
  set_sfx_volume(vol: number): void;
  set_env_param(gravity: number, air_density: number): void;
  toggle_hints(): void;
  toggle_background(): void;
  toggle_pick_background(): void;
  open_music_box(): void;
  open_help(): void;
  trigger_action(action: string): void;
  set_sound_enabled(enabled: boolean): void;
  import_level_file(filename: string, bytes: Uint8Array): void;
}

interface SelectedInfo {
  id: number;
  part_type: number;
  x: number;
  y: number;
  w: number;
  h: number;
  locked: boolean;
  can_flip_h: boolean;
  can_flip_v: boolean;
  can_rotate: boolean;
  can_resize_h: boolean;
  can_resize_v: boolean;
  is_prog: boolean;
  frame: number;
  state: number;
  span_a: number;
}

interface HoveredInfo {
  id: number;
  part_type: number;
  x: number;
  y: number;
  w: number;
  h: number;
  locked: boolean;
}

interface BinSlot {
  slot: number;
  part_type: number;
  count: number;
}

interface GoalInfo {
  part_type: number;
  required: number;
  matched: number;
  satisfied: boolean;
}

interface UiState {
  mode: string;
  enhanced_mode: boolean;
  fb_width: number;
  fb_height: number;
  running: boolean;
  paused: boolean;
  sim_speed: number;
  workshop_mode: boolean;
  current_puzzle: number;
  puzzle_bin: number;
  puzzle_bin_name: string;
  puzzle_title: string;
  goal_text: string;
  solved_count: number;
  total_puzzles: number;
  current_solved: boolean;
  goal_status: number;
  run_frames: number;
  gravity: number;
  air_density: number;
  player_color: number;
  pick_background: boolean;
  show_background: boolean;
  scenery_count?: number;
  show_hints: boolean;
  show_solved_banner: boolean;
  status_message: string;
  can_undo: boolean;
  can_redo: boolean;
  has_trails: boolean;
  rec_recording: boolean;
  rec_playing: boolean;
  sound_enabled: boolean;
  origin_x: number;
  origin_y: number;
  is_text_input: boolean;
  drag_kind: string;
  selected: SelectedInfo | null;
  hovered: HoveredInfo | null;
  bin_slots: BinSlot[];
  goals: GoalInfo[];
}

interface PuzzleCatalogItem {
  index: number;
  filename: string;
  title: string;
  goal: string;
  bin: number;
  bin_name: string;
  solved: boolean;
}

const MODE_KEY = "tim2_ui_mode";
const SFX_VOL_KEY = "tim2_sfx_vol_v1";
const MUSIC_VOL_KEY = "tim2_music_vol_v1";
const DRAFT_PREFIX = "tim2_draft_v1_";
const GRID_KEY = "tim2_grid_v1";
const ZONES_KEY = "tim2_zones_v1";
const TRAILS_KEY = "tim2_trails_v1";
const CB_KEY = "tim2_colorblind_v1";

const TIER_NAMES = ["Tutorial", "Easy", "Medium", "Hard", "Genius", "Head-to-Head"];
const TOUR_RECS = [
  { file: "TOUR1.REC", label: "Tour 1 — Basics" },
  { file: "TOUR2.REC", label: "Tour 2 — Building" },
  { file: "TOUR3.REC", label: "Tour 3 — Belts & Ropes" },
  { file: "TOUR4.REC", label: "Tour 4 — Editing" },
  { file: "TOUR5.REC", label: "Tour 5 — Workshop" },
  { file: "TOUR6.REC", label: "Tour 6 — Finale" },
];

function bytesToBase64(bytes: Uint8Array): string {
  let bin = "";
  const step = 0x8000;
  for (let i = 0; i < bytes.length; i += step) {
    bin += String.fromCharCode(...bytes.subarray(i, i + step));
  }
  return btoa(bin);
}

function base64ToBytes(b64: string): Uint8Array {
  const bin = atob(b64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

function bytesToBase64Url(bytes: Uint8Array): string {
  return bytesToBase64(bytes).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

function base64UrlToBytes(str: string): Uint8Array {
  let s = str.replace(/-/g, "+").replace(/_/g, "/");
  while (s.length % 4) s += "=";
  return base64ToBytes(s);
}

async function compressForShare(bytes: Uint8Array): Promise<{ alg: string; data: string }> {
  try {
    if ("CompressionStream" in window) {
      const cs = new CompressionStream("deflate-raw");
      const writer = cs.writable.getWriter();
      await writer.write(new Uint8Array(bytes));
      await writer.close();
      const resp = new Response(cs.readable);
      const buf = new Uint8Array(await resp.arrayBuffer());
      return { alg: "d", data: bytesToBase64Url(buf) };
    }
  } catch {
    // fallback below
  }
  return { alg: "b", data: bytesToBase64Url(bytes) };
}

async function decompressFromShare(alg: string, data: string): Promise<Uint8Array> {
  const raw = base64UrlToBytes(data);
  if (alg === "d" && "DecompressionStream" in window) {
    const ds = new DecompressionStream("deflate-raw");
    const writer = ds.writable.getWriter();
    await writer.write(new Uint8Array(raw));
    await writer.close();
    const resp = new Response(ds.readable);
    return new Uint8Array(await resp.arrayBuffer());
  }
  return raw;
}

function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  className?: string,
  text?: string
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

export class EnhancedUI {
  private api: WasmBridge;
  private canvas: HTMLCanvasElement;
  private canvasFrame: HTMLDivElement;
  private overlayCanvas: HTMLCanvasElement;
  private overlay: PlayfieldOverlay;

  private enhanced = true;
  private gridMode: "off" | "8" | "16" = "off";
  private showTrails = true;
  private showZones = false;
  private colorblind = false;
  private dockOpen = true;
  private sfxVol = 10;
  private musicVol = 10;
  private soundEnabled = true;

  private zoom = 1.0;
  private panX = 0;
  private panY = 0;
  private isPanning = false;
  private panStartX = 0;
  private panStartY = 0;
  private panOriginX = 0;
  private panOriginY = 0;

  private lastState: UiState | null = null;
  private prevDragKind = "none";
  private lastBinKey = "";
  private lastWorkshopKey = "";
  private lastGoalKey = "";
  private lastPuzzleSeen = -1;
  private draftTimer: number | null = null;
  private draftPromptPuzzle: number | null = null;
  private toastTimer: number | null = null;
  private rafId = 0;
  private lastOverlayFetch = 0;
  private cachedOverlay: OverlayData | null = null;

  // Hover tooltip state (only displayed while holding Shift)
  private shiftHeld = false;
  private activeHover: { partType: number; locked: boolean; key: string } | null = null;
  private renderedTooltipKey = "";
  private mouseClientX = 0;
  private mouseClientY = 0;

  // Dragging from HTML bin or Workshop catalog
  private htmlDrag: { kind: "bin" | "workshop"; value: number; partType: number; live: boolean } | null = null;

  // Touch gesture state
  private activeTouchId: number | null = null;
  private pinchStartDist = 0;
  private pinchStartZoom = 1;

  // Workshop catalog filters
  private wsSearch = "";
  private wsCategory: PartCategory = "All";

  // Puzzle browser modal state
  private browserOpen = false;
  private browserFilter: "all" | "unsolved" | "solved" | "draft" = "all";
  private browserSearch = "";
  private browserTier: number | "all" = "all";

  // Replay drawer state
  private replayOpen = false;
  private audioOpen = false;

  // DOM refs
  private btnModeClassic!: HTMLButtonElement;
  private btnModeEnhanced!: HTMLButtonElement;
  private enhBar!: HTMLElement;
  private goalTitle!: HTMLElement;
  private goalDesc!: HTMLElement;
  private goalBadges!: HTMLElement;
  private draftBanner!: HTMLElement;
  private dock!: HTMLElement;
  private dockTitle!: HTMLElement;
  private dockBody!: HTMLElement;
  private floatingBar!: HTMLElement;
  private floatingPartId = -1;
  private tooltipCard!: HTMLElement;
  private toastEl!: HTMLElement;
  private statusChip!: HTMLElement;
  private btnGoStop!: HTMLButtonElement;
  private btnPause!: HTMLButtonElement;
  private btnUndo!: HTMLButtonElement;
  private btnRedo!: HTMLButtonElement;
  private btnTrails!: HTMLButtonElement;
  private btnZones!: HTMLButtonElement;
  private btnGrid!: HTMLButtonElement;
  private btnCb!: HTMLButtonElement;
  private btnHints!: HTMLButtonElement;
  private btnBg!: HTMLButtonElement;
  private speedSelect!: HTMLSelectElement;
  private zoomLabel!: HTMLElement;
  private audioPopover!: HTMLElement;
  private browserModal!: HTMLElement;
  private replayDrawer!: HTMLElement;
  private btnDockToggle!: HTMLButtonElement;
  private btnReplayToggle!: HTMLButtonElement;
  private btnAudioToggle!: HTMLButtonElement;
  private btnRecToggle!: HTMLButtonElement;
  private dragGhost!: HTMLElement;
  private hasCdAudio = true;

  constructor(
    api: WasmBridge,
    canvas: HTMLCanvasElement,
    canvasFrame: HTMLDivElement,
    overlayCanvas: HTMLCanvasElement,
    sourceInfo?: { hasCdAudio: boolean; label: string }
  ) {
    this.api = api;
    this.canvas = canvas;
    this.canvasFrame = canvasFrame;
    this.overlayCanvas = overlayCanvas;
    this.overlay = new PlayfieldOverlay(overlayCanvas);
    this.hasCdAudio = sourceInfo?.hasCdAudio ?? true;

    // Load persisted preferences.
    const savedMode = localStorage.getItem(MODE_KEY);
    this.enhanced = savedMode !== "classic";
    const savedGrid = localStorage.getItem(GRID_KEY);
    if (savedGrid === "8" || savedGrid === "16" || savedGrid === "off") this.gridMode = savedGrid;
    this.showTrails = localStorage.getItem(TRAILS_KEY) !== "0";
    this.showZones = localStorage.getItem(ZONES_KEY) === "1";
    this.colorblind = localStorage.getItem(CB_KEY) === "1";
    const sv = Number(localStorage.getItem(SFX_VOL_KEY));
    if (!Number.isNaN(sv) && localStorage.getItem(SFX_VOL_KEY) !== null) this.sfxVol = Math.max(0, Math.min(15, sv));
    const mv = Number(localStorage.getItem(MUSIC_VOL_KEY));
    if (!Number.isNaN(mv) && localStorage.getItem(MUSIC_VOL_KEY) !== null) this.musicVol = Math.max(0, Math.min(15, mv));

    this.bindDom();
    this.refreshCatalog();
    this.applyMode(this.enhanced, false);
    this.api.set_sfx_volume(this.sfxVol);
    this.api.set_music_volume(this.musicVol);

    // Hook auto-save draft dirty notification from WASM.
    (window as any).__tim2OnEditorDirty = () => {
      this.scheduleDraftSave();
    };

    this.attachEvents();
    if (window.location.hash.startsWith("#share=")) {
      void this.tryLoadShareHash();
    } else {
      this.tryLoadLevelParam();
    }
    this.loop(performance.now());
  }

  public refreshCatalog(): void {
    clearIconCache();
    setLocalizedCatalog(this.api.get_part_catalog_json());
    this.lastBinKey = "";
    this.lastWorkshopKey = "";
  }

  public isEnhanced(): boolean {
    return this.enhanced;
  }

  public onResize(): void {
    this.overlay.resize();
  }

  public handlePuzzlesButton(): void {
    if (this.enhanced) {
      this.openPuzzleBrowser();
    } else {
      this.api.trigger_action("picker");
      this.canvas.focus();
    }
  }

  public setSoundEnabledFromOutside(en: boolean): void {
    this.soundEnabled = en;
  }

  private bindDom(): void {
    this.btnModeClassic = document.getElementById("mode-classic") as HTMLButtonElement;
    this.btnModeEnhanced = document.getElementById("mode-enhanced") as HTMLButtonElement;
    this.enhBar = document.getElementById("enh-playbar") as HTMLElement;
    this.goalTitle = document.getElementById("enh-goal-title") as HTMLElement;
    this.goalDesc = document.getElementById("enh-goal-desc") as HTMLElement;
    this.goalBadges = document.getElementById("enh-goal-badges") as HTMLElement;
    this.draftBanner = document.getElementById("enh-draft-banner") as HTMLElement;
    this.dock = document.getElementById("enh-dock") as HTMLElement;
    this.dockTitle = document.getElementById("enh-dock-title") as HTMLElement;
    this.dockBody = document.getElementById("enh-dock-body") as HTMLElement;
    this.floatingBar = document.getElementById("enh-floating-toolbar") as HTMLElement;
    this.tooltipCard = document.getElementById("enh-part-tooltip") as HTMLElement;
    this.toastEl = document.getElementById("enh-toast") as HTMLElement;
    this.statusChip = document.getElementById("enh-status-chip") as HTMLElement;
    this.btnGoStop = document.getElementById("enh-btn-run") as HTMLButtonElement;
    this.btnPause = document.getElementById("enh-btn-pause") as HTMLButtonElement;
    this.btnUndo = document.getElementById("enh-btn-undo") as HTMLButtonElement;
    this.btnRedo = document.getElementById("enh-btn-redo") as HTMLButtonElement;
    this.btnTrails = document.getElementById("enh-btn-trails") as HTMLButtonElement;
    this.btnZones = document.getElementById("enh-btn-zones") as HTMLButtonElement;
    this.btnGrid = document.getElementById("enh-btn-grid") as HTMLButtonElement;
    this.btnCb = document.getElementById("enh-btn-cb") as HTMLButtonElement;
    this.btnHints = document.getElementById("enh-btn-hints") as HTMLButtonElement;
    this.btnBg = document.getElementById("enh-btn-bg") as HTMLButtonElement;
    this.speedSelect = document.getElementById("enh-speed") as HTMLSelectElement;
    this.zoomLabel = document.getElementById("enh-zoom-label") as HTMLElement;
    this.audioPopover = document.getElementById("enh-audio-popover") as HTMLElement;
    this.browserModal = document.getElementById("enh-puzzle-browser") as HTMLElement;
    this.replayDrawer = document.getElementById("enh-replay-drawer") as HTMLElement;
    this.btnDockToggle = document.getElementById("enh-btn-dock") as HTMLButtonElement;
    this.btnReplayToggle = document.getElementById("enh-btn-replay") as HTMLButtonElement;
    this.btnAudioToggle = document.getElementById("enh-btn-audio-pop") as HTMLButtonElement;
    this.btnRecToggle = document.getElementById("enh-rec-toggle") as HTMLButtonElement;
    this.dragGhost = document.getElementById("enh-drag-ghost") as HTMLElement;

    this.buildAudioPopover();
    this.buildReplayDrawer();
    this.updateToggleButtons();
  }

  private applyMode(enhanced: boolean, persist = true): void {
    this.enhanced = enhanced;
    if (persist) localStorage.setItem(MODE_KEY, enhanced ? "enhanced" : "classic");
    document.body.classList.toggle("mode-enhanced", enhanced);
    document.body.classList.toggle("mode-classic", !enhanced);
    this.btnModeClassic.classList.toggle("active", !enhanced);
    this.btnModeEnhanced.classList.toggle("active", enhanced);
    this.api.set_enhanced_mode(enhanced);
    if (!enhanced) {
      this.resetZoom();
      this.closeAllModals();
      this.overlay.clear();
      this.floatingBar.classList.add("hidden");
      this.tooltipCard.classList.add("hidden");
      this.draftBanner.classList.add("hidden");
    } else {
      this.lastBinKey = "";
      this.lastWorkshopKey = "";
    }
    this.canvas.focus();
  }

  private updateToggleButtons(): void {
    this.btnTrails.classList.toggle("active", this.showTrails);
    this.btnZones.classList.toggle("active", this.showZones);
    this.btnCb.classList.toggle("active", this.colorblind);
    this.btnGrid.classList.toggle("active", this.gridMode !== "off");
    this.btnGrid.textContent = this.gridMode === "off" ? "Grid" : `Grid ${this.gridMode}`;
    this.zoomLabel.textContent = `${Math.round(this.zoom * 100)}%`;
  }

  private setZoom(next: number): void {
    this.zoom = Math.max(0.75, Math.min(3.0, Math.round(next * 100) / 100));
    if (this.zoom <= 1.0) {
      this.panX = 0;
      this.panY = 0;
    }
    this.api.set_view_transform(this.zoom, this.panX, this.panY);
    this.updateToggleButtons();
  }

  private resetZoom(): void {
    this.zoom = 1.0;
    this.panX = 0;
    this.panY = 0;
    this.api.set_view_transform(1.0, 0, 0);
    this.updateToggleButtons();
  }

  private showToast(msg: string, durationMs = 2600): void {
    this.toastEl.textContent = msg;
    this.toastEl.classList.remove("hidden");
    if (this.toastTimer !== null) window.clearTimeout(this.toastTimer);
    this.toastTimer = window.setTimeout(() => {
      this.toastEl.classList.add("hidden");
    }, durationMs);
  }

  private closeAllModals(): void {
    this.browserOpen = false;
    this.replayOpen = false;
    this.audioOpen = false;
    this.browserModal.classList.add("hidden");
    this.replayDrawer.classList.add("hidden");
    this.audioPopover.classList.add("hidden");
    this.api.set_input_blocked(false);
  }

  private syncInputBlocked(): void {
    this.api.set_input_blocked(this.browserOpen || this.replayOpen);
  }

  private attachEvents(): void {
    this.btnModeClassic.addEventListener("click", () => this.applyMode(false));
    this.btnModeEnhanced.addEventListener("click", () => this.applyMode(true));

    this.btnGoStop.addEventListener("click", () => {
      this.api.trigger_action("run");
      this.canvas.focus();
    });
    this.btnPause.addEventListener("click", () => {
      if (!this.lastState) return;
      this.api.set_paused(!this.lastState.paused);
      this.canvas.focus();
    });
    document.getElementById("enh-btn-step")?.addEventListener("click", () => {
      this.api.step_once();
      this.canvas.focus();
    });
    this.speedSelect.addEventListener("change", () => {
      const spd = Number(this.speedSelect.value) || 1;
      this.api.set_sim_speed(spd);
      this.canvas.focus();
    });
    this.btnUndo.addEventListener("click", () => {
      if (this.api.undo()) this.showToast("Undid last change", 1200);
      this.canvas.focus();
    });
    this.btnRedo.addEventListener("click", () => {
      if (this.api.redo()) this.showToast("Redid change", 1200);
      this.canvas.focus();
    });
    document.getElementById("enh-btn-reset")?.addEventListener("click", () => {
      this.api.reset_puzzle();
      if (this.lastState && !this.lastState.workshop_mode) {
        localStorage.removeItem(DRAFT_PREFIX + this.lastState.current_puzzle);
        this.draftBanner.classList.add("hidden");
      }
      this.showToast("Puzzle reset");
      this.canvas.focus();
    });
    document.getElementById("enh-btn-prev")?.addEventListener("click", () => {
      if (!this.lastState) return;
      const idx = Math.max(0, this.lastState.current_puzzle - 1);
      this.api.load_puzzle(idx, true);
      this.canvas.focus();
    });
    document.getElementById("enh-btn-next")?.addEventListener("click", () => {
      if (!this.lastState) return;
      const idx = Math.min(this.lastState.total_puzzles - 1, this.lastState.current_puzzle + 1);
      this.api.load_puzzle(idx, true);
      this.canvas.focus();
    });

    this.btnTrails.addEventListener("click", () => {
      this.showTrails = !this.showTrails;
      localStorage.setItem(TRAILS_KEY, this.showTrails ? "1" : "0");
      this.updateToggleButtons();
      this.canvas.focus();
    });
    this.btnZones.addEventListener("click", () => {
      this.showZones = !this.showZones;
      localStorage.setItem(ZONES_KEY, this.showZones ? "1" : "0");
      this.updateToggleButtons();
      this.canvas.focus();
    });
    this.btnGrid.addEventListener("click", () => {
      this.gridMode = this.gridMode === "off" ? "8" : this.gridMode === "8" ? "16" : "off";
      localStorage.setItem(GRID_KEY, this.gridMode);
      this.updateToggleButtons();
      this.canvas.focus();
    });
    this.btnCb.addEventListener("click", () => {
      this.colorblind = !this.colorblind;
      localStorage.setItem(CB_KEY, this.colorblind ? "1" : "0");
      this.updateToggleButtons();
      this.canvas.focus();
    });
    this.btnHints.addEventListener("click", () => {
      this.api.toggle_hints();
      this.canvas.focus();
    });
    this.btnBg.addEventListener("click", () => {
      if (!this.lastState) return;
      const next = !this.lastState.show_background;
      this.api.toggle_background();
      this.showToast(next ? "Scenery shown" : "Scenery hidden", 1400);
      this.canvas.focus();
    });

    document.getElementById("enh-zoom-out")?.addEventListener("click", () => this.setZoom(this.zoom - 0.25));
    document.getElementById("enh-zoom-in")?.addEventListener("click", () => this.setZoom(this.zoom + 0.25));
    this.zoomLabel.addEventListener("click", () => this.resetZoom());

    this.btnDockToggle.addEventListener("click", () => {
      this.dockOpen = !this.dockOpen;
      this.dock.classList.toggle("collapsed", !this.dockOpen);
      this.btnDockToggle.classList.toggle("active", this.dockOpen);
      this.overlay.resize();
    });

    this.btnAudioToggle.addEventListener("click", (e) => {
      e.stopPropagation();
      this.audioOpen = !this.audioOpen;
      this.audioPopover.classList.toggle("hidden", !this.audioOpen);
    });
    document.addEventListener("click", (e) => {
      if (this.audioOpen && !this.audioPopover.contains(e.target as Node) && e.target !== this.btnAudioToggle) {
        this.audioOpen = false;
        this.audioPopover.classList.add("hidden");
      }
    });

    this.btnReplayToggle.addEventListener("click", () => {
      this.replayOpen = !this.replayOpen;
      if (this.replayOpen) {
        this.browserOpen = false;
        this.browserModal.classList.add("hidden");
      }
      this.replayDrawer.classList.toggle("hidden", !this.replayOpen);
      this.syncInputBlocked();
    });

    // Global keyboard helpers for Enhanced UI.
    window.addEventListener("keydown", (e) => {
      if (e.key === "Shift") {
        this.shiftHeld = true;
        this.syncTooltip();
      }
      const target = e.target as HTMLElement | null;
      const inInput = target && (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.tagName === "SELECT");
      if (e.key === "Escape") {
        if (this.browserOpen || this.replayOpen || this.audioOpen) {
          this.closeAllModals();
          this.canvas.focus();
          return;
        }
        if (this.htmlDrag) {
          if (this.htmlDrag.live) this.api.abort_live_drag();
          this.cancelHtmlDrag();
          return;
        }
      }
      if (!inInput && this.enhanced && e.key === "/" && this.lastState?.workshop_mode) {
        const search = document.getElementById("ws-search-input") as HTMLInputElement | null;
        if (search) {
          e.preventDefault();
          if (!this.dockOpen) {
            this.dockOpen = true;
            this.dock.classList.remove("collapsed");
          }
          search.focus();
          search.select();
        }
      }
    });
    window.addEventListener("keyup", (e) => {
      if (e.key === "Shift") {
        this.shiftHeld = false;
        this.syncTooltip();
      }
    });
    window.addEventListener("blur", () => {
      this.shiftHeld = false;
      this.syncTooltip();
    });

    // Draft banner actions.
    document.getElementById("enh-draft-restore")?.addEventListener("click", () => {
      if (this.draftPromptPuzzle === null) return;
      const b64 = localStorage.getItem(DRAFT_PREFIX + this.draftPromptPuzzle);
      if (b64) {
        try {
          this.api.import_draft(this.draftPromptPuzzle, base64ToBytes(b64));
          this.showToast("Draft restored!");
        } catch (err) {
          this.showToast(`Draft restore failed: ${err}`);
        }
      }
      this.draftPromptPuzzle = null;
      this.draftBanner.classList.add("hidden");
      this.canvas.focus();
    });
    document.getElementById("enh-draft-discard")?.addEventListener("click", () => {
      if (this.draftPromptPuzzle !== null) {
        localStorage.removeItem(DRAFT_PREFIX + this.draftPromptPuzzle);
      }
      this.draftPromptPuzzle = null;
      this.draftBanner.classList.add("hidden");
      this.canvas.focus();
    });

    // Track mouse for Shift-gated hover tooltip & live full-size HTML drag-and-drop.
    window.addEventListener("pointermove", (e) => {
      this.mouseClientX = e.clientX;
      this.mouseClientY = e.clientY;
      if (this.shiftHeld !== e.shiftKey) {
        this.shiftHeld = e.shiftKey;
        this.syncTooltip();
      }
      if (this.htmlDrag) {
        const rect = this.canvas.getBoundingClientRect();
        const overCanvas =
          e.clientX >= rect.left &&
          e.clientX <= rect.right &&
          e.clientY >= rect.top &&
          e.clientY <= rect.bottom;
        if (overCanvas && this.lastState && !this.lastState.running) {
          const tf = computeTransform(
            rect.width,
            rect.height,
            this.lastState.fb_width,
            this.lastState.fb_height,
            this.zoom,
            this.panX,
            this.panY,
            this.lastState.origin_x,
            this.lastState.origin_y
          );
          const [wx, wy] = screenToWorld(tf, e.clientX - rect.left, e.clientY - rect.top);
          const [lx, ly] = this.clientToLogical(e.clientX, e.clientY);
          if (!this.htmlDrag.live) {
            const started =
              this.htmlDrag.kind === "bin"
                ? this.api.begin_live_bin_drag(this.htmlDrag.value, Math.round(wx), Math.round(wy))
                : this.api.begin_live_workshop_drag(this.htmlDrag.value, Math.round(wx), Math.round(wy));
            if (started) {
              this.htmlDrag.live = true;
              this.dragGhost.classList.add("hidden");
              this.syncTooltip();
            } else {
              // Belt/rope connector mode took over immediately.
              this.cancelHtmlDrag();
              this.showToast("Click first anchor part to connect (Esc to cancel)", 2200);
              this.canvas.focus();
            }
          } else {
            this.dragGhost.classList.add("hidden");
            this.api.pointer_move(lx, ly);
          }
        } else {
          this.dragGhost.style.left = `${e.clientX}px`;
          this.dragGhost.style.top = `${e.clientY}px`;
          if (this.htmlDrag.live) {
            this.dragGhost.innerHTML = `<span class="cancel-drag-pill">Release to cancel</span>`;
            this.dragGhost.classList.remove("hidden");
          }
        }
      }
      if (this.isPanning) {
        const dx = e.clientX - this.panStartX;
        const dy = e.clientY - this.panStartY;
        const rect = this.canvasFrame.getBoundingClientRect();
        const fbW = this.lastState?.fb_width || 640;
        const fbH = this.lastState?.fb_height || 400;
        const tf = computeTransform(rect.width, rect.height, fbW, fbH, this.zoom, 0, 0);
        this.panX = Math.max(-320, Math.min(320, this.panOriginX - dx / tf.scale));
        this.panY = Math.max(-240, Math.min(240, this.panOriginY - dy / tf.scale));
        this.api.set_view_transform(this.zoom, this.panX, this.panY);
      }
    });

    window.addEventListener("pointerup", (e) => {
      if (this.isPanning) {
        this.isPanning = false;
        this.canvasFrame.classList.remove("panning");
      }
      if (this.htmlDrag) {
        const rect = this.canvas.getBoundingClientRect();
        const overCanvas =
          e.clientX >= rect.left &&
          e.clientX <= rect.right &&
          e.clientY >= rect.top &&
          e.clientY <= rect.bottom;
        const drag = this.htmlDrag;
        this.cancelHtmlDrag();
        if (drag.live) {
          if (overCanvas) {
            const [lx, ly] = this.clientToLogical(e.clientX, e.clientY);
            this.api.pointer_up(lx, ly);
            if (drag.kind === "bin") this.scheduleDraftSave();
            this.canvas.focus();
          } else {
            this.api.abort_live_drag();
          }
        } else if (overCanvas && this.lastState && !this.lastState.running) {
          const tf = computeTransform(
            rect.width,
            rect.height,
            this.lastState.fb_width,
            this.lastState.fb_height,
            this.zoom,
            this.panX,
            this.panY,
            this.lastState.origin_x,
            this.lastState.origin_y
          );
          const [wx, wy] = screenToWorld(tf, e.clientX - rect.left, e.clientY - rect.top);
          if (drag.kind === "bin") {
            const placed = this.api.place_from_bin_at(drag.value, Math.round(wx), Math.round(wy));
            if (placed) this.scheduleDraftSave();
          } else {
            this.api.place_workshop_part_at(drag.value, Math.round(wx), Math.round(wy));
          }
          this.canvas.focus();
        }
      }
    });

    // Zoom with Ctrl/Cmd + wheel; pan with Alt+drag or middle mouse.
    this.canvasFrame.addEventListener(
      "wheel",
      (e) => {
        if (!this.enhanced || this.lastState?.mode !== "Playfield") return;
        if (e.ctrlKey || e.metaKey) {
          e.preventDefault();
          this.setZoom(this.zoom + (e.deltaY < 0 ? 0.15 : -0.15));
        }
      },
      { passive: false }
    );
    this.canvasFrame.addEventListener("pointerdown", (e) => {
      if (!this.enhanced || this.lastState?.mode !== "Playfield") return;
      if (e.button === 1 || (e.button === 0 && e.altKey)) {
        e.preventDefault();
        this.isPanning = true;
        this.panStartX = e.clientX;
        this.panStartY = e.clientY;
        this.panOriginX = this.panX;
        this.panOriginY = this.panY;
        this.canvasFrame.classList.add("panning");
      }
    });

    // Touch / tablet support with single-finger drag offset and pinch-to-zoom.
    this.canvas.addEventListener(
      "touchstart",
      (e) => {
        if (!this.enhanced) return;
        if (e.touches.length === 2) {
          e.preventDefault();
          this.activeTouchId = null;
          this.pinchStartDist = Math.hypot(
            e.touches[0].clientX - e.touches[1].clientX,
            e.touches[0].clientY - e.touches[1].clientY
          );
          this.pinchStartZoom = this.zoom;
          return;
        }
        if (e.touches.length === 1) {
          e.preventDefault();
          const t = e.touches[0];
          this.activeTouchId = t.identifier;
          const [lx, ly] = this.clientToLogical(t.clientX, t.clientY - 18);
          this.api.pointer_move(lx, ly);
          this.api.pointer_down(lx, ly, false);
        }
      },
      { passive: false }
    );
    this.canvas.addEventListener(
      "touchmove",
      (e) => {
        if (!this.enhanced) return;
        if (e.touches.length === 2 && this.pinchStartDist > 0) {
          e.preventDefault();
          const dist = Math.hypot(
            e.touches[0].clientX - e.touches[1].clientX,
            e.touches[0].clientY - e.touches[1].clientY
          );
          this.setZoom(this.pinchStartZoom * (dist / this.pinchStartDist));
          return;
        }
        if (this.activeTouchId !== null) {
          for (let i = 0; i < e.touches.length; i++) {
            const t = e.touches[i];
            if (t.identifier === this.activeTouchId) {
              e.preventDefault();
              const [lx, ly] = this.clientToLogical(t.clientX, t.clientY - 18);
              this.api.pointer_move(lx, ly);
              break;
            }
          }
        }
      },
      { passive: false }
    );
    const endTouch = (e: TouchEvent) => {
      if (this.activeTouchId === null) return;
      for (let i = 0; i < e.changedTouches.length; i++) {
        const t = e.changedTouches[i];
        if (t.identifier === this.activeTouchId) {
          const [lx, ly] = this.clientToLogical(t.clientX, t.clientY - 18);
          this.api.pointer_up(lx, ly);
          this.activeTouchId = null;
          break;
        }
      }
      if (e.touches.length < 2) this.pinchStartDist = 0;
    };
    this.canvas.addEventListener("touchend", endTouch);
    this.canvas.addEventListener("touchcancel", endTouch);

    // Resize observer for crisp HiDPI overlay.
    window.addEventListener("resize", () => this.overlay.resize());

    // Close modal when clicking backdrop.
    this.browserModal.addEventListener("click", (e) => {
      if (e.target === this.browserModal) this.closeAllModals();
    });
    this.replayDrawer.addEventListener("click", (e) => {
      if (e.target === this.replayDrawer) this.closeAllModals();
    });
  }

  private clientToLogical(clientX: number, clientY: number): [number, number] {
    const rect = this.canvas.getBoundingClientRect();
    const fbW = this.lastState?.fb_width || 640;
    const fbH = this.lastState?.fb_height || 400;
    const tf = computeTransform(rect.width, rect.height, fbW, fbH, this.zoom, this.panX, this.panY);
    const [lx, ly] = screenToWorld(tf, clientX - rect.left, clientY - rect.top);
    return [
      Math.max(0, Math.min(fbW - 1, Math.round(lx))),
      Math.max(0, Math.min(fbH - 1, Math.round(ly))),
    ];
  }

  private beginHtmlDrag(kind: "bin" | "workshop", value: number, partType: number, e: PointerEvent): void {
    if (this.lastState?.running) return;
    this.htmlDrag = { kind, value, partType, live: false };
    this.syncTooltip();
    const iconUrl = getPartIconDataUrl(partType, 48, (pt, sz) => this.api.render_part_icon_rgba(pt, sz));
    this.dragGhost.innerHTML = iconUrl
      ? `<img src="${iconUrl}" alt="" />`
      : `<span>${getPartEntry(partType).name}</span>`;
    this.dragGhost.style.left = `${e.clientX}px`;
    this.dragGhost.style.top = `${e.clientY}px`;
    this.dragGhost.classList.remove("hidden");
  }

  private cancelHtmlDrag(): void {
    this.htmlDrag = null;
    this.dragGhost.classList.add("hidden");
    this.syncTooltip();
  }

  private scheduleDraftSave(): void {
    if (!this.lastState || this.lastState.workshop_mode || this.lastState.running) return;
    const puzzleIdx = this.lastState.current_puzzle;
    if (this.draftTimer !== null) window.clearTimeout(this.draftTimer);
    this.draftTimer = window.setTimeout(() => {
      try {
        const bytes = this.api.export_draft();
        if (bytes.length > 8) {
          localStorage.setItem(DRAFT_PREFIX + puzzleIdx, bytesToBase64(bytes));
        }
      } catch {
        // ignore quota errors
      }
    }, 600);
  }

  private tryLoadLevelParam(): boolean {
    const params = new URLSearchParams(window.location.search);
    const raw = (params.get("level") ?? params.get("puzzle") ?? "").trim();
    if (!raw) return false;
    if (/^\d+$/.test(raw)) {
      const idx = Math.max(0, Math.min(205, Number(raw) - 1));
      const ok = this.api.load_puzzle(idx, true);
      if (ok && !this.enhanced) this.applyMode(true);
      return ok;
    }
    const needle = raw.toUpperCase();
    const withExt = needle.endsWith(".LEV") ? needle : `${needle}.LEV`;
    try {
      const items = JSON.parse(this.api.get_puzzle_catalog_json() || "[]") as PuzzleCatalogItem[];
      const match = items.find((p) => {
        const fn = p.filename.toUpperCase();
        return fn === needle || fn === withExt;
      });
      if (match) {
        const ok = this.api.load_puzzle(match.index, true);
        if (ok && !this.enhanced) this.applyMode(true);
        return ok;
      }
    } catch {
      // ignore catalog parse errors
    }
    return false;
  }

  private async tryLoadShareHash(): Promise<void> {
    const hash = window.location.hash;
    if (!hash.startsWith("#share=")) return;
    try {
      const payload = hash.slice(7);
      const [meta, alg, data] = payload.split(".");
      const puzzleIdx = Math.max(0, Number(meta) || 0);
      if (!alg || !data) return;
      const bytes = await decompressFromShare(alg, data);
      this.api.import_draft(puzzleIdx, bytes);
      if (!this.enhanced) this.applyMode(true);
      this.showToast(`Loaded shared solution for Puzzle #${puzzleIdx + 1}!`, 3500);
      history.replaceState(null, "", window.location.pathname + window.location.search);
    } catch (err) {
      this.showToast(`Could not load share link: ${err}`, 3500);
    }
  }

  private buildAudioPopover(): void {
    this.audioPopover.innerHTML = "";
    const title = el("div", "pop-title", "Audio Mixer");
    const sfxRow = el("label", "slider-row");
    const sfxVal = el("span", "slider-val", String(this.sfxVol));
    const sfxInput = el("input") as HTMLInputElement;
    sfxInput.type = "range";
    sfxInput.min = "0";
    sfxInput.max = "15";
    sfxInput.value = String(this.sfxVol);
    sfxInput.addEventListener("input", () => {
      this.sfxVol = Number(sfxInput.value);
      sfxVal.textContent = String(this.sfxVol);
      localStorage.setItem(SFX_VOL_KEY, String(this.sfxVol));
      this.api.set_sfx_volume(this.sfxVol);
    });
    sfxRow.append(el("span", "", "SFX"), sfxInput, sfxVal);

    const musRow = el("label", "slider-row");
    const musVal = el("span", "slider-val", String(this.musicVol));
    const musInput = el("input") as HTMLInputElement;
    musInput.type = "range";
    musInput.min = "0";
    musInput.max = "15";
    musInput.value = String(this.musicVol);
    musInput.disabled = !this.hasCdAudio;
    musInput.addEventListener("input", () => {
      this.musicVol = Number(musInput.value);
      musVal.textContent = String(this.musicVol);
      localStorage.setItem(MUSIC_VOL_KEY, String(this.musicVol));
      this.api.set_music_volume(this.musicVol);
    });
    musRow.append(el("span", "", "Music"), musInput, musVal);

    const btnRow = el("div", "pop-btn-row");
    const muteBtn = el("button", "", this.soundEnabled ? "Mute All" : "Unmute");
    muteBtn.addEventListener("click", () => {
      this.soundEnabled = !this.soundEnabled;
      this.api.set_sound_enabled(this.soundEnabled);
      muteBtn.textContent = this.soundEnabled ? "Mute All" : "Unmute";
    });
    const jukeBtn = el("button", "", "Music Box");
    jukeBtn.disabled = !this.hasCdAudio;
    jukeBtn.addEventListener("click", () => {
      this.api.open_music_box();
      this.audioOpen = false;
      this.audioPopover.classList.add("hidden");
    });
    btnRow.append(muteBtn, jukeBtn);
    if (!this.hasCdAudio) {
      this.audioPopover.append(
        title,
        sfxRow,
        musRow,
        el("div", "audio-note", "CD audio music unavailable in Folder mode (load a CD image for music)."),
        btnRow
      );
    } else {
      this.audioPopover.append(title, sfxRow, musRow, btnRow);
    }
  }

  private buildReplayDrawer(): void {
    this.replayDrawer.innerHTML = "";
    const panel = el("div", "drawer-card");
    const hdr = el("div", "modal-hdr");
    hdr.append(el("h2", "", "Replays & Solution Sharing"));
    const closeBtn = el("button", "icon-btn", "✕");
    closeBtn.addEventListener("click", () => this.closeAllModals());
    hdr.append(closeBtn);

    const sec1 = el("div", "drawer-section");
    sec1.append(el("h3", "", "Original Built-in Replays (.REC)"));
    const tourGrid = el("div", "tour-grid");
    for (const t of TOUR_RECS) {
      const b = el("button", "", t.label);
      b.addEventListener("click", () => {
        const ok = this.api.rec_play_resource(t.file);
        this.showToast(ok ? `Playing ${t.file}` : `Failed to load ${t.file}`);
        if (ok) this.closeAllModals();
      });
      tourGrid.append(b);
    }
    const stopRecBtn = el("button", "danger-btn", "Stop Replay Playback");
    stopRecBtn.addEventListener("click", () => {
      this.api.rec_stop_playback();
      this.showToast("Replay playback stopped");
    });
    sec1.append(tourGrid, stopRecBtn);

    const sec2 = el("div", "drawer-section");
    sec2.append(el("h3", "", "Record & Import .REC"));
    const row2 = el("div", "btn-row");
    this.btnRecToggle = el("button", "accent", "● Start Recording");
    this.btnRecToggle.addEventListener("click", () => {
      if (this.lastState?.rec_recording) {
        const bytes = this.api.rec_stop_export();
        if (bytes.length > 0) {
          (window as any).__tim2DownloadFile?.(`puzzle_${(this.lastState.current_puzzle || 0) + 1}.REC`, bytes);
          this.showToast(`Downloaded .REC (${bytes.length} bytes)`);
        }
      } else {
        this.api.rec_start();
        this.showToast("Recording inputs (.REC)…");
      }
    });
    const impRecBtn = el("button", "", "Load .REC File");
    impRecBtn.addEventListener("click", () => {
      const inp = document.createElement("input");
      inp.type = "file";
      inp.accept = ".rec,.REC";
      inp.onchange = async () => {
        const file = inp.files?.[0];
        if (!file) return;
        const buf = new Uint8Array(await file.arrayBuffer());
        const ok = this.api.rec_play_bytes(buf);
        this.showToast(ok ? `Playing ${file.name}` : "Invalid .REC file");
        if (ok) this.closeAllModals();
      };
      inp.click();
    });
    row2.append(this.btnRecToggle, impRecBtn);
    sec2.append(row2);

    const sec3 = el("div", "drawer-section");
    sec3.append(el("h3", "", "Share Contraption / Export .LEV"));
    const row3 = el("div", "btn-row");
    const shareBtn = el("button", "accent", "Copy Share Link");
    shareBtn.addEventListener("click", async () => {
      try {
        const idx = this.lastState?.current_puzzle ?? 0;
        const bytes = this.api.export_draft();
        const { alg, data } = await compressForShare(bytes);
        const url = `${window.location.origin}${window.location.pathname}#share=${idx}.${alg}.${data}`;
        await navigator.clipboard.writeText(url);
        this.showToast("Share link copied to clipboard!");
      } catch (err) {
        this.showToast(`Share failed: ${err}`);
      }
    });
    const expLevBtn = el("button", "", "Download .LEV");
    expLevBtn.addEventListener("click", () => {
      const bytes = this.api.export_current_lev();
      const idx = (this.lastState?.current_puzzle ?? 0) + 1;
      (window as any).__tim2DownloadFile?.(`TIM2_P${idx}.LEV`, bytes);
      this.showToast("Exported .LEV file");
    });
    const impLevBtn = el("button", "", "Import .LEV");
    impLevBtn.addEventListener("click", () => {
      const inp = document.createElement("input");
      inp.type = "file";
      inp.accept = ".lev,.LEV";
      inp.onchange = async () => {
        const file = inp.files?.[0];
        if (!file) return;
        const buf = new Uint8Array(await file.arrayBuffer());
        this.api.import_level_file(file.name, buf);
        this.showToast(`Imported ${file.name}`);
        this.closeAllModals();
      };
      inp.click();
    });
    row3.append(shareBtn, expLevBtn, impLevBtn);
    sec3.append(row3);

    panel.append(hdr, sec1, sec2, sec3);
    this.replayDrawer.append(panel);
  }

  private openPuzzleBrowser(): void {
    this.browserOpen = true;
    this.replayOpen = false;
    this.replayDrawer.classList.add("hidden");
    this.browserModal.classList.remove("hidden");
    this.syncInputBlocked();
    this.renderPuzzleBrowser();
  }

  private renderPuzzleBrowser(): void {
    const items = JSON.parse(this.api.get_puzzle_catalog_json() || "[]") as PuzzleCatalogItem[];
    this.browserModal.innerHTML = "";
    const card = el("div", "modal-card");

    const hdr = el("div", "modal-hdr");
    const solvedTotal = items.filter((p) => p.solved).length;
    const titleWrap = el("div", "browser-title-wrap");
    titleWrap.append(
      el("h2", "", `Puzzle Browser (${solvedTotal} / ${items.length} Solved)`),
      el("span", "muted-sm", "Pick any puzzle across all 6 classic tiers")
    );
    const closeBtn = el("button", "icon-btn", "✕");
    closeBtn.addEventListener("click", () => this.closeAllModals());
    hdr.append(titleWrap, closeBtn);

    // Overall progress bar + tier filter tabs.
    const tierBar = el("div", "tier-bar");
    const makeTierBtn = (tier: number | "all", label: string, done: number, total: number) => {
      const b = el("button", `tier-pill${this.browserTier === tier ? " active" : ""}`);
      const pct = total > 0 ? Math.round((done / total) * 100) : 0;
      b.innerHTML = `<span>${label}</span><span class="tier-count">${done}/${total}</span><span class="tier-mini"><i style="width:${pct}%"></i></span>`;
      b.addEventListener("click", () => {
        this.browserTier = tier;
        this.renderPuzzleBrowser();
      });
      return b;
    };
    tierBar.append(makeTierBtn("all", "All", solvedTotal, items.length));
    for (let t = 0; t < TIER_NAMES.length; t++) {
      const sub = items.filter((p) => p.bin === t);
      const sd = sub.filter((p) => p.solved).length;
      tierBar.append(makeTierBtn(t, TIER_NAMES[t], sd, sub.length));
    }

    // Search + status filters.
    const filterRow = el("div", "filter-row");
    const search = el("input", "search-input") as HTMLInputElement;
    search.type = "search";
    search.placeholder = "Search puzzle title, goal, or #number…";
    search.value = this.browserSearch;
    const listWrap = el("div", "puzzle-grid");

    const populateList = () => {
      listWrap.innerHTML = "";
      const q = this.browserSearch.trim().toLowerCase();
      const filtered = items.filter((p) => {
        if (this.browserTier !== "all" && p.bin !== this.browserTier) return false;
        const hasDraft = localStorage.getItem(DRAFT_PREFIX + p.index) !== null;
        if (this.browserFilter === "solved" && !p.solved) return false;
        if (this.browserFilter === "unsolved" && p.solved) return false;
        if (this.browserFilter === "draft" && !hasDraft) return false;
        if (q) {
          const hay = `#${p.index + 1} ${p.title} ${p.goal} ${p.bin_name}`.toLowerCase();
          if (!hay.includes(q)) return false;
        }
        return true;
      });
      if (filtered.length === 0) {
        listWrap.append(el("div", "empty-msg", "No puzzles match your filter."));
        return;
      }
      for (const p of filtered) {
        const hasDraft = localStorage.getItem(DRAFT_PREFIX + p.index) !== null;
        const isCurrent = this.lastState?.current_puzzle === p.index;
        const tile = el("button", `puzzle-tile${p.solved ? " solved" : ""}${isCurrent ? " current" : ""}`);
        const top = el("div", "ptile-top");
        top.append(el("span", "ptile-num", `#${p.index + 1}`));
        const badges = el("span", "ptile-badges");
        if (hasDraft) badges.append(el("span", "badge-draft", "WIP"));
        if (p.solved) badges.append(el("span", "badge-ok", "✓"));
        badges.append(el("span", "badge-tier", TIER_NAMES[p.bin] ?? ""));
        top.append(badges);
        tile.append(
          top,
          el("div", "ptile-title", p.title),
          el("div", "ptile-goal", p.goal || p.filename)
        );
        tile.addEventListener("click", () => {
          this.api.load_puzzle(p.index, true);
          this.closeAllModals();
          this.canvas.focus();
        });
        listWrap.append(tile);
      }
    };

    search.addEventListener("input", () => {
      this.browserSearch = search.value;
      populateList();
    });
    const statusPills = el("div", "pill-group");
    for (const [k, label] of [
      ["all", "All"],
      ["unsolved", "Unsolved"],
      ["solved", "Solved"],
      ["draft", "Has Draft"],
    ] as const) {
      const b = el("button", `seg-btn${this.browserFilter === k ? " active" : ""}`, label);
      b.addEventListener("click", () => {
        this.browserFilter = k;
        statusPills.querySelectorAll("button").forEach((x) => x.classList.remove("active"));
        b.classList.add("active");
        populateList();
      });
      statusPills.append(b);
    }
    filterRow.append(search, statusPills);
    populateList();

    card.append(hdr, tierBar, filterRow, listWrap);
    this.browserModal.append(card);
    search.focus();
  }

  private renderBin(state: UiState): void {
    const key = state.bin_slots.map((s) => `${s.slot}:${s.part_type}:${s.count}`).join(",");
    if (key === this.lastBinKey) return;
    this.lastBinKey = key;
    this.dockTitle.textContent = `Parts Bin (${state.bin_slots.reduce((a, b) => a + b.count, 0)})`;
    this.dockBody.innerHTML = "";
    if (state.bin_slots.length === 0) {
      this.dockBody.append(el("div", "empty-msg", "All parts placed! Hit Go (Space) to test."));
      return;
    }
    const grid = el("div", "bin-list");
    for (const slot of state.bin_slots) {
      const entry = getPartEntry(slot.part_type);
      const card = el("button", "bin-item");
      card.type = "button";
      const iconUrl = getPartIconDataUrl(slot.part_type, 44, (pt, sz) =>
        this.api.render_part_icon_rgba(pt, sz)
      );
      if (iconUrl) {
        const img = el("img", "part-icon") as HTMLImageElement;
        img.src = iconUrl;
        img.alt = entry.name;
        img.draggable = false;
        card.append(img);
      }
      const meta = el("div", "bin-meta");
      meta.append(el("div", "bin-name", entry.name));
      meta.append(el("span", "bin-count", `×${slot.count}`));
      card.append(meta);

      card.addEventListener("pointerdown", (e) => {
        if (e.button !== 0 || state.running) return;
        const startX = e.clientX;
        const startY = e.clientY;
        const onMove = (me: PointerEvent) => {
          if (Math.hypot(me.clientX - startX, me.clientY - startY) > 6) {
            window.removeEventListener("pointermove", onMove);
            window.removeEventListener("pointerup", onUp);
            this.beginHtmlDrag("bin", slot.slot, slot.part_type, me);
          }
        };
        const onUp = () => {
          window.removeEventListener("pointermove", onMove);
          window.removeEventListener("pointerup", onUp);
          this.api.start_bin_drag(slot.slot);
          this.showToast(`Click on playfield to place ${entry.name} (Esc to cancel)`, 2000);
          this.canvas.focus();
        };
        window.addEventListener("pointermove", onMove);
        window.addEventListener("pointerup", onUp);
      });
      card.addEventListener("pointerenter", () => this.scheduleTooltip(slot.part_type, false, `bin:${slot.slot}`));
      card.addEventListener("pointerleave", () => this.clearTooltip(`bin:${slot.slot}`));
      grid.append(card);
    }
    this.dockBody.append(grid);
  }

  private renderWorkshopDock(state: UiState): void {
    const key = `${this.wsCategory}|${this.wsSearch}|${state.gravity}|${state.air_density}|${state.pick_background}`;
    if (key === this.lastWorkshopKey) return;
    this.lastWorkshopKey = key;
    this.dockTitle.textContent = "Workshop Catalog";
    this.dockBody.innerHTML = "";

    // Environment sliders + Save/Load/Test.
    const env = el("div", "ws-env");
    const gravLabel = el("span", "slider-val", String(state.gravity));
    const gravRow = el("label", "slider-row");
    const gravInput = el("input") as HTMLInputElement;
    gravInput.type = "range";
    gravInput.min = "0";
    gravInput.max = "512";
    gravInput.step = "8";
    gravInput.value = String(state.gravity);
    gravInput.addEventListener("input", () => {
      gravLabel.textContent = gravInput.value;
      this.api.set_env_param(Number(gravInput.value), this.lastState?.air_density ?? state.air_density);
    });
    gravRow.append(el("span", "", "Grav"), gravInput, gravLabel);

    const airLabel = el("span", "slider-val", String(state.air_density));
    const airRow = el("label", "slider-row");
    const airInput = el("input") as HTMLInputElement;
    airInput.type = "range";
    airInput.min = "0";
    airInput.max = "128";
    airInput.step = "4";
    airInput.value = String(state.air_density);
    airInput.addEventListener("input", () => {
      airLabel.textContent = airInput.value;
      this.api.set_env_param(this.lastState?.gravity ?? state.gravity, Number(airInput.value));
    });
    airRow.append(el("span", "", "Air"), airInput, airLabel);

    const wsBtns = el("div", "ws-btn-row");
    const bgLayerBtn = el("button", state.pick_background ? "active" : "", state.pick_background ? "Layer: BG" : "Layer: FG");
    bgLayerBtn.addEventListener("click", () => {
      this.api.toggle_pick_background();
      this.lastWorkshopKey = "";
    });
    const saveBtn = el("button", "", "Save");
    saveBtn.addEventListener("click", () => this.api.trigger_action("save_dialog"));
    const loadBtn = el("button", "", "Load");
    loadBtn.addEventListener("click", () => this.api.trigger_action("load_dialog"));
    const testBtn = el("button", "accent", "Test");
    testBtn.addEventListener("click", () => this.api.trigger_action("test_puzzle"));
    wsBtns.append(bgLayerBtn, saveBtn, loadBtn, testBtn);
    env.append(gravRow, airRow, wsBtns);

    // Search box.
    const search = el("input", "search-input ws-search") as HTMLInputElement;
    search.id = "ws-search-input";
    search.type = "search";
    search.placeholder = "Search parts… (press /)";
    search.value = this.wsSearch;

    // Category chips.
    const cats = el("div", "ws-cats");
    for (const c of PART_CATEGORIES) {
      const b = el("button", `cat-pill${this.wsCategory === c ? " active" : ""}`, c === "Fire, Air & Explosives" ? "Fire & Air" : c === "Balls & Movers" ? "Balls" : c === "Ramps & Walls" ? "Ramps" : c === "Ropes & Belts" ? "Ropes" : c === "Motors & Power" ? "Power" : c === "Lasers & Optics" ? "Lasers" : c === "Animals & People" ? "Creatures" : c === "Gadgets & Traps" ? "Gadgets" : c === "Pipes & Pinball" ? "Pipes" : c === "Scenery & Holiday" ? "Holiday" : "All");
      b.title = c;
      b.addEventListener("click", () => {
        this.wsCategory = c;
        this.renderWorkshopDock(this.lastState ?? state);
      });
      cats.append(b);
    }

    const grid = el("div", "ws-grid");
    const populate = () => {
      grid.innerHTML = "";
      const q = this.wsSearch.trim().toLowerCase();
      const entries = getWorkshopCatalogEntries().filter((e) => {
        if (this.wsCategory !== "All" && e.category !== this.wsCategory) return false;
        if (q) {
          const hay = `${e.name} ${e.category} ${e.summary} ${e.tags.join(" ")}`.toLowerCase();
          if (!hay.includes(q)) return false;
        }
        return true;
      });
      for (const entry of entries) {
        const btn = el("button", "ws-item");
        btn.type = "button";
        const iconUrl = getPartIconDataUrl(entry.type, 40, (pt, sz) =>
          this.api.render_part_icon_rgba(pt, sz)
        );
        if (iconUrl) {
          const img = el("img", "part-icon") as HTMLImageElement;
          img.src = iconUrl;
          img.alt = entry.name;
          img.draggable = false;
          btn.append(img);
        }
        btn.append(el("span", "ws-name", entry.name));
        btn.addEventListener("pointerdown", (e) => {
          if (e.button !== 0 || state.running) return;
          const startX = e.clientX;
          const startY = e.clientY;
          const onMove = (me: PointerEvent) => {
            if (Math.hypot(me.clientX - startX, me.clientY - startY) > 6) {
              window.removeEventListener("pointermove", onMove);
              window.removeEventListener("pointerup", onUp);
              this.beginHtmlDrag("workshop", entry.type, entry.type, me);
            }
          };
          const onUp = () => {
            window.removeEventListener("pointermove", onMove);
            window.removeEventListener("pointerup", onUp);
            this.api.place_workshop_part_at(entry.type, 320, 180);
            this.showToast(`Placed ${entry.name}`, 1200);
            this.canvas.focus();
          };
          window.addEventListener("pointermove", onMove);
          window.addEventListener("pointerup", onUp);
        });
        btn.addEventListener("pointerenter", () => this.scheduleTooltip(entry.type, false, `ws:${entry.type}`));
        btn.addEventListener("pointerleave", () => this.clearTooltip(`ws:${entry.type}`));
        grid.append(btn);
      }
      if (entries.length === 0) grid.append(el("div", "empty-msg", "No matching parts."));
    };

    search.addEventListener("input", () => {
      this.wsSearch = search.value;
      populate();
    });
    populate();
    this.dockBody.append(env, search, cats, grid);
  }

  private scheduleTooltip(partType: number, locked: boolean, key: string): void {
    if (
      this.activeHover &&
      this.activeHover.key === key &&
      this.activeHover.partType === partType &&
      this.activeHover.locked === locked
    ) {
      return;
    }
    this.activeHover = { partType, locked, key };
    this.syncTooltip();
  }

  private syncTooltip(): void {
    const hover = this.activeHover;
    const shouldShow =
      this.enhanced &&
      this.shiftHeld &&
      hover !== null &&
      !this.htmlDrag &&
      !this.lastState?.running;
    if (!shouldShow || !hover) {
      this.tooltipCard.classList.add("hidden");
      return;
    }
    const renderKey = `${hover.partType}:${hover.locked}`;
    if (this.renderedTooltipKey !== renderKey) {
      this.renderedTooltipKey = renderKey;
      const entry = getPartEntry(hover.partType);
      const iconUrl = getPartIconDataUrl(hover.partType, 40, (pt, sz) =>
        this.api.render_part_icon_rgba(pt, sz)
      );
      this.tooltipCard.innerHTML = "";
      const head = el("div", "tt-head");
      if (iconUrl) {
        const img = el("img", "tt-icon") as HTMLImageElement;
        img.src = iconUrl;
        img.alt = "";
        head.append(img);
      }
      const titleCol = el("div", "tt-title-col");
      titleCol.append(
        el("div", "tt-name", entry.name),
        el("div", "tt-sub", `${entry.category} · ${hover.locked ? "Locked" : "Movable"}`)
      );
      head.append(titleCol);
      this.tooltipCard.append(head, el("div", "tt-body", entry.summary));
      if (entry.tags.length > 0) {
        const tags = el("div", "tt-tags");
        for (const t of entry.tags.slice(0, 6)) tags.append(el("span", "tt-tag", t));
        this.tooltipCard.append(tags);
      }
    }
    this.positionTooltip();
    this.tooltipCard.classList.remove("hidden");
  }

  private positionTooltip(): void {
    const pad = 14;
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    let x = this.mouseClientX + 16;
    let y = this.mouseClientY + 16;
    if (x + 260 > vw - pad) x = this.mouseClientX - 270;
    if (y + 130 > vh - pad) y = this.mouseClientY - 130;
    this.tooltipCard.style.left = `${Math.max(pad, x)}px`;
    this.tooltipCard.style.top = `${Math.max(pad, y)}px`;
  }

  private clearTooltip(keyPrefix?: string): void {
    if (keyPrefix && this.activeHover?.key !== keyPrefix) return;
    this.activeHover = null;
    this.tooltipCard.classList.add("hidden");
  }

  private updateFloatingToolbar(state: UiState): void {
    const sel = state.selected;
    if (
      !this.enhanced ||
      state.mode !== "Playfield" ||
      state.running ||
      state.drag_kind === "place_paired" ||
      !sel ||
      sel.locked
    ) {
      this.floatingBar.classList.add("hidden");
      this.floatingPartId = -1;
      return;
    }
    if (this.floatingPartId !== sel.id) {
      this.floatingPartId = sel.id;
      this.floatingBar.innerHTML = "";
      const addBtn = (label: string, action: string, title: string, cls = "") => {
        const b = el("button", `ft-btn ${cls}`, label);
        b.type = "button";
        b.title = title;
        b.addEventListener("click", (e) => {
          e.stopPropagation();
          this.api.apply_selected_action(action);
          this.scheduleDraftSave();
          this.canvas.focus();
        });
        this.floatingBar.append(b);
      };
      if (sel.can_flip_h) addBtn("↔", "flip_h", "Flip Horizontal (F)");
      if (sel.can_flip_v) addBtn("↕", "flip_v", "Flip Vertical (Y)");
      if (sel.can_rotate) addBtn("↻", "rotate", "Rotate (Q/E)");
      if (sel.can_resize_h || sel.can_resize_v) {
        addBtn("−", "shrink", "Shrink (-)");
        addBtn("+", "grow", "Grow (+)");
      }
      if (sel.is_prog) addBtn("⚙", "configure", "Configure");
      addBtn("⧉", "duplicate", "Duplicate (D)");
      if (state.workshop_mode) addBtn("🔒", "lock", "Lock / Unlock");
      addBtn("🗑", "delete", "Remove (Del)", "danger");
    }

    const rect = this.canvasFrame.getBoundingClientRect();
    const tf = computeTransform(
      rect.width,
      rect.height,
      state.fb_width,
      state.fb_height,
      this.zoom,
      this.panX,
      this.panY,
      state.origin_x,
      state.origin_y
    );
    const [sx0, sy0] = worldToScreen(tf, sel.x, sel.y);
    const [sx1, sy1] = worldToScreen(tf, sel.x + sel.w, sel.y + sel.h);
    const centerX = (sx0 + sx1) * 0.5;
    let topY = sy0 - 40;
    if (topY < 8) topY = sy1 + 10;
    const clampedX = Math.max(110, Math.min(rect.width - 110, centerX));
    const clampedY = Math.max(8, Math.min(rect.height - 40, topY));
    this.floatingBar.style.left = `${clampedX}px`;
    this.floatingBar.style.top = `${clampedY}px`;
    this.floatingBar.classList.remove("hidden");
  }

  private loop = (nowMs: number): void => {
    this.rafId = requestAnimationFrame(this.loop);
    if (!this.enhanced) return;

    let state: UiState | null = null;
    try {
      state = JSON.parse(this.api.get_ui_state_json()) as UiState;
    } catch {
      return;
    }
    if (!state) return;
    this.lastState = state;

    const inPlay = state.mode === "Playfield";
    this.enhBar.classList.toggle("hidden", !inPlay);
    this.dock.classList.toggle("hidden", !inPlay);
    this.dock.classList.toggle("collapsed", !inPlay || !this.dockOpen);
    document.body.classList.toggle("enh-playfield", inPlay);
    document.body.classList.toggle("enh-menu", !inPlay);

    if (!inPlay) {
      this.overlay.clear();
      this.floatingBar.classList.add("hidden");
      this.draftBanner.classList.add("hidden");
      this.clearTooltip();
      return;
    }

    // Detect puzzle switch -> sync `?level=` query param & offer draft restore if a WIP draft exists.
    if (!state.workshop_mode && state.current_puzzle !== this.lastPuzzleSeen) {
      this.lastPuzzleSeen = state.current_puzzle;
      this.lastBinKey = "";
      const url = new URL(window.location.href);
      url.searchParams.set("level", String(state.current_puzzle + 1));
      if (url.href !== window.location.href) {
        history.replaceState(null, "", url.pathname + url.search + url.hash);
      }
      const hasDraft = localStorage.getItem(DRAFT_PREFIX + state.current_puzzle) !== null;
      if (hasDraft) {
        this.draftPromptPuzzle = state.current_puzzle;
        this.draftBanner.classList.remove("hidden");
      } else {
        this.draftPromptPuzzle = null;
        this.draftBanner.classList.add("hidden");
      }
    }

    // Header text & live goal checklist.
    this.goalTitle.textContent = state.workshop_mode
      ? `Workshop: ${state.puzzle_title}`
      : `#${state.current_puzzle + 1}: ${state.puzzle_title}${state.current_solved ? " ✓" : ""}`;
    this.goalDesc.textContent = state.goal_text;

    const goalKey = state.goals.map((g) => `${g.part_type}:${g.matched}/${g.required}`).join(",");
    if (goalKey !== this.lastGoalKey) {
      this.lastGoalKey = goalKey;
      this.goalBadges.innerHTML = "";
      for (const g of state.goals) {
        const badge = el(
          "span",
          `goal-pill${g.satisfied ? " ok" : ""}`,
          `${getPartEntry(g.part_type).name}: ${g.matched}/${g.required}`
        );
        this.goalBadges.append(badge);
      }
    }

    // Simulation buttons.
    this.btnGoStop.textContent = state.running ? "■ Stop" : "▶ Go";
    this.btnGoStop.classList.toggle("running", state.running);
    this.btnPause.disabled = !state.running;
    this.btnPause.textContent = state.paused ? "Resume" : "Pause";
    this.btnPause.classList.toggle("active", state.paused);
    this.btnUndo.disabled = !state.can_undo;
    this.btnRedo.disabled = !state.can_redo;
    this.btnHints.classList.toggle("active", state.show_hints);
    const sceneryCount = state.scenery_count ?? 0;
    const hasSceneryToggle = sceneryCount > 0 || state.workshop_mode;
    this.btnBg.disabled = !hasSceneryToggle;
    this.btnBg.classList.toggle("active", hasSceneryToggle && state.show_background);
    this.btnBg.textContent = sceneryCount > 0 ? `Scenery (${sceneryCount})` : "Scenery";
    this.btnBg.title = hasSceneryToggle
      ? "Hide/show decorative background scenery (wallpaper, clouds, trees)"
      : "No decorative scenery in this puzzle (only puzzles with wallpaper/clouds/trees use this toggle)";
    this.btnReplayToggle.classList.toggle("active", state.rec_playing || state.rec_recording);
    if (this.btnRecToggle) {
      this.btnRecToggle.textContent = state.rec_recording ? "■ Stop & Save .REC" : "● Start Recording";
    }
    this.statusChip.textContent = state.rec_recording
      ? "● REC"
      : state.rec_playing
      ? "▶ REPLAY"
      : state.status_message;
    this.statusChip.classList.toggle("hidden", !this.statusChip.textContent);

    // Side dock (Puzzle bin vs Workshop catalog).
    if (state.workshop_mode) {
      this.renderWorkshopDock(state);
    } else {
      this.renderBin(state);
    }

    if (state.drag_kind !== this.prevDragKind) {
      if (state.drag_kind === "place_paired") {
        this.showToast("Now click where to place the paired RC Explosives (Esc to cancel)", 3000);
      } else if (this.prevDragKind === "place_paired" && state.drag_kind === "none") {
        this.scheduleDraftSave();
      }
      this.prevDragKind = state.drag_kind;
    }

    // Playfield hover tooltip (shown only while holding Shift).
    if (!state.running && state.drag_kind === "none" && state.hovered && !this.htmlDrag) {
      if (!this.activeHover?.key.startsWith("bin:") && !this.activeHover?.key.startsWith("ws:")) {
        this.scheduleTooltip(state.hovered.part_type, state.hovered.locked, `pf:${state.hovered.id}`);
      }
    } else if (this.activeHover?.key.startsWith("pf:")) {
      this.clearTooltip();
    }
    if (this.shiftHeld && this.activeHover && !this.tooltipCard.classList.contains("hidden")) {
      this.positionTooltip();
    }

    // Floating selected part context toolbar.
    this.updateFloatingToolbar(state);

    // Overlay canvas refresh (~30Hz JSON fetch, 60Hz animation/pulse).
    if (nowMs - this.lastOverlayFetch > 32) {
      this.lastOverlayFetch = nowMs;
      try {
        this.cachedOverlay = JSON.parse(this.api.get_overlay_json()) as OverlayData;
      } catch {
        this.cachedOverlay = null;
      }
    }
    this.overlay.render(
      this.cachedOverlay,
      {
        gridMode: this.gridMode,
        showTrails: this.showTrails,
        showZones: this.showZones,
        colorblind: this.colorblind,
        zoom: this.zoom,
        panX: this.panX,
        panY: this.panY,
        fbW: state.fb_width,
        fbH: state.fb_height,
      },
      nowMs
    );
  };

  public destroy(): void {
    cancelAnimationFrame(this.rafId);
  }
}
