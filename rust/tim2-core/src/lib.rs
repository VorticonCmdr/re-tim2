pub mod game;
pub mod gfx;
pub mod res;
pub mod sim;

#[cfg(test)]
mod tests {
    use super::res::anim::AnimAsset;
    use super::res::bitmap::{BitmapAsset, TRANSPARENT};
    use super::res::font::FontAsset;
    use super::res::iface::InterfaceAsset;
    use super::res::level::LevelData;
    use super::res::palette::Palette;
    use super::res::part_par::ParAsset;
    use super::res::screen::ScreenImage;
    use super::res::sound::{load_raw_sfx, parse_sx_index};
    use super::res::strings::{
        parse_cursor_points, parse_levels_inf, parse_part_names_from_solve, parse_res_id_map,
    };
    use super::res::ResourceArchive;
    use std::path::PathBuf;

    fn load_game_archive() -> ResourceArchive {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let game = root.join("game");
        let map = std::fs::read(game.join("RESOURCE.MAP")).expect("read RESOURCE.MAP");
        let vol = std::fs::read(game.join("RESOURCE.001")).expect("read RESOURCE.001");
        let eng = std::fs::read(game.join("ENGLISH.DAT")).expect("read ENGLISH.DAT");
        let cfg = std::fs::read(game.join("RESOURCE.CFG")).expect("read RESOURCE.CFG");
        let sx = std::fs::read(game.join("TIM2.SX")).expect("read TIM2.SX");
        ResourceArchive::from_bytes(map, vol, "ENGLISH.DAT", eng, cfg, sx).expect("open archive")
    }

    #[test]
    fn test_all_game_resources_decode() {
        let arch = load_game_archive();
        assert_eq!(arch.base_count(), 1467);
        assert_eq!(arch.lang_count(), 18);

        // Palettes
        for name in ["TIM.PAL", "SIERRA.PAL", "TITLE.PAL", "BLACK.PAL", "TIM2.PAL"] {
            let d = arch.get(name).unwrap_or_else(|| panic!("missing {}", name));
            let pal = Palette::from_bytes(d).unwrap_or_else(|e| panic!("{}: {}", name, e));
            assert_eq!(pal.colors[0][3], 255);
        }

        // All 468 BMPs
        let bmps = arch.list_with_ext("BMP");
        assert!(bmps.len() >= 467, "expected >=467 bmps, got {}", bmps.len());
        let mut nonzero_frames = 0usize;
        for name in &bmps {
            let d = arch.get(name).unwrap();
            let bmp = BitmapAsset::from_bytes(d)
                .unwrap_or_else(|e| panic!("BMP {} failed: {}", name, e));
            assert!(!bmp.frames.is_empty(), "BMP {} has 0 frames", name);
            for f in &bmp.frames {
                if f.pixels.iter().any(|&p| p != TRANSPARENT) {
                    nonzero_frames += 1;
                }
            }
        }
        assert!(nonzero_frames > 1000, "expected >1000 nonzero BMP frames, got {}", nonzero_frames);

        // Both SCR screens
        let sierra = ScreenImage::from_bytes(arch.get("SIERRA.SCR").unwrap()).expect("SIERRA.SCR");
        assert_eq!((sierra.width, sierra.height), (640, 480));
        assert!(sierra.pixels.iter().any(|&p| p != 0));
        let title = ScreenImage::from_bytes(arch.get("TITLE.SCR").unwrap()).expect("TITLE.SCR");
        assert_eq!((title.width, title.height), (640, 377));
        assert!(title.pixels.iter().any(|&p| p != 0));
        // Verify bottom quarter of TITLE.SCR is properly decoded (not zeroed from LZW desync).
        let bottom_start = (title.height as usize - 60) * title.width as usize;
        let bottom_nonzero = title.pixels[bottom_start..].iter().filter(|&&p| p != 0).count();
        assert!(bottom_nonzero > 10_000, "TITLE.SCR bottom rows mostly empty: {}", bottom_nonzero);

        // All 6 FNT fonts
        let fnts = arch.list_with_ext("FNT");
        assert_eq!(fnts.len(), 6);
        for name in &fnts {
            let fnt = FontAsset::from_bytes(arch.get(name).unwrap())
                .unwrap_or_else(|e| panic!("FNT {} failed: {}", name, e));
            assert!(fnt.measure_text("Hello TIM2!") > 0, "font {} measured 0", name);
        }

        // All 433+ ANMs
        let anms = arch.list_with_ext("ANM");
        assert!(anms.len() >= 433, "expected >=433 anms, got {}", anms.len());
        let mut nonempty_anms = 0usize;
        for name in &anms {
            let anm = AnimAsset::from_bytes(arch.get(name).unwrap())
                .unwrap_or_else(|e| panic!("ANM {} failed: {}", name, e));
            if anm.count() > 0 {
                nonempty_anms += 1;
            }
        }
        assert!(nonempty_anms > 400, "expected >400 nonempty ANMs, got {}", nonempty_anms);

        // All 149 PARs
        let pars = arch.list_with_ext("PAR");
        assert_eq!(pars.len(), 149);
        for name in &pars {
            let _par = ParAsset::from_bytes(arch.get(name).unwrap())
                .unwrap_or_else(|e| panic!("PAR {} failed: {}", name, e));
        }

        // All ITFs
        let itfs = arch.list_with_ext("ITF");
        assert!(itfs.len() >= 35, "expected >=35 itfs, got {}", itfs.len());
        for name in &itfs {
            let itf = InterfaceAsset::from_bytes(arch.get(name).unwrap())
                .unwrap_or_else(|e| panic!("ITF {} failed: {}", name, e));
            assert!(!itf.widgets.is_empty(), "ITF {} has 0 widgets", name);
        }

        // All 206 LEVs
        let levs = arch.list_with_ext("LEV");
        assert_eq!(levs.len(), 206);
        for name in &levs {
            let lev = LevelData::from_bytes(arch.get(name).unwrap())
                .unwrap_or_else(|e| panic!("LEV {} failed: {}", name, e));
            assert!(!lev.name.is_empty(), "LEV {} has empty name", name);
        }

        // Strings / metadata
        let levels_inf = parse_levels_inf(arch.get("LEVELS.INF").unwrap());
        assert_eq!(levels_inf.len(), 206);
        let desc = parse_res_id_map(arch.get("DESCRIPT.RES").unwrap());
        assert!(desc.len() > 20);
        let cursors = parse_cursor_points(arch.get("CURSOR.RES").unwrap());
        assert!(cursors.len() > 40);
        let solve_names = parse_part_names_from_solve(arch.get("SOLVE.RES").unwrap());
        assert_eq!(solve_names.len(), 149);

        // Sound
        let sx_idx = parse_sx_index(arch.tim2_sx());
        assert!(!sx_idx.is_empty(), "TIM2.SX index should be non-empty");
        assert!(load_raw_sfx(&arch, 3001).is_some(), "missing SX_3001.RAW");
    }

