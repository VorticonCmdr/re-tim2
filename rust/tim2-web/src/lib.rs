use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseButtonInput, MouseWheel};
use bevy::input::ButtonState;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::window::{PrimaryWindow, WindowResolution};
use js_sys::{Function, Reflect, Uint8Array};
use std::cell::RefCell;
use std::collections::VecDeque;
use tim2_core::game::{KeyAction, ScreenMode, Tim2Engine};
use tim2_core::gfx::framebuffer::SoundEvent;
use tim2_core::gfx::{SCREEN_HEIGHT, SCREEN_WIDTH};
use tim2_core::res::audio_bank::CdAudioCmd;
use tim2_core::res::ResourceArchive;
use wasm_bindgen::prelude::*;

const SAVE_KEY: &str = "tim2_wasm_progress_v1";
const PROFILES_KEY: &str = "tim2_profiles_v1";
const CUSTOM_LEVELS_KEY: &str = "tim2_custom_levels_v1";
const TICK_INTERVAL_SECS: f64 = 1.0 / 24.0;

#[derive(Resource)]
struct FrameTexture(Handle<Image>);

#[derive(Component)]
struct DisplayQuad;

#[derive(Resource)]
struct SimClock {
    accum: f64,
    last_saved: String,
    rgba_buf: Vec<u8>,
    current_w: usize,
    current_h: usize,
}

#[derive(Clone, Copy)]
struct ViewTransform {
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
}

impl Default for ViewTransform {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
        }
    }
}

enum ControlCmd {
    SwitchLanguage(String, Vec<u8>),
    SetSoundEnabled(bool),
    OpenMenu,
    OpenPicker,
    OpenWorkshop,
    ToggleRun,
    ImportLevel(String, Vec<u8>),
    CdTrackEnded,
    OpenMusicBox,
    OpenHelp,
    OpenTour,
    OpenH2h,
    OpenSignIn,
    OpenPreferences,
    OpenFileDialog(bool),
    ToggleTestPuzzle,
}

thread_local! {
    static ENGINE: RefCell<Option<Tim2Engine>> = RefCell::new(None);
    static PENDING_CMDS: RefCell<VecDeque<ControlCmd>> = RefCell::new(VecDeque::new());
    static VIEW_TRANSFORM: RefCell<ViewTransform> = RefCell::new(ViewTransform::default());
    static FB_SIZE: RefCell<(usize, usize)> = RefCell::new((SCREEN_WIDTH, SCREEN_HEIGHT));
    static INPUT_BLOCKED: RefCell<bool> = RefCell::new(false);
}

#[wasm_bindgen]
pub fn start_game(
    resource_map: &[u8],
    resource_001: &[u8],
    lang_dat_name: &str,
    lang_dat: &[u8],
    resource_cfg: &[u8],
    tim2_sx: &[u8],
) -> Result<(), JsValue> {
    let archive = ResourceArchive::from_bytes(
        resource_map.to_vec(),
        resource_001.to_vec(),
        lang_dat_name,
        lang_dat.to_vec(),
        resource_cfg.to_vec(),
        tim2_sx.to_vec(),
    )
    .map_err(|e| JsValue::from_str(&e))?;

    let mut engine = Tim2Engine::new(archive).map_err(|e| JsValue::from_str(&e))?;

    // Restore saved puzzle progress and custom levels from localStorage if available.
    if let Some(saved) = load_local_storage(SAVE_KEY) {
        engine.import_progress(&saved);
    }
    if let Some(custom) = load_local_storage(CUSTOM_LEVELS_KEY) {
        engine.import_custom_levels(&custom);
    }
    if let Some(profs) = load_local_storage(PROFILES_KEY) {
        engine.import_profiles(&profs);
    }
    let last_saved = engine.export_progress();
    let init_w = engine.fb.width;
    let init_h = engine.fb.height;
    FB_SIZE.with(|s| *s.borrow_mut() = (init_w, init_h));
    ENGINE.with(|cell| {
        *cell.borrow_mut() = Some(engine);
    });

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "The Incredible Machine 2".into(),
                    canvas: Some("#tim2-canvas".into()),
                    fit_canvas_to_parent: true,
                    prevent_default_event_handling: true,
                    resolution: WindowResolution::new(init_w as f32, init_h as f32),
                    ..default()
                }),
                ..default()
            })
            .set(ImagePlugin::default_nearest()),
    )
    .insert_resource(ClearColor(Color::srgb(0.05, 0.05, 0.07)))
    .insert_resource(SimClock {
        accum: 0.0,
        last_saved,
        rgba_buf: vec![0u8; init_w * init_h * 4],
        current_w: init_w,
        current_h: init_h,
    })
    .add_systems(Startup, setup_scene)
    .add_systems(
        Update,
        (
            process_commands,
            handle_pointer_and_keys,
            fit_sprite_to_window,
            tick_and_upload,
        )
            .chain(),
    );

    app.run();
    Ok(())
}

