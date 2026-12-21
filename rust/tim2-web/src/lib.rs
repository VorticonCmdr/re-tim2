use bevy::asset::RenderAssetUsages;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseButtonInput, MouseWheel};
use bevy::input::ButtonState;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::image::ImageSampler;
use bevy::window::{PrimaryWindow, WindowResolution};
use js_sys::{Function, Reflect, Uint8Array};
use std::cell::RefCell;
use std::collections::VecDeque;
use tim2_core::game::{KeyAction, Tim2Engine};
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
}

thread_local! {
    static PENDING_CMDS: RefCell<VecDeque<ControlCmd>> = RefCell::new(VecDeque::new());
}

struct EngineState {
    engine: Tim2Engine,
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

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "The Incredible Machine 2".into(),
                    canvas: Some("#tim2-canvas".into()),
                    fit_canvas_to_parent: true,
                    prevent_default_event_handling: true,
                    resolution: WindowResolution::new(SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32),
                    ..default()
                }),
                ..default()
            })
            .set(ImagePlugin::default_nearest()),
    )
    .insert_resource(ClearColor(Color::srgb(0.05, 0.05, 0.07)))
    .insert_non_send_resource(EngineState { engine })
    .insert_resource(SimClock {
        accum: 0.0,
        last_saved,
        rgba_buf: vec![0u8; SCREEN_WIDTH * SCREEN_HEIGHT * 4],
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

fn setup_scene(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_fill(
        Extent3d {
            width: SCREEN_WIDTH as u32,
            height: SCREEN_HEIGHT as u32,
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
    commands.spawn((
        Sprite::from_image(handle.clone()),
        DisplayQuad,
    ));
    commands.insert_resource(FrameTexture(handle));
}

fn fit_sprite_to_window(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut sprites: Query<&mut Transform, With<DisplayQuad>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let scale_x = window.width() / SCREEN_WIDTH as f32;
    let scale_y = window.height() / SCREEN_HEIGHT as f32;
    let scale = scale_x.min(scale_y).max(0.1);
    for mut tf in &mut sprites {
        tf.scale = Vec3::new(scale, scale, 1.0);
    }
}

fn window_to_logical(window: &Window, pos: Vec2) -> (i32, i32) {
    let w = window.width();
    let h = window.height();
    let scale = (w / SCREEN_WIDTH as f32).min(h / SCREEN_HEIGHT as f32).max(0.1);
    let disp_w = SCREEN_WIDTH as f32 * scale;
    let disp_h = SCREEN_HEIGHT as f32 * scale;
    let off_x = (w - disp_w) * 0.5;
    let off_y = (h - disp_h) * 0.5;
    let lx = ((pos.x - off_x) / scale) as i32;
    let ly = ((pos.y - off_y) / scale) as i32;
    (
        lx.clamp(0, SCREEN_WIDTH as i32 - 1),
        ly.clamp(0, SCREEN_HEIGHT as i32 - 1),
    )
}

fn process_commands(mut state: NonSendMut<EngineState>) {
    PENDING_CMDS.with(|q| {
        let mut q = q.borrow_mut();
        while let Some(cmd) = q.pop_front() {
            match cmd {
                ControlCmd::SwitchLanguage(name, data) => {
                    let _ = state.engine.switch_language(&name, data);
                }
                ControlCmd::SetSoundEnabled(en) => {
                    state.engine.sound_enabled = en;
                    if !en {
                        call_js_stop_all();
                    }
                }
                ControlCmd::OpenMenu => {
                    if state.engine.world.running {
                        state.engine.world.end_run();
                    }
                    state.engine.tour = None;
                    state.engine.h2h.active = false;
                    state.engine.mode = tim2_core::game::ScreenMode::MainMenu;
                }
                ControlCmd::OpenPicker => {
                    if state.engine.world.running {
                        state.engine.world.end_run();
                    }
                    state.engine.tour = None;
                    state.engine.h2h.active = false;
                    state.engine.mode = tim2_core::game::ScreenMode::PuzzlePicker;
                }
                ControlCmd::OpenWorkshop => {
                    state.engine.tour = None;
                    state.engine.h2h.active = false;
                    state.engine.start_workshop();
                }
                ControlCmd::ToggleRun => {
                    state.engine.toggle_run();
                }
                ControlCmd::CdTrackEnded => {
                    state.engine.on_cd_track_ended();
                }
                ControlCmd::OpenMusicBox => {
                    state.engine.open_music_box();
                }
                ControlCmd::ImportLevel(name, bytes) => {
                    if let Err(e) = state.engine.import_level_bytes(&name, &bytes) {
                        state.engine.status_message = format!("Import failed: {}", e);
                    } else {
                        state.engine.custom_levels_dirty = true;
                    }
                }
            }
        }
    });
}

fn handle_pointer_and_keys(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cursor_ev: EventReader<CursorMoved>,
    mut mouse_btn_ev: EventReader<MouseButtonInput>,
    mut wheel_ev: EventReader<MouseWheel>,
    mut key_ev: EventReader<KeyboardInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mut state: NonSendMut<EngineState>,
) {
    let Ok(window) = windows.single() else {
        return;
    };

    for ev in cursor_ev.read() {
        let (lx, ly) = window_to_logical(window, ev.position);
        state.engine.on_mouse_move(lx, ly);
    }

    let cursor_pos = window
        .cursor_position()
        .map(|p| window_to_logical(window, p))
        .unwrap_or((state.engine.mouse_x, state.engine.mouse_y));

    for ev in mouse_btn_ev.read() {
        let is_right = ev.button == MouseButton::Right;
        if ev.button == MouseButton::Left || is_right {
            match ev.state {
                ButtonState::Pressed => {
                    state.engine.on_mouse_down(cursor_pos.0, cursor_pos.1, is_right);
                }
                ButtonState::Released => {
                    state.engine.on_mouse_up(cursor_pos.0, cursor_pos.1);
                }
            }
        }
    }

    for ev in wheel_ev.read() {
        if ev.y.abs() > 0.01 {
            state.engine.on_wheel(if ev.y > 0.0 { 1 } else { -1 });
        }
    }

    // Route character input to active modal text fields and skip playfield hotkeys.
    if state.engine.is_text_input_active() {
        for ev in key_ev.read() {
            if ev.state != ButtonState::Pressed {
                continue;
            }
            match &ev.logical_key {
                Key::Backspace => state.engine.on_backspace(),
                Key::Escape => state.engine.on_key(KeyAction::Escape),
                Key::Space => state.engine.on_char(' '),
                Key::Character(s) => {
                    for ch in s.chars() {
                        state.engine.on_char(ch);
                    }
                }
                _ => {}
            }
        }
        return;
    }
    key_ev.clear();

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
            state.engine.on_key(action);
        }
    }
}

fn tick_and_upload(
    time: Res<Time>,
    mut clock: ResMut<SimClock>,
    frame_tex: Res<FrameTexture>,
    mut images: ResMut<Assets<Image>>,
    mut state: NonSendMut<EngineState>,
) {
    clock.accum += time.delta_secs_f64().min(0.1);
    while clock.accum >= TICK_INTERVAL_SECS {
        clock.accum -= TICK_INTERVAL_SECS;
        state.engine.tick();
    }

    // Drain audio events to Web Audio API bridge.
    for ev in state.engine.drain_sounds() {
        match ev {
            SoundEvent::PlaySfx(id) => {
                if let Some(raw) = state.engine.assets.raw_sfx(id) {
                    call_js_play_sfx(id, raw);
                }
            }
            SoundEvent::StopAll => call_js_stop_all(),
            SoundEvent::StopSfx(_) => {}
        }
    }
    // Drain CD audio music commands (`src/cdaudio.c` -> HTTP Range stream of `game/cd/tim2.bin`).
    for cmd in state.engine.drain_cd_commands() {
        match cmd {
            CdAudioCmd::PlayTrack { track, .. } => call_js_play_cd_track(track),
            CdAudioCmd::Stop => call_js_stop_cd_track(),
            CdAudioCmd::SetMusicVolume(v) => call_js_set_volume("__tim2SetMusicVolume", v),
            CdAudioCmd::SetSfxVolume(v) => call_js_set_volume("__tim2SetSfxVolume", v),
        }
    }

    // Persist progress and custom levels when changed.
    let cur_saved = state.engine.export_progress();
    if cur_saved != clock.last_saved {
        save_local_storage(SAVE_KEY, &cur_saved);
        clock.last_saved = cur_saved;
    }
    if state.engine.custom_levels_dirty {
        state.engine.custom_levels_dirty = false;
        let data = state.engine.export_custom_levels();
        save_local_storage(CUSTOM_LEVELS_KEY, &data);
    }
    if state.engine.profiles_dirty {
        state.engine.profiles_dirty = false;
        let data = state.engine.export_profiles();
        save_local_storage(PROFILES_KEY, &data);
    }
    if let Some(lang_file) = state.engine.pending_language.take() {
        call_js_switch_language(&lang_file);
    }
    // Bridge `.LEV` file downloads / uploads to browser.
    if let Some((fname, bytes)) = state.engine.take_download_request() {
        call_js_download_file(&fname, &bytes);
    }
    if state.engine.pending_upload_request {
        state.engine.pending_upload_request = false;
        call_js_request_upload();
    }

    // Render 640×480 framebuffer and upload into Bevy texture.
    state.engine.render(&mut clock.rgba_buf);
    if let Some(image) = images.get_mut(&frame_tex.0) {
        if let Some(data) = image.data.as_mut() {
            if data.len() == clock.rgba_buf.len() {
                data.copy_from_slice(&clock.rgba_buf);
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