    #[test]
    fn test_sim_and_render_tlev1_to_5() {
        use super::gfx::render::render_world;
        use super::gfx::{Framebuffer, SCREEN_HEIGHT, SCREEN_WIDTH};
        use super::sim::SimWorld;
        use std::collections::HashMap;

        let arch = load_game_archive();
        let mut pars = HashMap::new();
        let mut anims = HashMap::new();
        let mut bmps = HashMap::new();
        for t in 0..149u16 {
            let pname = format!("PART{}.PAR", t);
            if let Some(d) = arch.get(&pname) {
                if let Ok(p) = ParAsset::from_bytes(d) {
                    pars.insert(t, p);
                }
            }
            let aname = format!("PART{}.ANM", t);
            if let Some(d) = arch.get(&aname) {
                if let Ok(a) = AnimAsset::from_bytes(d) {
                    for bn in &a.bitmap_names {
                        let key = bn.to_ascii_uppercase();
                        if !bmps.contains_key(&key) {
                            if let Some(bd) = arch.get(&key) {
                                if let Ok(b) = BitmapAsset::from_bytes(bd) {
                                    bmps.insert(key, b);
                                }
                            }
                        }
                    }
                    anims.insert(t, a);
                }
            }
        }

        let pal = Palette::from_bytes(arch.get("TIM.PAL").unwrap()).unwrap();
        let mut world = SimWorld::new(&pars);
        let mut fb = Framebuffer::new();
        fb.palette = pal;

        for n in 1..=5 {
            let lname = format!("TLEV{}.LEV", n);
            let lev = LevelData::from_bytes(arch.get(&lname).unwrap()).unwrap();
            world.load_level(&lev, &anims, true);
            assert!(!world.parts.is_empty(), "{} has no parts", lname);

            let initial_pos: Vec<(i32, i32)> = world
                .dynamic_ids
                .iter()
                .filter_map(|&id| world.part(id).map(|p| p.pos))
                .collect();

            // Render initial frame.
            fb.clear(0);
            render_world(&mut fb, &world, &anims, &bmps, 0, 0, None, false, true);
            let nonzero_px = fb.pixels.iter().filter(|&&c| c != 0).count();
            assert!(nonzero_px > 100, "{} rendered blank frame", lname);

            // Step simulation for 60 ticks.
            world.begin_run();
            for _ in 0..60 {
                world.step();
            }
            let after_pos: Vec<(i32, i32)> = world
                .dynamic_ids
                .iter()
                .filter_map(|&id| world.part(id).map(|p| p.pos))
                .collect();
            assert_eq!(initial_pos.len(), after_pos.len());
            if !initial_pos.is_empty() && n == 1 {
                assert_ne!(initial_pos, after_pos, "TLEV1 dynamic parts should move under gravity");
            }
            world.end_run();

            // Verify Stop restores initial positions identically.
            let restored_pos: Vec<(i32, i32)> = world
                .dynamic_ids
                .iter()
                .filter_map(|&id| world.part(id).map(|p| p.pos))
                .collect();
            assert_eq!(initial_pos, restored_pos, "{} stop should restore positions", lname);
        }
        let mut rgba = vec![0u8; SCREEN_WIDTH * SCREEN_HEIGHT * 4];
        fb.write_rgba(&mut rgba);
        assert_eq!(rgba[3], 255);
    }

    #[test]
    fn test_engine_screens_and_flow() {
        use super::game::{KeyAction, ScreenMode, Tim2Engine};
        use super::gfx::{SCREEN_HEIGHT, SCREEN_WIDTH};

        let arch = load_game_archive();
        let mut engine = Tim2Engine::new(arch).expect("create engine");
        let mut rgba = vec![0u8; SCREEN_WIDTH * SCREEN_HEIGHT * 4];

        // IntroSierra -> IntroTitle -> MainMenu
        assert_eq!(engine.mode, ScreenMode::IntroSierra);
        engine.render(&mut rgba);
        assert!(rgba.chunks_exact(4).any(|px| px[0] > 0 || px[1] > 0 || px[2] > 0));

        engine.on_key(KeyAction::Space);
        assert_eq!(engine.mode, ScreenMode::IntroTitle);
        engine.render(&mut rgba);

        engine.on_key(KeyAction::Space);
        assert_eq!(engine.mode, ScreenMode::MainMenu);
        engine.render(&mut rgba);
        assert!(rgba.chunks_exact(4).filter(|px| px[0] > 0 || px[1] > 0 || px[2] > 0).count() > 50_000);

        // Guided Tour (`16013` matches `src/menu.c:214`)
        engine.on_mouse_down(120, 240, false); // button 16013
        engine.on_mouse_up(120, 240);
        assert_eq!(engine.mode, ScreenMode::GuidedTour);
        engine.render(&mut rgba);

        // Load puzzle #1 (TLEV1)
        engine.load_puzzle(0, true).expect("load TLEV1");
        assert_eq!(engine.mode, ScreenMode::Playfield);
        engine.render(&mut rgba);

        // Run & stop
        engine.on_key(KeyAction::Space);
        assert!(engine.world.running);
        for _ in 0..20 {
            engine.tick();
        }
        engine.render(&mut rgba);
        engine.on_key(KeyAction::Space);
        assert!(!engine.world.running);

        // Hints & Gravity overlay render cleanly
        engine.on_key(KeyAction::Hint);
        assert!(engine.show_hints);
        engine.show_gravity = true;
        engine.render(&mut rgba);

        // Progress save/load roundtrip
        engine.solved[0] = true;
        let saved = engine.export_progress();
        engine.solved[0] = false;
        engine.import_progress(&saved);
        assert!(engine.solved[0]);
    }