fn with_engine<R>(f: impl FnOnce(&Tim2Engine) -> R) -> Option<R> {
    ENGINE.with(|cell| cell.try_borrow().ok().and_then(|g| g.as_ref().map(f)))
}

fn with_engine_mut<R>(f: impl FnOnce(&mut Tim2Engine) -> R) -> Option<R> {
    ENGINE.with(|cell| cell.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

#[wasm_bindgen]
pub fn switch_language_data(lang_dat_name: &str, lang_dat: &[u8]) {
    PENDING_CMDS.with(|q| {
        q.borrow_mut().push_back(ControlCmd::SwitchLanguage(
            lang_dat_name.to_string(),
            lang_dat.to_vec(),
        ));
    });
}

#[wasm_bindgen]
pub fn set_sound_enabled(enabled: bool) {
    PENDING_CMDS.with(|q| {
        q.borrow_mut().push_back(ControlCmd::SetSoundEnabled(enabled));
    });
}

#[wasm_bindgen]
pub fn trigger_action(action: &str) {
    let cmd = match action {
        "menu" => ControlCmd::OpenMenu,
        "picker" => ControlCmd::OpenPicker,
        "workshop" => ControlCmd::OpenWorkshop,
        "run" => ControlCmd::ToggleRun,
        "music" => ControlCmd::OpenMusicBox,
        "help" => ControlCmd::OpenHelp,
        "tour" => ControlCmd::OpenTour,
        "h2h" => ControlCmd::OpenH2h,
        "signin" => ControlCmd::OpenSignIn,
        "prefs" => ControlCmd::OpenPreferences,
        "save_dialog" => ControlCmd::OpenFileDialog(true),
        "load_dialog" => ControlCmd::OpenFileDialog(false),
        "test_puzzle" => ControlCmd::ToggleTestPuzzle,
        _ => return,
    };
    PENDING_CMDS.with(|q| q.borrow_mut().push_back(cmd));
}

#[wasm_bindgen]
pub fn notify_cd_track_ended() {
    PENDING_CMDS.with(|q| q.borrow_mut().push_back(ControlCmd::CdTrackEnded));
}

#[wasm_bindgen]
pub fn import_level_file(filename: &str, bytes: &[u8]) {
    PENDING_CMDS.with(|q| {
        q.borrow_mut()
            .push_back(ControlCmd::ImportLevel(filename.to_string(), bytes.to_vec()));
    });
}

#[wasm_bindgen]
pub fn set_enhanced_mode(enabled: bool) {
    with_engine_mut(|engine| {
        engine.set_enhanced_mode(enabled);
        FB_SIZE.with(|s| *s.borrow_mut() = (engine.fb.width, engine.fb.height));
    });
    if !enabled {
        VIEW_TRANSFORM.with(|vt| *vt.borrow_mut() = ViewTransform::default());
    }
}

#[wasm_bindgen]
pub fn set_input_blocked(blocked: bool) {
    INPUT_BLOCKED.with(|b| *b.borrow_mut() = blocked);
}

#[wasm_bindgen]
pub fn set_sim_speed(speed: f32) {
    with_engine_mut(|engine| {
        engine.sim_speed = speed.clamp(0.1, 4.0);
    });
}

#[wasm_bindgen]
pub fn set_paused(paused: bool) {
    with_engine_mut(|engine| {
        engine.paused = paused;
    });
}

#[wasm_bindgen]
pub fn step_once() {
    with_engine_mut(|engine| {
        engine.step_once();
    });
}

#[wasm_bindgen]
pub fn undo() -> bool {
    with_engine_mut(|engine| engine.undo()).unwrap_or(false)
}

#[wasm_bindgen]
pub fn redo() -> bool {
    with_engine_mut(|engine| engine.redo()).unwrap_or(false)
}

#[wasm_bindgen]
pub fn reset_puzzle() {
    with_engine_mut(|engine| {
        engine.reset_current_puzzle();
    });
}

#[wasm_bindgen]
pub fn load_puzzle(index: usize, puzzle_mode: bool) -> bool {
    with_engine_mut(|engine| {
        if engine.world.running {
            engine.world.end_run();
        }
        engine.tour = None;
        engine.h2h.active = false;
        let ok = engine.load_puzzle(index, puzzle_mode).is_ok();
        if ok && engine.enhanced_mode {
            engine.set_enhanced_mode(true);
            FB_SIZE.with(|s| *s.borrow_mut() = (engine.fb.width, engine.fb.height));
        }
        ok
    })
    .unwrap_or(false)
}

#[wasm_bindgen]
pub fn start_bin_drag(slot_idx: usize) {
    with_engine_mut(|engine| {
        engine.start_bin_drag(slot_idx);
    });
}

#[wasm_bindgen]
pub fn place_from_bin_at(slot_idx: usize, wx: i32, wy: i32) -> bool {
    with_engine_mut(|engine| engine.place_from_bin_at(slot_idx, wx, wy).is_some()).unwrap_or(false)
}

#[wasm_bindgen]
pub fn place_workshop_part_at(part_type: u16, wx: i32, wy: i32) -> bool {
    with_engine_mut(|engine| engine.place_workshop_part_at(part_type, wx, wy).is_some())
        .unwrap_or(false)
}

#[wasm_bindgen]
pub fn begin_live_bin_drag(slot_idx: usize, wx: i32, wy: i32) -> bool {
    with_engine_mut(|engine| engine.begin_live_bin_drag(slot_idx, wx, wy)).unwrap_or(false)
}

#[wasm_bindgen]
pub fn begin_live_workshop_drag(part_type: u16, wx: i32, wy: i32) -> bool {
    with_engine_mut(|engine| engine.begin_live_workshop_drag(part_type, wx, wy)).unwrap_or(false)
}

#[wasm_bindgen]
pub fn abort_live_drag() {
    with_engine_mut(|engine| engine.abort_live_drag());
}

#[wasm_bindgen]
pub fn apply_selected_action(action: &str) -> bool {
    with_engine_mut(|engine| engine.apply_selected_action(action)).unwrap_or(false)
}

#[wasm_bindgen]
pub fn cancel_drag() {
    with_engine_mut(|engine| {
        engine.cancel_drag();
    });
}

#[wasm_bindgen]
pub fn set_view_transform(zoom: f32, pan_x: f32, pan_y: f32) {
    VIEW_TRANSFORM.with(|vt| {
        *vt.borrow_mut() = ViewTransform {
            zoom: zoom.clamp(0.5, 4.0),
            pan_x: pan_x.clamp(-640.0, 640.0),
            pan_y: pan_y.clamp(-480.0, 480.0),
        };
    });
}

#[wasm_bindgen]
pub fn pointer_move(lx: i32, ly: i32) {
    with_engine_mut(|engine| engine.on_mouse_move(lx, ly));
}

#[wasm_bindgen]
pub fn pointer_down(lx: i32, ly: i32, right_button: bool) {
    with_engine_mut(|engine| engine.on_mouse_down(lx, ly, right_button));
}

#[wasm_bindgen]
pub fn pointer_up(lx: i32, ly: i32) {
    with_engine_mut(|engine| engine.on_mouse_up(lx, ly));
}

#[wasm_bindgen]
pub fn get_ui_state_json() -> String {
    with_engine(|engine| engine.export_ui_state_json()).unwrap_or_else(|| "null".to_string())
}

#[wasm_bindgen]
pub fn get_overlay_json() -> String {
    with_engine(|engine| engine.export_overlay_json()).unwrap_or_else(|| "null".to_string())
}

#[wasm_bindgen]
pub fn get_puzzle_catalog_json() -> String {
    with_engine(|engine| engine.export_puzzle_catalog_json()).unwrap_or_else(|| "[]".to_string())
}

#[wasm_bindgen]
pub fn get_part_catalog_json() -> String {
    with_engine(|engine| engine.export_part_catalog_json()).unwrap_or_else(|| "[]".to_string())
}

#[wasm_bindgen]
pub fn render_part_icon_rgba(part_type: u16, size: usize) -> Vec<u8> {
    with_engine(|engine| engine.render_part_icon_rgba(part_type, size)).unwrap_or_default()
}

#[wasm_bindgen]
pub fn export_draft() -> Vec<u8> {
    with_engine(|engine| engine.export_draft_bytes()).unwrap_or_default()
}

#[wasm_bindgen]
pub fn import_draft(puzzle_idx: usize, bytes: &[u8]) -> Result<(), JsValue> {
    let res = with_engine_mut(|engine| engine.import_draft_bytes(puzzle_idx, bytes));
    match res {
        Some(Ok(())) => Ok(()),
        Some(Err(e)) => Err(JsValue::from_str(&e)),
        None => Err(JsValue::from_str("Engine unavailable")),
    }
}

#[wasm_bindgen]
pub fn export_current_lev() -> Vec<u8> {
    with_engine(|engine| engine.world.export_level_data().to_bytes()).unwrap_or_default()
}

#[wasm_bindgen]
pub fn rec_start() {
    with_engine_mut(|engine| engine.rec_start());
}

#[wasm_bindgen]
pub fn rec_stop_export() -> Vec<u8> {
    with_engine_mut(|engine| engine.rec_stop()).unwrap_or_default()
}

#[wasm_bindgen]
pub fn rec_play_resource(name: &str) -> bool {
    with_engine_mut(|engine| engine.start_rec_replay(name)).unwrap_or(false)
}

#[wasm_bindgen]
pub fn rec_play_bytes(bytes: &[u8]) -> bool {
    with_engine_mut(|engine| engine.rec_play_bytes(bytes.to_vec())).unwrap_or(false)
}

#[wasm_bindgen]
pub fn rec_stop_playback() {
    with_engine_mut(|engine| engine.rec_stop_playback());
}

#[wasm_bindgen]
pub fn set_music_volume(vol: u8) {
    let clamped = vol.min(15);
    with_engine_mut(|engine| {
        engine.cd_audio.volume = clamped;
    });
    call_js_set_volume("__tim2SetMusicVolume", clamped);
}

#[wasm_bindgen]
pub fn set_sfx_volume(vol: u8) {
    let clamped = vol.min(15);
    call_js_set_volume("__tim2SetSfxVolume", clamped);
}

#[wasm_bindgen]
pub fn set_env_param(gravity: i32, air_density: i32) {
    with_engine_mut(|engine| {
        if engine.world.workshop_mode && !engine.world.running {
            engine.world.gravity = gravity.clamp(0, 512);
            engine.world.air_density = air_density.clamp(0, 128);
            engine.editor_dirty = true;
        }
    });
}

#[wasm_bindgen]
pub fn toggle_hints() {
    with_engine_mut(|engine| {
        engine.show_hints = !engine.show_hints;
        if !engine.show_hints {
            engine.active_hint_popup = None;
        }
    });
}

#[wasm_bindgen]
pub fn toggle_background() {
    with_engine_mut(|engine| {
        engine.world.show_background = !engine.world.show_background;
    });
}

#[wasm_bindgen]
pub fn toggle_pick_background() {
    with_engine_mut(|engine| {
        if engine.world.workshop_mode {
            engine.world.pick_background = !engine.world.pick_background;
        }
    });
}

#[wasm_bindgen]
pub fn open_music_box() {
    PENDING_CMDS.with(|q| q.borrow_mut().push_back(ControlCmd::OpenMusicBox));
}

#[wasm_bindgen]
pub fn open_help() {
    PENDING_CMDS.with(|q| q.borrow_mut().push_back(ControlCmd::OpenHelp));
}

fn setup_scene(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let (init_w, init_h) = FB_SIZE.with(|s| *s.borrow());
    let mut image = Image::new_fill(
        Extent3d {
            width: init_w as u32,
            height: init_h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    let handle = images.add(image);

    commands.spawn(Camera2d);
    commands.spawn((Sprite::from_image(handle.clone()), DisplayQuad));
    commands.insert_resource(FrameTexture(handle));
}

fn fit_sprite_to_window(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut sprites: Query<&mut Transform, With<DisplayQuad>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let (fb_w, fb_h) = FB_SIZE.with(|s| *s.borrow());
    let vt = VIEW_TRANSFORM.with(|v| *v.borrow());
    let base_scale = (window.width() / fb_w.max(1) as f32)
        .min(window.height() / fb_h.max(1) as f32)
        .max(0.1);
    let scale = base_scale * vt.zoom;
    for mut tf in &mut sprites {
        tf.scale = Vec3::new(scale, scale, 1.0);
        tf.translation = Vec3::new(-vt.pan_x * scale, vt.pan_y * scale, 0.0);
    }
}

fn window_to_logical(window: &Window, pos: Vec2, fb_w: usize, fb_h: usize) -> (i32, i32) {
    let w = window.width();
    let h = window.height();
    let vt = VIEW_TRANSFORM.with(|v| *v.borrow());
    let base_scale = (w / fb_w.max(1) as f32)
        .min(h / fb_h.max(1) as f32)
        .max(0.1);
    let scale = base_scale * vt.zoom;
    let center_x = w * 0.5 - vt.pan_x * scale;
    let center_y = h * 0.5 - vt.pan_y * scale;
    let lx = ((pos.x - center_x) / scale + fb_w as f32 * 0.5) as i32;
    let ly = ((pos.y - center_y) / scale + fb_h as f32 * 0.5) as i32;
    (
        lx.clamp(0, fb_w.max(1) as i32 - 1),
        ly.clamp(0, fb_h.max(1) as i32 - 1),
    )
}

fn is_html_input_focused() -> bool {
    let Some(win) = web_sys::window() else {
        return false;
    };
    let Some(doc) = win.document() else {
        return false;
    };
    let Ok(active) = Reflect::get(&doc, &JsValue::from_str("activeElement")) else {
        return false;
    };
    if active.is_null() || active.is_undefined() {
        return false;
    }
    let Ok(tag) = Reflect::get(&active, &JsValue::from_str("tagName")) else {
        return false;
    };
    let Some(tag_str) = tag.as_string() else {
        return false;
    };
    matches!(tag_str.as_str(), "INPUT" | "TEXTAREA" | "SELECT")
}

fn process_commands() {
    let mut stop_all_audio = false;
    with_engine_mut(|engine| {
        PENDING_CMDS.with(|q| {
            let mut q = q.borrow_mut();
            while let Some(cmd) = q.pop_front() {
                match cmd {
                    ControlCmd::SwitchLanguage(name, data) => {
                        let _ = engine.switch_language(&name, data);
                    }
                    ControlCmd::SetSoundEnabled(en) => {
                        engine.sound_enabled = en;
                        if !en {
                            stop_all_audio = true;
                        }
                    }
                    ControlCmd::OpenMenu => {
                        if engine.world.running {
                            engine.world.end_run();
                        }
                        engine.tour = None;
                        engine.h2h.active = false;
                        engine.mode = ScreenMode::MainMenu;
                    }
                    ControlCmd::OpenPicker => {
                        if engine.world.running {
                            engine.world.end_run();
                        }
                        engine.tour = None;
                        engine.h2h.active = false;
                        engine.mode = ScreenMode::PuzzlePicker;
                    }
                    ControlCmd::OpenWorkshop => {
                        engine.tour = None;
                        engine.h2h.active = false;
                        engine.start_workshop();
                    }
                    ControlCmd::ToggleRun => {
                        engine.toggle_run();
                    }
                    ControlCmd::CdTrackEnded => {
                        engine.on_cd_track_ended();
                    }
                    ControlCmd::OpenMusicBox => {
                        engine.open_music_box();
                    }
                    ControlCmd::OpenHelp => {
                        engine.open_help(None);
                    }
                    ControlCmd::OpenTour => {
                        engine.open_tour_menu();
                    }
                    ControlCmd::OpenH2h => {
                        engine.open_h2h_setup();
                    }
                    ControlCmd::OpenSignIn => {
                        engine.open_signin();
                    }
                    ControlCmd::OpenPreferences => {
                        engine.open_preferences();
                    }
                    ControlCmd::OpenFileDialog(saving) => {
                        engine.open_file_dialog(saving);
                    }
                    ControlCmd::ToggleTestPuzzle => {
                        engine.toggle_test_puzzle();
                    }
                    ControlCmd::ImportLevel(name, bytes) => {
                        if let Err(e) = engine.import_level_bytes(&name, &bytes) {
                            engine.status_message = format!("Import failed: {}", e);
                        } else {
                            engine.custom_levels_dirty = true;
                        }
                    }
                }
            }
        });
    });
    if stop_all_audio {
        call_js_stop_all();
    }
}

fn handle_pointer_and_keys(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cursor_ev: EventReader<CursorMoved>,
    mut mouse_btn_ev: EventReader<MouseButtonInput>,
    mut wheel_ev: EventReader<MouseWheel>,
    mut key_ev: EventReader<KeyboardInput>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };

    if INPUT_BLOCKED.with(|b| *b.borrow()) || is_html_input_focused() {
        cursor_ev.clear();
        mouse_btn_ev.clear();
        wheel_ev.clear();
        key_ev.clear();
        return;
    }

    let (fb_w, fb_h) = FB_SIZE.with(|s| *s.borrow());

    with_engine_mut(|engine| {
        for ev in cursor_ev.read() {
            let (lx, ly) = window_to_logical(window, ev.position, fb_w, fb_h);
            engine.on_mouse_move(lx, ly);
        }

        let cursor_pos = window
            .cursor_position()
            .map(|p| window_to_logical(window, p, fb_w, fb_h))
            .unwrap_or((engine.mouse_x, engine.mouse_y));

        for ev in mouse_btn_ev.read() {
            let is_right = ev.button == MouseButton::Right;
            if ev.button == MouseButton::Left || is_right {
                match ev.state {
                    ButtonState::Pressed => {
                        engine.on_mouse_down(cursor_pos.0, cursor_pos.1, is_right);
                    }
                    ButtonState::Released => {
                        engine.on_mouse_up(cursor_pos.0, cursor_pos.1);
                    }
                }
            }
        }

        for ev in wheel_ev.read() {
            if ev.y.abs() > 0.01 {
                engine.on_wheel(if ev.y > 0.0 { 1 } else { -1 });
            }
        }

        // Route character input to active modal text fields and skip playfield hotkeys.
        if engine.is_text_input_active() {
            for ev in key_ev.read() {
                if ev.state != ButtonState::Pressed {
                    continue;
                }
                match &ev.logical_key {
                    Key::Backspace => engine.on_backspace(),
                    Key::Escape => engine.on_key(KeyAction::Escape),
                    Key::Space => engine.on_char(' '),
                    Key::Character(s) => {
                        for ch in s.chars() {
                            engine.on_char(ch);
                        }
                    }
                    _ => {}
                }
            }
            return;
        }
        key_ev.clear();

        let ctrl_or_cmd = keys.pressed(KeyCode::ControlLeft)
            || keys.pressed(KeyCode::ControlRight)
            || keys.pressed(KeyCode::SuperLeft)
            || keys.pressed(KeyCode::SuperRight);
        let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);

        // Multi-step Undo / Redo (Cmd/Ctrl+Z, Cmd/Ctrl+Shift+Z, Ctrl+Y).
        if ctrl_or_cmd && keys.just_pressed(KeyCode::KeyZ) {
            if shift {
                engine.redo();
            } else {
                engine.undo();
            }
            return;
        }
        if ctrl_or_cmd && keys.just_pressed(KeyCode::KeyY) {
            engine.redo();
            return;
        }

        // Pause & single-frame step hotkeys.
        if !ctrl_or_cmd && keys.just_pressed(KeyCode::KeyP) && engine.world.running {
            engine.paused = !engine.paused;
        }
        if !ctrl_or_cmd && keys.just_pressed(KeyCode::Period) && engine.mode == ScreenMode::Playfield
        {
            engine.step_once();
        }

        let key_map: &[(KeyCode, KeyAction)] = &[
            (KeyCode::Escape, KeyAction::Escape),
            (KeyCode::Enter, KeyAction::Enter),
            (KeyCode::Space, KeyAction::Space),
            (KeyCode::KeyR, KeyAction::Reset),
            (KeyCode::KeyH, KeyAction::Hint),
            (KeyCode::KeyF, KeyAction::Flip),
            (KeyCode::KeyX, KeyAction::Flip),
            (KeyCode::KeyY, KeyAction::FlipV),
            (KeyCode::KeyQ, KeyAction::Rotate),
            (KeyCode::KeyE, KeyAction::Rotate),
            (KeyCode::Equal, KeyAction::Grow),
            (KeyCode::NumpadAdd, KeyAction::Grow),
            (KeyCode::Minus, KeyAction::Shrink),
            (KeyCode::NumpadSubtract, KeyAction::Shrink),
            (KeyCode::Delete, KeyAction::Delete),
            (KeyCode::Backspace, KeyAction::Delete),
            (KeyCode::BracketRight, KeyAction::NextPuzzle),
            (KeyCode::BracketLeft, KeyAction::PrevPuzzle),
            (KeyCode::KeyZ, KeyAction::Rewind),
            (KeyCode::KeyD, KeyAction::Duplicate),
            (KeyCode::KeyM, KeyAction::Music),
            (KeyCode::F1, KeyAction::Help),
            (KeyCode::F12, KeyAction::Screenshot),
            (KeyCode::Tab, KeyAction::Tab),
            (KeyCode::ArrowLeft, KeyAction::Left),
            (KeyCode::ArrowRight, KeyAction::Right),
            (KeyCode::ArrowUp, KeyAction::Up),
            (KeyCode::ArrowDown, KeyAction::Down),
        ];
        for &(code, action) in key_map {
            if keys.just_pressed(code) {
                engine.on_key(action);
            }
        }
    });
}

fn tick_and_upload(
    time: Res<Time>,
    mut clock: ResMut<SimClock>,
    frame_tex: Res<FrameTexture>,
    mut images: ResMut<Assets<Image>>,
) {
    let dt = time.delta_secs_f64().min(0.1);

    let mut sounds_out: Vec<(SoundEvent, Option<Vec<u8>>)> = Vec::new();
    let mut cd_cmds_out: Vec<CdAudioCmd> = Vec::new();
    let mut save_progress: Option<String> = None;
    let mut save_custom: Option<String> = None;
    let mut save_profiles: Option<String> = None;
    let mut switch_lang: Option<String> = None;
    let mut download_req: Option<(String, Vec<u8>)> = None;
    let mut upload_req = false;
    let mut editor_dirty = false;
    let mut rendered_dims = (clock.current_w, clock.current_h);

    let last_saved = clock.last_saved.clone();
    let mut accum = clock.accum;

    with_engine_mut(|engine| {
        if engine.world.running && engine.paused {
            accum = 0.0;
        } else {
            let rate = if engine.world.running {
                engine.sim_speed.clamp(0.1, 4.0) as f64
            } else {
                1.0
            };
            accum += dt * rate;
            let mut steps = 0usize;
            while accum >= TICK_INTERVAL_SECS && steps < 12 {
                accum -= TICK_INTERVAL_SECS;
                engine.tick();
                steps += 1;
            }
            if steps >= 12 {
                accum = 0.0;
            }
        }

        // Collect audio events before dropping engine borrow.
        for ev in engine.drain_sounds() {
            let pcm = match &ev {
                SoundEvent::PlaySfx(id) => engine.assets.raw_sfx(*id).map(|b| b.to_vec()),
                _ => None,
            };
            sounds_out.push((ev, pcm));
        }
        cd_cmds_out = engine.drain_cd_commands();

        let cur_saved = engine.export_progress();
        if cur_saved != last_saved {
            save_progress = Some(cur_saved);
        }
        if engine.custom_levels_dirty {
            engine.custom_levels_dirty = false;
            save_custom = Some(engine.export_custom_levels());
        }
        if engine.profiles_dirty {
            engine.profiles_dirty = false;
            save_profiles = Some(engine.export_profiles());
        }
        if engine.editor_dirty {
            engine.editor_dirty = false;
            editor_dirty = true;
        }
        switch_lang = engine.pending_language.take();
        download_req = engine.take_download_request();
        if engine.pending_upload_request {
            engine.pending_upload_request = false;
            upload_req = true;
        }

        rendered_dims = engine.render_into(&mut clock.rgba_buf);
    });

    clock.accum = accum;

    // Emit JS side effects safely outside the ENGINE RefCell borrow.
    for (ev, pcm_opt) in sounds_out {
        match ev {
            SoundEvent::PlaySfx(id) => {
                if let Some(pcm) = pcm_opt {
                    call_js_play_sfx(id, &pcm);
                }
            }
            SoundEvent::StopAll => call_js_stop_all(),
            SoundEvent::StopSfx(_) => {}
        }
    }
    for cmd in cd_cmds_out {
        match cmd {
            CdAudioCmd::PlayTrack { track, .. } => call_js_play_cd_track(track),
            CdAudioCmd::Stop => call_js_stop_cd_track(),
            CdAudioCmd::SetMusicVolume(v) => call_js_set_volume("__tim2SetMusicVolume", v),
            CdAudioCmd::SetSfxVolume(v) => call_js_set_volume("__tim2SetSfxVolume", v),
        }
    }
    if let Some(cur) = save_progress {
        save_local_storage(SAVE_KEY, &cur);
        clock.last_saved = cur;
    }
    if let Some(data) = save_custom {
        save_local_storage(CUSTOM_LEVELS_KEY, &data);
    }
    if let Some(data) = save_profiles {
        save_local_storage(PROFILES_KEY, &data);
    }
    if editor_dirty {
        call_js_editor_dirty();
    }
    if let Some(lang_file) = switch_lang {
        call_js_switch_language(&lang_file);
    }
    if let Some((fname, bytes)) = download_req {
        call_js_download_file(&fname, &bytes);
    }
    if upload_req {
        call_js_request_upload();
    }

    // Update Bevy texture (resizing dynamically between 640×480 Classic and 640×400 Enhanced).
    let (w, h) = rendered_dims;
    FB_SIZE.with(|s| *s.borrow_mut() = (w, h));
    if let Some(image) = images.get_mut(&frame_tex.0) {
        let resized = w != clock.current_w || h != clock.current_h;
        if resized {
            image.texture_descriptor.size = Extent3d {
                width: w as u32,
                height: h as u32,
                depth_or_array_layers: 1,
            };
            image.data = Some(clock.rgba_buf.clone());
            clock.current_w = w;
            clock.current_h = h;
        } else if let Some(data) = image.data.as_mut() {
            if data.len() == clock.rgba_buf.len() {
                data.copy_from_slice(&clock.rgba_buf);
            } else {
                image.data = Some(clock.rgba_buf.clone());
            }
        }
    }
}

fn call_js_play_sfx(id: u32, pcm: &[u8]) {
    let Some(win) = web_sys::window() else { return; };
    let Ok(val) = Reflect::get(&win, &JsValue::from_str("__tim2PlayRawSfx")) else { return; };
    if let Ok(func) = val.dyn_into::<Function>() {
        let arr = Uint8Array::from(pcm);
        let _ = func.call2(&JsValue::NULL, &JsValue::from_f64(id as f64), &arr);
    }
}

fn call_js_stop_all() {
    let Some(win) = web_sys::window() else { return; };
    let Ok(val) = Reflect::get(&win, &JsValue::from_str("__tim2StopAllSfx")) else { return; };
    if let Ok(func) = val.dyn_into::<Function>() {
        let _ = func.call0(&JsValue::NULL);
    }
}

fn call_js_play_cd_track(track: u8) {
    let Some(win) = web_sys::window() else { return; };
    let Ok(val) = Reflect::get(&win, &JsValue::from_str("__tim2PlayCdTrack")) else { return; };
    if let Ok(func) = val.dyn_into::<Function>() {
        let _ = func.call1(&JsValue::NULL, &JsValue::from_f64(track as f64));
    }
}

fn call_js_stop_cd_track() {
    let Some(win) = web_sys::window() else { return; };
    let Ok(val) = Reflect::get(&win, &JsValue::from_str("__tim2StopCdTrack")) else { return; };
    if let Ok(func) = val.dyn_into::<Function>() {
        let _ = func.call0(&JsValue::NULL);
    }
}

fn call_js_set_volume(fn_name: &str, vol: u8) {
    let Some(win) = web_sys::window() else { return; };
    let Ok(val) = Reflect::get(&win, &JsValue::from_str(fn_name)) else { return; };
    if let Ok(func) = val.dyn_into::<Function>() {
        let _ = func.call1(&JsValue::NULL, &JsValue::from_f64(vol as f64 / 15.0));
    }
}

fn call_js_editor_dirty() {
    let Some(win) = web_sys::window() else { return; };
    let Ok(val) = Reflect::get(&win, &JsValue::from_str("__tim2OnEditorDirty")) else { return; };
    if let Ok(func) = val.dyn_into::<Function>() {
        let _ = func.call0(&JsValue::NULL);
    }
}

fn call_js_download_file(filename: &str, bytes: &[u8]) {
    let Some(win) = web_sys::window() else { return; };
    let Ok(val) = Reflect::get(&win, &JsValue::from_str("__tim2DownloadFile")) else { return; };
    if let Ok(func) = val.dyn_into::<Function>() {
        let arr = Uint8Array::from(bytes);
        let _ = func.call2(&JsValue::NULL, &JsValue::from_str(filename), &arr);
    }
}

fn call_js_request_upload() {
    let Some(win) = web_sys::window() else { return; };
    let Ok(val) = Reflect::get(&win, &JsValue::from_str("__tim2RequestUpload")) else { return; };
    if let Ok(func) = val.dyn_into::<Function>() {
        let _ = func.call0(&JsValue::NULL);
    }
}

fn call_js_switch_language(filename: &str) {
    let Some(win) = web_sys::window() else { return; };
    let Ok(val) = Reflect::get(&win, &JsValue::from_str("__tim2SwitchLanguage")) else { return; };
    if let Ok(func) = val.dyn_into::<Function>() {
        let _ = func.call1(&JsValue::NULL, &JsValue::from_str(filename));
    }
}

fn load_local_storage(key: &str) -> Option<String> {
    let win = web_sys::window()?;
    let storage = win.local_storage().ok()??;
    storage.get_item(key).ok()?
}

fn save_local_storage(key: &str, value: &str) {
    if let Some(win) = web_sys::window() {
        if let Ok(Some(storage)) = win.local_storage() {
            let _ = storage.set_item(key, value);
        }
    }
}