    #[test]
    fn test_sound_effects_ids_and_dedup() {
        use super::game::{KeyAction, Tim2Engine};
        use super::gfx::framebuffer::SoundEvent;

        let arch = load_game_archive();
        let mut engine = Tim2Engine::new(arch).expect("create engine");

        // PART4.ANM (balloon) contains ANIM_PLAY 3004.
        let part4 = engine.assets.part_anims.get(&4).expect("PART4.ANM");
        let has_3004 = (0..part4.count()).any(|i| part4.frame_sounds(i).contains(&3004));
        assert!(has_3004, "PART4.ANM should emit 3004");

        // Starting TLEV1 and bouncing balls must NOT trigger balloon pop (3004) or YeeeHaa (3001).
        engine.load_puzzle(0, true).expect("load TLEV1");
        engine.on_key(KeyAction::Space);
        let start_sfx = engine.drain_sounds();
        assert!(
            start_sfx.iter().any(|e| matches!(e, SoundEvent::PlaySfx(3611))),
            "GO! should play UI click 3611, got {:?}",
            start_sfx
        );
        for _ in 0..80 {
            engine.tick();
            for ev in engine.drain_sounds() {
                if let SoundEvent::PlaySfx(id) = ev {
                    assert_ne!(id, 3004, "TLEV1 ball bounce must not trigger balloon pop 3004");
                    assert_ne!(id, 3001, "TLEV1 must not trigger 3001");
                }
            }
        }
    }

    #[test]
    fn test_language_override_loads() {
        let mut arch = load_game_archive();
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let fr = std::fs::read(root.join("game/FRENCH.DAT")).expect("read FRENCH.DAT");
        arch.set_language_data("FRENCH.DAT", fr).expect("set french");
        let sys = arch.get("SYSTEM.RES").unwrap();
        assert!(sys.starts_with(b"Fran"), "expected French SYSTEM.RES, got {:?}", &sys[..20.min(sys.len())]);
    }

    #[test]
    fn test_preplaced_parts_are_locked_and_bin_parts_movable() {
        use super::game::engine::{FIELD_LEFT, FIELD_TOP};
        use super::game::{KeyAction, Tim2Engine};

        let arch = load_game_archive();
        let mut engine = Tim2Engine::new(arch).expect("create engine");

        for n in 0..10 {
            engine.load_puzzle(n, true).expect("load puzzle");
            assert!(!engine.world.parts.is_empty());
            for p in &engine.world.parts {
                assert!(
                    (p.flags & 0x8000) != 0,
                    "puzzle {} pre-placed part id={} type={} must be locked (0x8000)",
                    n + 1,
                    p.id,
                    p.part_type
                );
            }
        }

        // Load TLEV1 and try clicking & dragging a pre-placed part.
        engine.load_puzzle(0, true).expect("load TLEV1");
        let target = engine
            .world
            .parts
            .iter()
            .find(|p| !matches!(p.part_type, 8 | 10 | 76) && (p.flags3 & 0x4000) == 0)
            .cloned()
            .expect("TLEV1 has a pre-placed part");
        let orig_pos = target.pos;
        let sx = FIELD_LEFT + target.pos.0 + target.size.0 / 2;
        let sy = FIELD_TOP + target.pos.1 + target.size.1 / 2;
        engine.on_mouse_down(sx, sy, false);
        assert!(engine.selected.is_none(), "clicking locked part must NOT select it");
        engine.on_mouse_move(sx + 60, sy + 40);
        engine.on_mouse_up(sx + 60, sy + 40);
        assert_eq!(
            engine.world.part(target.id).unwrap().pos,
            orig_pos,
            "locked pre-placed part must NOT move when dragged"
        );

        // Spawn a part from the bin and verify it IS unlocked and movable/deletable.
        if !engine.world.bin_slots.is_empty() {
            let pid = engine
                .world
                .spawn_part_from_bin(0, 200, 120, &engine.assets.part_anims)
                .expect("spawn from bin");
            let flags = engine.world.part(pid).unwrap().flags;
            assert_eq!(flags & 0x8000, 0, "bin-placed part must be unlocked");
            let bx = FIELD_LEFT + 200 + 8;
            let by = FIELD_TOP + 120 + 8;
            engine.on_mouse_down(bx, by, false);
            assert_eq!(engine.selected, Some(pid), "clicking unlocked part must select it");
            engine.on_mouse_move(bx + 40, by + 20);
            engine.on_mouse_up(bx + 40, by + 20);
            assert_ne!(
                engine.world.part(pid).unwrap().pos,
                (200, 120),
                "unlocked bin part should move when dragged"
            );
            engine.on_key(KeyAction::Delete);
            assert!(engine.world.part(pid).is_none(), "Delete should return unlocked part to bin");
        }
    }

    #[test]
    fn test_mouse_motor_and_core_mechanics() {
        use super::game::Tim2Engine;
        use super::sim::belts_ropes::{attach_socket, connect_belt, connect_rope};

        let arch = load_game_archive();
        let mut engine = Tim2Engine::new(arch).expect("create engine");
        engine.start_workshop();

        // 1. Mouse Motor (6) woken by falling Bowling Ball (0) drives Conveyor (5) & Gear (14) via Belt (8).
        let cage = engine.world.spawn_created_part(6, 200, 200, Some(true));
        engine.world.reset_part(cage, &engine.assets.part_anims);
        let conv = engine.world.spawn_created_part(5, 320, 200, Some(true));
        engine.world.reset_part(conv, &engine.assets.part_anims);
        let belt = connect_belt(&mut engine.world, cage, conv).expect("connect belt");
        assert_eq!(engine.world.part(belt).unwrap().part_type, 8);
        let ball = engine.world.spawn_created_part(0, 208, 120, Some(false));
        engine.world.reset_part(ball, &engine.assets.part_anims);

        engine.world.begin_run();
        let mut mouse_ran = false;
        let mut conv_moved = false;
        let mut mouse_animated = false;
        for _ in 0..45 {
            engine.world.step();
            if let Some(c) = engine.world.part(cage) {
                if c.state != 0 { mouse_ran = true; }
                if c.frame > 0 { mouse_animated = true; }
            }
            if let Some(cv) = engine.world.part(conv) {
                if cv.state != 0 { conv_moved = true; }
            }
        }
        engine.world.end_run();
        assert!(mouse_ran, "Mouse Motor (6) must activate when bumped by a falling ball");
        assert!(mouse_animated, "Mouse Motor (6) must animate running frames when active");
        assert!(conv_moved, "Belt-connected Conveyor (5) must be driven by Mouse Motor (6)");

        // 2. Curie Cat (12) wakes nearby Mouse Motor (6).
        engine.start_workshop();
        let cage2 = engine.world.spawn_created_part(6, 200, 200, Some(true));
        engine.world.reset_part(cage2, &engine.assets.part_anims);
        let cat = engine.world.spawn_created_part(12, 208, 200, Some(false));
        engine.world.reset_part(cat, &engine.assets.part_anims);
        engine.world.begin_run();
        for _ in 0..5 {
            engine.world.step();
        }
        assert_ne!(engine.world.part(cage2).unwrap().state, 0, "Curie Cat (12) should wake nearby Mouse Motor (6)");
        engine.world.end_run();

        // 3. Springboard (39) launches falling ball upward.
        engine.start_workshop();
        let spring = engine.world.spawn_created_part(39, 200, 200, Some(true));
        engine.world.reset_part(spring, &engine.assets.part_anims);
        let sball = engine.world.spawn_created_part(9, 210, 150, Some(false));
        engine.world.reset_part(sball, &engine.assets.part_anims);
        engine.world.begin_run();
        let mut boosted = false;
        for _ in 0..40 {
            engine.world.step();
            if engine.world.part(sball).unwrap().vel.1 < -0x800 {
                boosted = true;
            }
        }
        engine.world.end_run();
        assert!(boosted, "Springboard (39) must launch ball strongly upward");

        // 4. Outlet (120) auto-plugs Fan (24) and spins Pinwheel (40).
        engine.start_workshop();
        let outlet = engine.world.spawn_created_part(120, 100, 200, Some(true));
        engine.world.reset_part(outlet, &engine.assets.part_anims);
        let fan = engine.world.spawn_created_part(24, 104, 200, Some(true));
        engine.world.reset_part(fan, &engine.assets.part_anims);
        if let Some(fp) = engine.world.part_mut(fan) {
            fp.flags2 |= 0x10; // blow right
        }
        attach_socket(&mut engine.world, fan);
        assert_eq!(engine.world.part(outlet).unwrap().links[4], Some(fan), "Fan should auto-plug into outlet");
        let pin = engine.world.spawn_created_part(40, 220, 200, Some(true));
        engine.world.reset_part(pin, &engine.assets.part_anims);
        engine.world.begin_run();
        for _ in 0..10 {
            engine.world.step();
        }
        assert_ne!(engine.world.part(pin).unwrap().state, 0, "Powered Fan (24) must spin Pinwheel (40)");
        engine.world.end_run();

        // 5. Candle (138) lights Dynamite (19) -> Explosion (41) destroys Brick Wall (1).
        engine.start_workshop();
        let candle = engine.world.spawn_created_part(138, 200, 200, Some(true));
        if let Some(c) = engine.world.part_mut(candle) { c.state = 1; }
        let dyn_p = engine.world.spawn_created_part(19, 212, 200, Some(true));
        engine.world.reset_part(dyn_p, &engine.assets.part_anims);
        let wall = engine.world.spawn_created_part(1, 228, 200, Some(true));
        engine.world.begin_run();
        for _ in 0..50 {
            engine.world.step();
        }
        assert_ne!(
            engine.world.part(wall).unwrap().flags2 & 0x2000,
            0,
            "Dynamite explosion should destroy adjacent Brick Wall (1)"
        );
        engine.world.end_run();

        // 6. Hedge Trimmers (37) cuts Rope (10), and Balloon (4) pops on Tack (53).
        engine.start_workshop();
        let cleat = engine.world.spawn_created_part(23, 200, 100, Some(true));
        engine.world.reset_part(cleat, &engine.assets.part_anims);
        let bucket = engine.world.spawn_created_part(17, 200, 180, Some(false));
        engine.world.reset_part(bucket, &engine.assets.part_anims);
        let rope = connect_rope(&mut engine.world, 10, cleat, 0, &[], bucket, 0).expect("connect rope");
        let trim = engine.world.spawn_created_part(37, 195, 130, Some(true));
        if let Some(tp) = engine.world.part_mut(trim) { tp.state = 1; }
        let balloon = engine.world.spawn_created_part(4, 340, 200, Some(false));
        let tack = engine.world.spawn_created_part(53, 340, 180, Some(true));
        engine.world.begin_run();
        for _ in 0..30 {
            engine.world.step();
        }
        assert_ne!(engine.world.part(rope).unwrap().flags2 & 0x2000, 0, "Hedge Trimmers (37) should cut Rope (10)");
        let _ = tack;
        assert_ne!(engine.world.part(balloon).unwrap().flags2 & 0x2000, 0, "Balloon (4) should pop on Thumb Tack (53)");
        engine.world.end_run();

        // 7. Red Laser (91) reflects off Mirror (94) and powers red Plug (96).
        engine.start_workshop();
        let laser = engine.world.spawn_created_part(91, 100, 100, Some(true));
        if let Some(lp) = engine.world.part_mut(laser) { lp.state = 1; lp.saved_frame = 0; lp.frame = 0; }
        let plug = engine.world.spawn_created_part(96, 260, 100, Some(true));
        if let Some(pp) = engine.world.part_mut(plug) { pp.frame = 1; } // red = 1
        engine.world.begin_run();
        for _ in 0..5 {
            engine.world.step();
        }
        assert_ne!(engine.world.part(plug).unwrap().state, 0, "Red Laser (91) should power red Plug (96)");
        engine.world.end_run();
    }

    #[test]
    fn test_icons_handles_resizing_belts_flips_and_carry() {
        use super::game::{KeyAction, Tim2Engine};
        use super::sim::belts_ropes::{connect_belt, connect_rope};
        use super::sim::world::ResizeEdge;

        let arch = load_game_archive();
        let mut engine = Tim2Engine::new(arch).expect("create engine");

        // 1. Original Parts Bin icons (`ICONS1..10.BMP`), `HANDLES.ANM`, `INFO.RES`, `PROGPART.RES`.
        assert_eq!(engine.assets.icon_banks.len(), 10, "expected all 10 ICONS*.BMP sheets");
        for ty in [0u16, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 14, 17, 21, 24, 39, 76, 97, 136] {
            let icon = engine.assets.part_icon(ty).unwrap_or_else(|| panic!("missing icon for type {}", ty));
            assert!(icon.width > 0 && icon.height > 0, "empty icon for type {}", ty);
        }
        assert!(engine.assets.ui_anims.contains_key("HANDLES.ANM"), "HANDLES.ANM must be loaded");
        assert!(engine.assets.part_info.len() >= 149, "INFO.RES must have >=149 entries");
        assert!(engine.assets.prog_choices.contains_key(&4), "PROGPART.RES must contain balloon choices");

        // 2. Full Wall / Incline / Conveyor / Pipe edge-anchored resizing & overlap rejection.
        engine.start_workshop();
        let wall = engine.world.spawn_created_part(1, 104, 104, Some(true));
        if let Some(w) = engine.world.part_mut(wall) {
            w.size = (32, 16);
            w.default_size = (32, 16);
        }
        engine.world.reset_part(wall, &engine.assets.part_anims);
        assert!(engine.world.resize_part_to_edge(wall, ResizeEdge::Right, 104 + 80, &engine.assets.part_anims));
        assert_eq!(engine.world.part(wall).unwrap().size, (80, 16), "brick wall horizontal resize must keep h=16");
        assert!(engine.world.resize_part_to_edge(wall, ResizeEdge::Bottom, 104 + 64, &engine.assets.part_anims));
        assert_eq!(engine.world.part(wall).unwrap().size.0, 16, "brick wall vertical resize must snap w=16");
        assert!(engine.world.part(wall).unwrap().size.1 >= 48, "brick wall height must grow");

        // Overlap rejection prevents resizing through another part.
        let blocker = engine.world.spawn_created_part(1, 184, 104, Some(true));
        if let Some(b) = engine.world.part_mut(blocker) {
            b.size = (32, 16);
            b.default_size = (32, 16);
        }
        let wall2 = engine.world.spawn_created_part(1, 104, 104, Some(true));
        if let Some(w) = engine.world.part_mut(wall2) {
            w.size = (32, 16);
            w.default_size = (32, 16);
        }
        let _ = engine.world.resize_part_to_edge(wall2, ResizeEdge::Right, 260, &engine.assets.part_anims);
        let w2 = engine.world.part(wall2).unwrap();
        assert!(w2.pos.0 + w2.size.0 <= 188, "resize must stop before overlapping blocker");

        // Incline (`2`): square 16..64 with frame 0..3.
        let inc = engine.world.spawn_created_part(2, 200, 200, Some(true));
        if let Some(i) = engine.world.part_mut(inc) { i.size = (32, 32); i.default_size = (32, 32); }
        engine.world.reset_part(inc, &engine.assets.part_anims);
        assert!(engine.world.resize_part_to_edge(inc, ResizeEdge::Right, 200 + 64, &engine.assets.part_anims));
        assert_eq!(engine.world.part(inc).unwrap().size, (64, 64));
        assert_eq!(engine.world.part(inc).unwrap().frame, 3);

        // Conveyor Belt (`5`): 32..96 updates frame = idx*5 and hub.
        let conv = engine.world.spawn_created_part(5, 200, 300, Some(true));
        if let Some(c) = engine.world.part_mut(conv) { c.size = (48, 16); c.default_size = (48, 16); }
        engine.world.reset_part(conv, &engine.assets.part_anims);
        assert_eq!(engine.world.part(conv).unwrap().frame, 5);
        assert!(engine.world.resize_part_to_edge(conv, ResizeEdge::Right, 200 + 96, &engine.assets.part_anims));
        assert_eq!(engine.world.part(conv).unwrap().size.0, 96);
        assert_eq!(engine.world.part(conv).unwrap().frame, 20);
        assert_eq!(engine.world.part(conv).unwrap().hub, (47, 9));

        // Large Pipe (`97`): keeps 38px cross-section.
        let pipe = engine.world.spawn_created_part(97, 300, 104, Some(true));
        if let Some(p) = engine.world.part_mut(pipe) { p.size = (48, 38); p.default_size = (48, 38); }
        assert!(engine.world.resize_part_to_edge(pipe, ResizeEdge::Right, 300 + 96, &engine.assets.part_anims));
        assert_eq!(engine.world.part(pipe).unwrap().size, (96, 38));

        // 3. Full Motor -> Belt -> Meshed Gears -> Belt -> Conveyor chain (`src/gears.c` + `type5.c`).
        engine.start_workshop();
        let cage = engine.world.spawn_created_part(6, 100, 200, Some(true));
        engine.world.reset_part(cage, &engine.assets.part_anims);
        let g1 = engine.world.spawn_created_part(14, 180, 200, Some(true));
        engine.world.reset_part(g1, &engine.assets.part_anims);
        let g2 = engine.world.spawn_created_part(14, 212, 200, Some(true));
        engine.world.reset_part(g2, &engine.assets.part_anims);
        let conv2 = engine.world.spawn_created_part(5, 300, 200, Some(true));
        if let Some(c) = engine.world.part_mut(conv2) { c.size = (48, 16); c.default_size = (48, 16); }
        engine.world.reset_part(conv2, &engine.assets.part_anims);
        crate::sim::behaviors::reset_all_links(&mut engine.world);
        assert_eq!(engine.world.part(g1).unwrap().links[1], Some(g2), "gears 32px apart must mesh");
        assert!(connect_belt(&mut engine.world, cage, g1).is_some(), "belt cage->g1");
        assert!(connect_belt(&mut engine.world, g2, conv2).is_some(), "belt g2->conveyor");
        let ball = engine.world.spawn_created_part(0, 108, 130, Some(false));
        engine.world.reset_part(ball, &engine.assets.part_anims);

        engine.world.begin_run();
        let mut g1_spun = false;
        let mut g2_opp = false;
        let mut conv_animated = false;
        for _ in 0..50 {
            engine.world.step();
            let s1 = engine.world.part(g1).unwrap().span_b[0];
            let s2 = engine.world.part(g2).unwrap().span_b[0];
            if s1 != 0 { g1_spun = true; }
            if s1 != 0 && s2 == -s1 { g2_opp = true; }
            if engine.world.part(conv2).unwrap().frame != engine.world.part(conv2).unwrap().saved_frame {
                conv_animated = true;
            }
        }
        engine.world.end_run();
        assert!(g1_spun, "Gear 1 must spin via belt from Mouse Motor");
        assert!(g2_opp, "Meshed Gear 2 must spin opposite to Gear 1");
        assert!(conv_animated, "Conveyor Belt must animate when driven through meshed gear chain");

        // 4. Multi-orientation flip callbacks (`18`, `21`, `47`, `53`, `57`, `91`, `94`, `3`).
        engine.start_workshop();
        let cannon = engine.world.spawn_created_part(18, 100, 100, Some(true));
        let f0 = engine.world.part(cannon).unwrap().frame;
        engine.world.flip_part(cannon, 15, &engine.assets.part_anims);
        assert_ne!(engine.world.part(cannon).unwrap().frame, f0, "Cannon must rotate on flip(15)");

        let mirror = engine.world.spawn_created_part(94, 150, 100, Some(true));
        engine.world.flip_part(mirror, 15, &engine.assets.part_anims);
        assert_eq!(engine.world.part(mirror).unwrap().frame, 1, "Mirror rotates 0->1");

        let sw = engine.world.spawn_created_part(21, 200, 100, Some(true));
        engine.world.flip_part(sw, 1, &engine.assets.part_anims);
        assert_eq!(engine.world.part(sw).unwrap().frame, 4, "Switch flips 0->4");

        let tt = engine.world.spawn_created_part(3, 250, 100, Some(true));
        if let Some(t) = engine.world.part_mut(tt) { t.frame = 0; t.saved_frame = 0; }
        engine.world.flip_part(tt, 1, &engine.assets.part_anims);
        assert_eq!(engine.world.part(tt).unwrap().frame, 2, "Teeter-totter mirrors 0->2");

        // 5. Bucket container carry (`src/carry.c`): ball inside Bucket (17) moves with bucket.
        engine.start_workshop();
        let bucket = engine.world.spawn_created_part(17, 200, 200, Some(false));
        engine.world.reset_part(bucket, &engine.assets.part_anims);
        let cleat = engine.world.spawn_created_part(23, 200, 120, Some(true));
        let _ = connect_rope(&mut engine.world, 10, cleat, 0, &[], bucket, 0);
        let inside_ball = engine.world.spawn_created_part(44, 210, 208, Some(false));
        engine.world.reset_part(inside_ball, &engine.assets.part_anims);
        engine.world.begin_run();
        for _ in 0..8 {
            engine.world.step();
        }
        let by = engine.world.part(bucket).unwrap().pos.1;
        let iy = engine.world.part(inside_ball).unwrap().pos.1;
        assert!((iy - by).abs() < 40, "Ball inside bucket should ride with it (by={}, iy={})", by, iy);
        engine.world.end_run();

        // 6. Keyboard grow/shrink works on selected unlocked wall.
        engine.start_workshop();
        let kw = engine.world.spawn_created_part(1, 104, 104, Some(true));
        if let Some(w) = engine.world.part_mut(kw) { w.size = (32, 16); w.default_size = (32, 16); }
        engine.selected = Some(kw);
        engine.on_key(KeyAction::Grow);
        assert_eq!(engine.world.part(kw).unwrap().size.0, 48, "KeyAction::Grow should widen wall by 16px");
        engine.on_key(KeyAction::Shrink);
        assert_eq!(engine.world.part(kw).unwrap().size.0, 32, "KeyAction::Shrink should narrow wall by 16px");
    }

    #[test]
    fn test_gravity_decrease_increase_and_puzzle_lock() {
        use super::game::Tim2Engine;
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        // In normal puzzle mode: Gravity and Air Density must be read-only (`src/gravity.c:98-105`),
        // while background color (`player_color`) remains editable.
        engine.load_puzzle(0, true).expect("load TLEV1");
        let g0 = engine.world.gravity;
        let a0 = engine.world.air_density;
        let c0 = engine.world.player_color;
        engine.show_gravity = true;
        // Click Gravity [-] (x=356, y=162) and [+] (x=396, y=162).
        engine.on_mouse_down(356, 162, false);
        assert_eq!(engine.world.gravity, g0, "gravity must stay locked in puzzle mode (-)");
        engine.on_mouse_down(396, 162, false);
        assert_eq!(engine.world.gravity, g0, "gravity must stay locked in puzzle mode (+)");
        // Click Air [-] and [+].
        engine.on_mouse_down(356, 202, false);
        assert_eq!(engine.world.air_density, a0, "air density must stay locked in puzzle mode (-)");
        engine.on_mouse_down(396, 202, false);
        assert_eq!(engine.world.air_density, a0, "air density must stay locked in puzzle mode (+)");
        // Background color [+] changes player_color even in puzzle mode.
        engine.on_mouse_down(396, 242, false);
        assert_ne!(engine.world.player_color, c0, "background color must change in puzzle mode");

        // In Workshop mode: Gravity & Air Density both decrease AND increase cleanly!
        engine.start_workshop();
        engine.show_gravity = true;
        let wg0 = engine.world.gravity;
        let wa0 = engine.world.air_density;
        engine.on_mouse_down(356, 162, false); // Gravity [-]
        assert!(engine.world.gravity < wg0, "workshop gravity [-] must decrease");
        let wg_down = engine.world.gravity;
        engine.on_mouse_down(396, 162, false); // Gravity [+]
        assert!(engine.world.gravity > wg_down, "workshop gravity [+] must increase");
        engine.on_mouse_down(356, 202, false); // Air [-]
        assert!(engine.world.air_density < wa0, "workshop air [-] must decrease");
        let wa_down = engine.world.air_density;
        engine.on_mouse_down(396, 202, false); // Air [+]
        assert!(engine.world.air_density > wa_down, "workshop air [+] must increase");
    }

    #[test]
    fn test_scenery_layer_picker_and_zorder() {
        use super::game::Tim2Engine;
        use super::sim::world::ResizeEdge;
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        engine.start_workshop();
        assert!(!engine.world.pick_background);
        assert!(engine.world.bin_slots.iter().any(|s| s.part_type == 0));

        // Toggle into scenery picker (`pick_background == true`).
        engine.world.toggle_background_picker();
        assert!(engine.world.pick_background);
        assert!(engine.world.bin_slots.iter().any(|s| s.part_type == 127));
        assert!(engine.world.bin_slots.iter().any(|s| s.part_type == 121));
        assert!(engine.world.bin_slots.iter().all(|s| s.part_type >= 110));

        // Place Color Block (127) and Tiled Backdrop (121) — both resize 2D independently without overlap errors.
        let blk = engine.world.spawn_created_part(127, 100, 100, Some(true));
        if let Some(p) = engine.world.part_mut(blk) { p.size = (48, 48); p.default_size = (48, 48); p.span_a[0] = 5; }
        let vine = engine.world.spawn_created_part(121, 110, 110, Some(true));
        if let Some(p) = engine.world.part_mut(vine) { p.size = (64, 64); p.default_size = (64, 64); }
        assert!(!engine.world.check_overlap(blk), "scenery parts must never trigger overlap");
        assert!(engine.world.resize_part_to_edge(blk, ResizeEdge::Right, 100 + 128, &engine.assets.part_anims));
        assert!(engine.world.resize_part_to_edge(blk, ResizeEdge::Bottom, 100 + 96, &engine.assets.part_anims));
        assert_eq!(engine.world.part(blk).unwrap().size.0, 128, "2D color block keeps width on Y resize");
        assert!(engine.world.part(blk).unwrap().size.1 >= 80, "2D color block grows height");

        // Z-order bring forward / send backward.
        engine.world.bring_part_forward(blk);
        assert_eq!(engine.world.static_ids.last().copied(), Some(blk));
        engine.world.send_part_backward(blk);
        assert_eq!(engine.world.static_ids.first().copied(), Some(blk));

        // Hit-test respects foreground vs background layer filter.
        assert_eq!(engine.world.hit_test(115, 115), Some(vine));
        engine.world.toggle_background_picker();
        assert_eq!(engine.world.hit_test(115, 115), None, "FG mode must ignore BG scenery");
    }

    #[test]
    fn test_lev_binary_roundtrip() {
        use super::game::Tim2Engine;
        use super::res::level::LevelData;
        use super::sim::part::{Goal, Hint};
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        // 1. Built-in levels roundtrip byte-identically in structure.
        for fname in ["TLEV1.LEV", "TLEV3.LEV"] {
            let orig = engine.assets.load_level(fname).expect("load built-in level");
            let bytes = orig.to_bytes();
            let reparsed = LevelData::from_bytes(&bytes).expect("reparse exported .LEV");
            assert_eq!(reparsed.static_parts.len(), orig.static_parts.len(), "static count for {}", fname);
            assert_eq!(reparsed.bin_parts.len(), orig.bin_parts.len(), "bin count for {}", fname);
            assert_eq!(reparsed.gravity, orig.gravity, "gravity for {}", fname);
            assert_eq!(reparsed.air_density, orig.air_density, "air_density for {}", fname);
            assert_eq!(reparsed.player_color, orig.player_color, "player_color for {}", fname);
            assert_eq!(reparsed.goals_enabled, orig.goals_enabled, "goals_enabled for {}", fname);
        }

        // 2. Custom Workshop level export -> save -> reload roundtrip.
        engine.start_workshop();
        engine.world.name = "Test Machine".into();
        engine.world.goal_text = "Put the ball in the basket".into();
        engine.world.gravity = 320;
        engine.world.air_density = 40;
        engine.world.player_color = 9;
        let ball = engine.world.spawn_created_part(44, 120, 100, Some(false));
        let wall = engine.world.spawn_created_part(1, 104, 200, Some(true));
        engine.world.toggle_part_lock(wall);
        engine.world.hints.push(Hint { x: 100, y: 80, direction: 0, text: "Drop here".into() });
        engine.world.goals.push(Goal { part_id: Some(ball), part_type: 44, first: 0, last: 0, count: 0, x: 100, y: 150, w: 80, h: 64 });
        engine.world.goals_enabled = 1;

        let saved_name = engine.save_current_to_custom("mytest", "Test Machine");
        assert_eq!(saved_name, "MYTEST.LEV");
        let serialized = engine.export_custom_levels();
        engine.custom_levels.clear();
        engine.import_custom_levels(&serialized);
        assert_eq!(engine.custom_levels.len(), 1);
        let loaded = LevelData::from_bytes(&engine.custom_levels[0].bytes).expect("decode custom lev");
        assert_eq!(loaded.name, "Test Machine");
        assert_eq!(loaded.gravity, 320);
        assert_eq!(loaded.air_density, 40);
        assert_eq!(loaded.player_color, 9);
        assert_eq!(loaded.static_parts.len(), 1);
        assert_ne!(loaded.static_parts[0].flags3 & 0x0040, 0, "locked wall must keep lock bit");
        assert_eq!(loaded.bin_parts.len(), 1);
        assert_eq!(loaded.hints[0].text, "Drop here");
        assert_eq!(loaded.goals_enabled, 1);
    }

    #[test]
    fn test_edit_test_puzzle_roundtrip() {
        use super::game::Tim2Engine;
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        engine.start_workshop();
        let locked_wall = engine.world.spawn_created_part(1, 104, 200, Some(true));
        let _free_ball = engine.world.spawn_created_part(44, 120, 80, Some(false));
        engine.world.toggle_part_lock(locked_wall);
        assert!(engine.is_editing_mode());

        // Enter TEST mode (`mode == 8`): unlocked ball moves into bin; locked wall stays fixed.
        engine.toggle_test_puzzle();
        assert!(engine.test_snapshot.is_some());
        assert!(!engine.world.workshop_mode);
        assert_eq!(engine.world.bin_slots.iter().filter(|s| s.part_type == 44).count(), 1);
        assert!(engine.world.parts.iter().any(|p| p.part_type == 1 && (p.flags & 0x8000) != 0));

        // Return to EDIT mode: restores full editable level with both parts on the field.
        engine.toggle_test_puzzle();
        assert!(engine.test_snapshot.is_none());
        assert!(engine.world.workshop_mode);
        assert_eq!(engine.world.parts.len(), 2);
        assert!(engine.world.parts.iter().all(|p| (p.flags & 0x8000) == 0));
    }

    #[test]
    fn test_head2hed_turn_rules_and_scoring() {
        use super::game::{H2hRoundModal, Tim2Engine};
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        engine.open_h2h_setup();
        engine.h2h.name_a = "Alice".into();
        engine.h2h.name_b = "Bob".into();
        engine.h2h.match_length = 3; // majority = 2
        engine.h2h.time_a_secs = 10;
        engine.h2h.time_b_secs = 10;
        engine.start_h2h_match();
        assert!(engine.h2h.active);
        assert_eq!(engine.h2h.current_player, 0);
        assert!(engine.h2h.can_pick_from_bin());

        // Turn quota: 1 bin pick + 1 edit per turn.
        engine.h2h.record_bin_pick(100);
        assert!(!engine.h2h.can_pick_from_bin());
        assert!(engine.h2h.can_edit_part(100));
        assert!(engine.h2h.can_edit_part(200));
        engine.h2h.record_edit_part(200);
        assert!(engine.h2h.can_edit_part(200));
        assert!(!engine.h2h.can_edit_part(300));

        // Timer expiry switches turn to Player 2 and resets quotas.
        for _ in 0..(10 * 24 + 1) {
            engine.tick();
        }
        assert_eq!(engine.h2h.current_player, 1);
        assert!(engine.h2h.can_pick_from_bin());
        assert!(engine.h2h.can_edit_part(300));

        // Scoring to majority ends the match.
        engine.h2h.current_player = 0;
        assert_eq!(engine.h2h.on_round_won(), H2hRoundModal::RoundWon { winner: 0 });
        assert_eq!(engine.h2h.score_a, 1);
        assert_eq!(engine.h2h.on_round_won(), H2hRoundModal::MatchWon { winner: 0 });
        assert_eq!(engine.h2h.score_a, 2);
    }

    #[test]
    fn test_guided_tour_and_professor_assets() {
        use super::game::{ScreenMode, Tim2Engine};
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        assert!(engine.assets.interfaces.contains_key("TOUR.ITF"), "TOUR.ITF loaded");
        assert!(engine.assets.interfaces.contains_key("HEDTOHED.ITF"), "HEDTOHED.ITF loaded");
        assert!(!engine.assets.profesor_lines.is_empty(), "PROFESOR.RES loaded");
        assert!(
            engine.assets.ui_anims.contains_key("PROFESOR.ANM")
                || engine.assets.bitmaps.contains_key("PROFESR1.BMP"),
            "Professor Tim artwork loaded"
        );

        let mut rgba = vec![0u8; 640 * 480 * 4];
        engine.open_tour_menu();
        assert_eq!(engine.mode, ScreenMode::GuidedTour);
        engine.render(&mut rgba);
        assert!(rgba.iter().any(|&b| b != 0), "tour menu rendered pixels");

        for tid in 1..=6 {
            engine.start_tour(tid);
            assert_eq!(engine.mode, ScreenMode::Playfield);
            engine.tick();
            engine.render(&mut rgba);
        }
        engine.exit_tour();
        assert_eq!(engine.mode, ScreenMode::GuidedTour);

        engine.start_professor_walkthrough();
        assert!(engine.world.workshop_mode);
        assert!(engine.tour.is_some());
        engine.render(&mut rgba);
    }
}
