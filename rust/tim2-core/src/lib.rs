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

        // 5. Candle (138) lights Dynamite (19) -> Explosion (41) carves/destroys Brick Wall (1).
        engine.start_workshop();
        let candle = engine.world.spawn_created_part(138, 200, 200, Some(true));
        engine.world.reset_part(candle, &engine.assets.part_anims);
        if let Some(c) = engine.world.part_mut(candle) { c.state = 1; }
        let dyn_p = engine.world.spawn_created_part(19, 212, 198, Some(true));
        engine.world.reset_part(dyn_p, &engine.assets.part_anims);
        let wall = engine.world.spawn_created_part(1, 228, 200, Some(true));
        engine.world.begin_run();
        for _ in 0..50 {
            engine.world.step();
        }
        let wp = engine.world.part(wall).unwrap();
        assert!(
            (wp.flags2 & 0x2000) != 0 || wp.size.0 < 32,
            "Dynamite explosion should carve or destroy adjacent Brick Wall (1), flags2={:#x} size={:?}",
            wp.flags2,
            wp.size
        );
        engine.world.end_run();

        // 6. Hedge Trimmers (37) cuts Rope (10), and Balloon (4) pops on Tack (53).
        engine.start_workshop();
        let cleat = engine.world.spawn_created_part(23, 200, 100, Some(true));
        engine.world.reset_part(cleat, &engine.assets.part_anims);
        let bucket = engine.world.spawn_created_part(17, 200, 180, Some(false));
        engine.world.reset_part(bucket, &engine.assets.part_anims);
        let rope = connect_rope(&mut engine.world, 10, cleat, 0, &[], bucket, 0).expect("connect rope");
        let trim = engine.world.spawn_created_part(37, 175, 130, Some(true));
        engine.world.reset_part(trim, &engine.assets.part_anims);
        if let Some(tp) = engine.world.part_mut(trim) { tp.state = 1; }
        let balloon = engine.world.spawn_created_part(4, 340, 220, Some(false));
        engine.world.reset_part(balloon, &engine.assets.part_anims);
        let tack = engine.world.spawn_created_part(53, 340, 180, Some(true));
        let f53 = engine.world.anim_start(53, 8);
        if let Some(tp) = engine.world.part_mut(tack) {
            // Orient thumb tack pointing straight down (tag 8 = orientation 1).
            tp.frame = f53;
            tp.saved_frame = f53;
        }
        engine.world.reset_part(tack, &engine.assets.part_anims);
        engine.world.begin_run();
        for _ in 0..30 {
            engine.world.step();
        }
        let r_last = engine.world.part(rope).unwrap().ropes[0].as_ref().unwrap().last.unwrap();
        assert_eq!(engine.world.part(r_last).unwrap().part_type, 49, "Hedge Trimmers (37) should split Rope (10) into type 49 end");
        let _ = tack;
        assert_ne!(engine.world.part(balloon).unwrap().flags2 & 0x2000, 0, "Balloon (4) should pop on Thumb Tack (53)");
        engine.world.end_run();

        // 7. Red Laser (91) hits Red Plug (96) sensor directly (beam y=126, plug sensor y=14..18 -> plug y=110).
        engine.start_workshop();
        let laser = engine.world.spawn_created_part(91, 100, 100, Some(true));
        if let Some(lp) = engine.world.part_mut(laser) { lp.state = 1; lp.saved_frame = 0; lp.frame = 0; }
        engine.world.reset_part(laser, &engine.assets.part_anims);
        let plug = engine.world.spawn_created_part(96, 260, 110, Some(true));
        if let Some(pp) = engine.world.part_mut(plug) { pp.frame = 1; } // red = 1
        engine.world.reset_part(plug, &engine.assets.part_anims);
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

        // Incline (`2`): 16..64 wide, height 32, frame 0..3.
        let inc = engine.world.spawn_created_part(2, 200, 200, Some(true));
        if let Some(i) = engine.world.part_mut(inc) { i.size = (32, 32); i.default_size = (32, 32); }
        engine.world.reset_part(inc, &engine.assets.part_anims);
        assert!(engine.world.resize_part_to_edge(inc, ResizeEdge::Right, 200 + 64, &engine.assets.part_anims));
        assert_eq!(engine.world.part(inc).unwrap().size, (64, 32));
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

        let mirror = engine.world.spawn_created_part(94, 240, 100, Some(true));
        engine.world.flip_part(mirror, 15, &engine.assets.part_anims);
        assert_eq!(engine.world.part(mirror).unwrap().frame, 1, "Mirror rotates 0->1");

        let sw = engine.world.spawn_created_part(21, 300, 100, Some(true));
        engine.world.flip_part(sw, 1, &engine.assets.part_anims);
        assert_eq!(engine.world.part(sw).unwrap().frame, 4, "Switch flips 0->4");

        let tt = engine.world.spawn_created_part(3, 380, 100, Some(true));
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

    #[test]
    fn test_cd_audio_cue_musicbox_and_audio_banks() {
        use super::game::Tim2Engine;
        use super::res::audio_bank::{
            cd_track_for_sound_id, parse_cue_tracks, parse_voc_stream, read_score,
            read_sound_entry, CdAudioState,
        };
        use super::res::decompress::decode_lzh;

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        assert!(!engine.assets.music_tracks.is_empty(), "MUSIC.RES must load");
        assert!(!engine.assets.sound_names.is_empty(), "SOUND.RES must load");

        // Parse real unmodified game/cd/tim2.cue!
        let cue = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../game/cd/tim2.cue"),
        )
        .expect("read tim2.cue");
        let bin_len = std::fs::metadata(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../game/cd/tim2.bin"),
        )
        .expect("stat tim2.bin")
        .len();
        let spans = parse_cue_tracks(&cue, bin_len);
        assert_eq!(spans.len(), 21, "tim2.cue must yield 21 Red Book audio tracks (2..22)");
        assert_eq!(cd_track_for_sound_id(1001), Some(2));
        assert_eq!(cd_track_for_sound_id(1000), Some(20));

        // CdAudioState sequential & shuffle transitions.
        let mut cd = CdAudioState::default();
        assert!(cd.play(1001).is_some());
        let next = cd.on_track_ended();
        assert!(next.is_some(), "sequential mode advances track");
        cd.mode = 3;
        assert!(cd.on_track_ended().is_some(), "shuffle mode selects another track");

        // Music Box modal opens & renders without panicking.
        let mut rgba = vec![0u8; 640 * 480 * 4];
        engine.load_puzzle(0, true).expect("load puzzle");
        engine.open_music_box();
        assert!(engine.music_box.open);
        engine.render(&mut rgba);
        engine.set_master_volume(5);
        assert_eq!(engine.cd_audio.volume, 5);

        // SSM score & sound entry & VOC header parsing smoke checks.
        let mut entry_bytes = Vec::new();
        entry_bytes.extend_from_slice(&8u32.to_le_bytes()); // len = 4 header + 4 data
        entry_bytes.extend_from_slice(&42u16.to_le_bytes()); // id
        entry_bytes.push(5); // priority
        entry_bytes.push(1); // flags
        entry_bytes.extend_from_slice(&[1, 2, 3, 4]);
        let (ent, _) = read_sound_entry(&entry_bytes, 0).expect("parse sound entry");
        assert_eq!(ent.id, 42);
        assert_eq!(ent.data, vec![1, 2, 3, 4]);

        let mut score = vec![0x84, 0x00, 0x07, 0x00, 12, 0, 2, 0, 0xFF, 0xFF, 0x00, 0x00, 0x90, 0x40];
        let tr = read_score(&score, 7).expect("parse SSM score");
        assert_eq!(tr.len(), 1);
        assert_eq!(tr[0].data, vec![0x90, 0x40]);
        score.clear();

        let mut voc = b"Creative Voice File\x1a\x1a\x00\x0a\x01\x29\x11".to_vec();
        voc.extend_from_slice(&[1, 5, 0, 0, 166, 0, 128, 130, 126, 0]);
        let vs = parse_voc_stream(&voc).expect("parse VOC");
        assert_eq!(vs.samples, vec![128, 130, 126]);

        // LZH decoder smoke check (empty input returns empty vec gracefully).
        assert_eq!(decode_lzh(&[], 0).unwrap().len(), 0);
    }

    #[test]
    fn test_junctions_marching_border_rewind_and_overlap() {
        use super::game::Tim2Engine;
        use super::gfx::junctions::{compute_corners, compute_tile_joints, uses_tile_joints};

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        assert!(uses_tile_joints(1));
        assert!(uses_tile_joints(125));
        assert!(!uses_tile_joints(0));

        engine.start_workshop();
        let w_h = engine.world.spawn_created_part(1, 100, 100, Some(true));
        if let Some(p) = engine.world.part_mut(w_h) { p.size = (64, 16); p.default_size = (64, 16); }
        let w_v = engine.world.spawn_created_part(1, 100, 116, Some(true));
        if let Some(p) = engine.world.part_mut(w_v) { p.size = (16, 64); p.default_size = (16, 64); }
        let (ja, _jb) = compute_tile_joints(&engine.world, engine.world.part(w_v).unwrap());
        assert_eq!(ja, 7, "vertical wall meeting horizontal wall at top-left should compute joint 7");

        let pool_h = engine.world.spawn_created_part(118, 200, 200, Some(true));
        if let Some(p) = engine.world.part_mut(pool_h) { p.size = (32, 64); p.default_size = (32, 64); }
        let _ = compute_corners(&engine.world, engine.world.part(pool_h).unwrap());

        // Polygon overlap detects crossing walls.
        assert!(engine.world.check_overlap(w_h) == false);
        let w_overlap = engine.world.spawn_created_part(1, 108, 104, Some(true));
        if let Some(p) = engine.world.part_mut(w_overlap) { p.size = (48, 16); p.default_size = (48, 16); }
        engine.world.reset_part(w_overlap, &engine.assets.part_anims);
        assert!(engine.world.check_overlap(w_overlap), "overlapping wall must be detected");

        // Marching border renders cleanly.
        engine.fb.draw_marching_border(20, 20, 40, 40, 1, 0);

        // Multi-frame rewind buffer records & restores state during run.
        engine.load_puzzle(0, true).expect("load TLEV1");
        engine.world.begin_run();
        for _ in 0..20 {
            engine.world.step();
        }
        assert!(engine.world.can_rewind());
        let before = engine.world.run_frames;
        assert!(engine.world.rewind_steps(3));
        assert!(engine.world.run_frames < before, "rewind must move run_frames backwards");
        engine.world.end_run();
    }

    #[test]
    fn test_profiles_sav_trophy_prefs_and_holidays() {
        use super::game::{holiday_flags_for_date, PlayerProfile, ScreenMode, Tim2Engine};

        let mut prof = PlayerProfile::default();
        prof.name = "Tester".into();
        prof.solved[0] = true;
        prof.solved[42] = true;
        prof.volume = 13;
        prof.current_puzzle = 12;
        let bytes = prof.to_sav_bytes();
        let parsed = PlayerProfile::from_sav_bytes(&bytes).expect("reparse TIM.SAV");
        assert_eq!(parsed.name, "Tester");
        assert!(parsed.solved[0] && parsed.solved[42]);
        assert!(!parsed.solved[1]);
        assert_eq!(parsed.volume, 13);
        assert_eq!(parsed.current_puzzle, 12);

        // Seasonal holidays check.
        assert_eq!(holiday_flags_for_date(10, 31, false), [false, false, true, false]);
        assert_eq!(holiday_flags_for_date(12, 25, false), [false, false, false, true]);
        assert_eq!(holiday_flags_for_date(6, 1, true), [true, true, true, true]);

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        let saved = engine.export_profiles();
        engine.import_profiles(&saved);

        // Bin solved silver & gold trophies.
        for i in 0..40 {
            engine.solved[i] = true;
        }
        engine.check_bin_solved_trophy(0);
        assert!(engine.bin_solved_modal.as_ref().map(|m| !m.gold).unwrap_or(false));
        for i in 0..206 {
            engine.solved[i] = true;
        }
        engine.check_bin_solved_trophy(205);
        assert!(engine.bin_solved_modal.as_ref().map(|m| m.gold).unwrap_or(false));

        // SignIn & Preferences screens render cleanly.
        let mut rgba = vec![0u8; 640 * 480 * 4];
        engine.open_signin();
        assert_eq!(engine.mode, ScreenMode::SignIn);
        engine.render(&mut rgba);
        engine.open_preferences();
        assert_eq!(engine.mode, ScreenMode::Preferences);
        engine.render(&mut rgba);
    }

    #[test]
    fn test_help_tooltips_focus_duplicate_and_keymap() {
        use super::game::{FocusOrder, KeymapTable, Tim2Engine, TooltipState};

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        assert!(!engine.assets.help_entries.is_empty(), "HELP.RES must load");

        let mut focus = FocusOrder::default();
        focus.widget_order(10, vec![10, 20, 30]);
        assert_eq!(focus.move_focus(true), Some(20));
        assert_eq!(focus.move_focus(true), Some(30));
        assert_eq!(focus.move_focus(true), Some(10));
        assert!(focus.in_tab_order(20));

        let mut km = KeymapTable::default();
        km.load_keymap("Space=run\r\nF=flip\r\n");
        assert_eq!(km.translate_key("space"), "run");
        assert_eq!(km.translate_key("f"), "flip");

        let mut tt = TooltipState::default();
        for _ in 0..13 {
            tt.update(Some("Reset"));
        }
        assert!(tt.visible);
        tt.reset();
        assert!(!tt.visible);

        // Duplicate selected part in Workshop.
        engine.start_workshop();
        let ball = engine.world.spawn_created_part(44, 120, 120, Some(false));
        engine.selected = Some(ball);
        assert!(engine.duplicate_selected_part());
        assert_eq!(engine.world.parts.len(), 2);
        assert_ne!(engine.selected, Some(ball));

        // Help modal renders cleanly.
        let mut rgba = vec![0u8; 640 * 480 * 4];
        engine.open_help(Some(10006));
        assert!(engine.help_state.open);
        engine.render(&mut rgba);
    }

    #[test]
    fn test_rec_replay_and_ilbm_snapshot() {
        use super::game::Tim2Engine;
        use super::res::replay_ilbm::{encode_ilbm, InputSnapshot, RecPlayer, RecRecorder};

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        // Parse ALL 6 real DOS TOUR1..6.REC files directly from RESOURCE.001!
        for i in 1..=6 {
            let name = format!("TOUR{}.REC", i);
            let raw = engine.assets.archive.get(&name).unwrap_or_else(|| panic!("missing {}", name));
            let mut player = RecPlayer::from_bytes(raw.to_vec());
            let mut frames = 0usize;
            while player.next_frame().is_some() {
                frames += 1;
            }
            assert!(frames > 10, "{} should decode multiple input frames (got {})", name, frames);
        }

        // RecRecorder -> RecPlayer roundtrip.
        let mut rec = RecRecorder::default();
        rec.start();
        let s1 = InputSnapshot { pointer_x: 100, pointer_y: 200, buttons: 1, ..Default::default() };
        let s2 = InputSnapshot { pointer_x: 150, pointer_y: 200, buttons: 0, ..Default::default() };
        rec.record_frame(s1);
        rec.record_frame(s2);
        let data = rec.stop();
        let mut p = RecPlayer::from_bytes(data);
        assert_eq!(p.next_frame(), Some(s1));
        assert_eq!(p.next_frame(), Some(s2));
        assert_eq!(p.next_frame(), None);

        // IFF/ILBM 640x480x8-plane encoder output validation.
        let mut rgba = vec![0u8; 640 * 480 * 4];
        engine.load_puzzle(0, true).expect("load TLEV1");
        engine.render(&mut rgba);
        let lbm = encode_ilbm(&engine.fb);
        assert_eq!(&lbm[0..4], b"FORM");
        assert_eq!(&lbm[8..12], b"ILBM");
        assert_eq!(&lbm[12..16], b"BMHD");
        let w = u16::from_be_bytes([lbm[20], lbm[21]]);
        let h = u16::from_be_bytes([lbm[22], lbm[23]]);
        assert_eq!((w, h), (640, 480));
        assert!(lbm.len() > 307_200, "ILBM BODY should contain full 8-plane image");
    }

    #[test]
    fn test_tlev4_physics_and_ropes() {
        use super::game::Tim2Engine;
        use super::sim::belts_ropes::rope_segments;
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        engine.load_puzzle(3, true).expect("load TLEV4.LEV");

        // Verify exact DOS pulley orientations and anchors before running.
        let p4 = engine.world.part(4).expect("pulley 4");
        let p11 = engine.world.part(11).expect("pulley 11");
        let p12 = engine.world.part(12).expect("pulley 12");
        println!("Pulley 4: fr={} anch={:?}", p4.frame, p4.anchors);
        println!("Pulley 11: fr={} anch={:?}", p11.frame, p11.anchors);
        println!("Pulley 12: fr={} anch={:?}", p12.frame, p12.anchors);
        assert_eq!((p4.frame, p4.anchors), (0, [(0, 4), (17, 4)]), "pulley 4 orientation");
        assert_eq!((p12.frame, p12.anchors), (2, [(17, 17), (0, 17)]), "pulley 12 orientation");
        assert_eq!((p11.frame, p11.anchors), (1, [(17, 4), (17, 21)]), "pulley 11 orientation");

        // Verify teeter-totter anchors match DOS `anchors_3` and rope endpoints are wired.
        let tt7 = engine.world.part(7).expect("tt7");
        let tt9 = engine.world.part(9).expect("tt9");
        let tt17 = engine.world.part(17).expect("tt17");
        println!("TT7 fr={} anch={:?} ropes=[{:?},{:?}]", tt7.frame, tt7.anchors, tt7.ropes[0].is_some(), tt7.ropes[1].is_some());
        println!("TT9 fr={} anch={:?} ropes=[{:?},{:?}]", tt9.frame, tt9.anchors, tt9.ropes[0].is_some(), tt9.ropes[1].is_some());
        println!("TT17 fr={} anch={:?} ropes=[{:?},{:?}]", tt17.frame, tt17.anchors, tt17.ropes[0].is_some(), tt17.ropes[1].is_some());
        assert_eq!(tt9.anchors, [(10, 2), (78, 26)]);
        assert_eq!(tt17.anchors, [(5, 26), (72, 2)]);
        assert_eq!(tt7.anchors, [(10, 2), (78, 26)]);
        assert!(tt9.ropes[0].is_some() && tt9.ropes[1].is_some(), "TT9 must have both rope refs wired");
        assert!(tt17.ropes[1].is_some(), "TT17 must have rope #3 wired");
        assert!(tt7.ropes[1].is_some(), "TT7 must have steel cable #8 wired");

        let segs3 = rope_segments(&engine.world, 3);
        let segs8 = rope_segments(&engine.world, 8);
        println!("Rope #3 segs: {:?}", segs3);
        println!("Cable #8 segs: {:?}", segs8);
        assert_eq!(segs3.len(), 1, "yellow rope #3 has 1 direct segment");
        assert_eq!(segs8.len(), 4, "steel cable #8 has 4 segments through 3 pulleys");

        // Verify pulleys have NO collision polygon vertices.
        assert!(p4.vertices.is_empty() && p11.vertices.is_empty() && p12.vertices.is_empty());

        // Print initial positions and run 180 ticks.
        engine.world.begin_run();
        for t in 1..=180 {
            engine.world.step();
            if matches!(t, 1 | 2 | 3 | 4 | 5 | 10 | 15 | 20 | 30 | 45 | 60 | 90 | 120 | 180) {
                let b21 = engine.world.part(21).unwrap();
                let b23 = engine.world.part(23).unwrap();
                let c24 = engine.world.part(24).unwrap();
                let t7 = engine.world.part(7).unwrap().frame;
                let t9 = engine.world.part(9).unwrap().frame;
                let t17 = engine.world.part(17).unwrap().frame;
                println!(
                    "t={t:3}: c24=({:3},{:3}) v=({:5},{:5}) b21=({:3},{:3}) b23=({:3},{:3}) frames=(7:{t7},9:{t9},17:{t17})",
                    c24.pos.0, c24.pos.1, c24.vel.0, c24.vel.1,
                    b21.pos.0, b21.pos.1, b23.pos.0, b23.pos.1,
                );
            }
        }
        let b21 = engine.world.part(21).unwrap();
        let b23 = engine.world.part(23).unwrap();
        let c24 = engine.world.part(24).unwrap();
        let t7 = engine.world.part(7).unwrap().frame;
        let t9 = engine.world.part(9).unwrap().frame;
        let t17 = engine.world.part(17).unwrap().frame;

        // Cannonball #24 must fall ONTO TT9 (below y=273), not float above AABB.
        assert!(c24.pos.1 > 273, "Cannonball 24 should fall onto tilted TT9, got y={}", c24.pos.1);
        assert_eq!(t9, 0, "TT9 should tip from frame 2 to 0");
        assert_eq!(t17, 2, "TT17 should tip from frame 0 to 2 via rope #3");
        assert_eq!(t7, 0, "TT7 should tip from frame 2 to 0 via steel cable #8");
        assert!(b21.pos.0 < 400 && b21.pos.1 > 240, "Ball 21 should catapult left into basket area, got {:?}", b21.pos);
        assert!(b23.pos.0 > 180, "Ball 23 should catapult right across bridge, got {:?}", b23.pos);
    }

    #[test]
    fn test_flip_and_rotate_all_part_types() {
        use super::game::Tim2Engine;
        use super::sim::belts_ropes::connect_rope;
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        engine.start_workshop();

        // 1. Teeter-Totters (`3`, `139`): toggle frame 0 <-> 2 ONLY, never set `flags2 & 0x10`!
        for ptype in [3u16, 139u16] {
            let tt = engine.world.spawn_created_part(ptype, 200, 200, Some(true));
            if let Some(p) = engine.world.part_mut(tt) {
                p.frame = 0;
                p.saved_frame = 0;
                p.flags2 &= !0x30;
            }
            engine.world.reset_part(tt, &engine.assets.part_anims);
            let cleat = engine.world.spawn_created_part(23, 205, 100, Some(true));
            let rid = connect_rope(&mut engine.world, 10, cleat, 0, &[], tt, 0).expect("rope");
            let end_f0 = engine.world.part(rid).unwrap().ropes[0].as_ref().unwrap().ends[1];
            let v0 = engine.world.part(tt).unwrap().vertices[0];
            assert_eq!(engine.world.part(tt).unwrap().anchors, [(5, 26), (72, 2)]);

            assert!(engine.world.flip_part(tt, 1, &engine.assets.part_anims));
            let p_after = engine.world.part(tt).unwrap();
            assert_eq!(p_after.frame, 2, "type {ptype} should toggle 0 -> 2");
            assert_eq!(p_after.saved_frame, 2);
            assert_eq!(p_after.flags2 & 0x10, 0, "type {ptype} must NOT set flags2 H-flip!");
            assert_eq!(p_after.anchors, [(10, 2), (78, 26)]);
            assert_ne!(p_after.vertices[0].y, v0.y, "type {ptype} outline must update on flip");
            let end_f2 = engine.world.part(rid).unwrap().ropes[0].as_ref().unwrap().ends[1];
            assert_ne!(end_f2, end_f0, "attached rope endpoint must track flipped teeter-totter");

            assert!(engine.world.flip_part(tt, 15, &engine.assets.part_anims));
            assert_eq!(engine.world.part(tt).unwrap().frame, 0, "type {ptype} should toggle 2 -> 0");
            assert_eq!(engine.world.part(tt).unwrap().flags2 & 0x10, 0);
            engine.world.return_part_to_bin(tt);
            engine.world.return_part_to_bin(cleat);
        }

        // 2. Non-flippable part (Bowling Ball `0`) returns false and stays untouched.
        let ball = engine.world.spawn_created_part(0, 100, 100, Some(false));
        let bf2 = engine.world.part(ball).unwrap().flags2;
        assert!(!engine.world.flip_part(ball, 1, &engine.assets.part_anims));
        assert!(!engine.world.flip_part(ball, 15, &engine.assets.part_anims));
        assert_eq!(engine.world.part(ball).unwrap().flags2, bf2);

        // 3. Rocket (`36`) & Missile (`70`): cycle 3 frames without changing `flags2`.
        for ptype in [36u16, 70u16] {
            let r = engine.world.spawn_created_part(ptype, 300, 100, Some(false));
            let f0 = engine.world.part(r).unwrap().frame;
            let fl2 = engine.world.part(r).unwrap().flags2;
            assert!(engine.world.flip_part(r, 15, &engine.assets.part_anims));
            let f1 = engine.world.part(r).unwrap().frame;
            assert_ne!(f1, f0, "type {ptype} rotates to orientation 1");
            assert_eq!(engine.world.part(r).unwrap().flags2, fl2, "type {ptype} must not touch flags2");
            assert!(engine.world.flip_part(r, 15, &engine.assets.part_anims));
            let f2 = engine.world.part(r).unwrap().frame;
            assert_ne!(f2, f1);
            assert!(engine.world.flip_part(r, 15, &engine.assets.part_anims));
            assert_eq!(engine.world.part(r).unwrap().frame, f0, "type {ptype} cycles back after 3 rotates");
            engine.world.return_part_to_bin(r);
        }

        // 4. Boat Cleat (`23`) & Roto-Trans Converter (`90`): V-flip (`0x20`), never H-flip (`0x10`).
        for ptype in [23u16, 90u16] {
            let p = engine.world.spawn_created_part(ptype, 400, 100, Some(true));
            let orig = engine.world.part(p).unwrap().flags2;
            assert!(engine.world.flip_part(p, 1, &engine.assets.part_anims));
            let after = engine.world.part(p).unwrap().flags2;
            assert_eq!(after ^ orig, 0x20, "type {ptype} must toggle V-flip (0x20) only");
            engine.world.return_part_to_bin(p);
        }

        // 5. Curved Pipe (`47`): frame cycles 0->2->3->1->0 and collision vertices update.
        let pipe47 = engine.world.spawn_created_part(47, 500, 100, Some(true));
        let pv0 = engine.world.part(pipe47).unwrap().vertices.clone();
        assert!(engine.world.flip_part(pipe47, 15, &engine.assets.part_anims));
        assert_eq!(engine.world.part(pipe47).unwrap().frame, 2);
        let pv2 = engine.world.part(pipe47).unwrap().vertices.clone();
        assert_ne!((pv0[0].x, pv0[0].y), (pv2[0].x, pv2[0].y), "pipe 47 outline must update on rotate");
        assert!(engine.world.flip_part(pipe47, 15, &engine.assets.part_anims));
        assert_eq!(engine.world.part(pipe47).unwrap().frame, 3);
        assert!(engine.world.flip_part(pipe47, 15, &engine.assets.part_anims));
        assert_eq!(engine.world.part(pipe47).unwrap().frame, 1);
        assert!(engine.world.flip_part(pipe47, 15, &engine.assets.part_anims));
        assert_eq!(engine.world.part(pipe47).unwrap().frame, 0);
    }

    #[test]
    fn test_teeter_totter_both_ends_and_connector_ux() {
        use super::game::engine::{FIELD_LEFT, FIELD_TOP};
        use super::game::Tim2Engine;
        use super::sim::belts_ropes::{
            already_rope_connected, can_attach_belt, connect_belt, connect_rope,
            free_rope_slot_at, hit_test_connector, part_selection_bounds, rope_anchor_world_pos,
            rope_segments,
        };
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        engine.start_workshop();

        // 1. Both ends of Teeter-Totter (`3` and `139`) selectable independently by cursor position.
        for ptype in [3u16, 139u16] {
            let tt = engine.world.spawn_created_part(ptype, 200, 220, Some(true));
            engine.world.reset_part(tt, &engine.assets.part_anims);
            let a0 = rope_anchor_world_pos(engine.world.part(tt).unwrap(), 0);
            let a1 = rope_anchor_world_pos(engine.world.part(tt).unwrap(), 1);
            assert_ne!(a0, a1, "teeter-totter anchors must be distinct");
            assert_eq!(free_rope_slot_at(&engine.world, tt, a1.0, a1.1), Some(1), "clicking right end must pick slot 1 even when slot 0 is free");
            assert_eq!(free_rope_slot_at(&engine.world, tt, a0.0, a0.1), Some(0), "clicking left end must pick slot 0");

            let cleat_r = engine.world.spawn_created_part(23, 280, 120, Some(true));
            let cleat_l = engine.world.spawn_created_part(23, 190, 120, Some(true));
            engine.world.reset_part(cleat_r, &engine.assets.part_anims);
            engine.world.reset_part(cleat_l, &engine.assets.part_anims);

            // Connect Rope A to slot 1 (right end) FIRST.
            let r1 = connect_rope(&mut engine.world, 10, tt, 1, &[], cleat_r, 0).expect("rope right");
            let r1_state = engine.world.part(r1).unwrap().ropes[0].as_ref().unwrap();
            assert_eq!(r1_state.first_slot, 1);
            let segs1 = rope_segments(&engine.world, r1);
            assert_eq!(segs1[0].0, a1, "rope must visibly attach to right anchor a1");

            // Clicking right end again must return None (occupied), while left end returns Some(0).
            assert_eq!(free_rope_slot_at(&engine.world, tt, a1.0, a1.1), None);
            assert_eq!(free_rope_slot_at(&engine.world, tt, a0.0, a0.1), Some(0));

            // Duplicate rope between same two parts must be rejected.
            assert!(already_rope_connected(&engine.world, tt, cleat_r));
            assert!(connect_rope(&mut engine.world, 10, tt, 0, &[], cleat_r, 0).is_none());

            // Connect Rope B to slot 0 (left end) on the SAME teeter-totter to a different part.
            let r2 = connect_rope(&mut engine.world, 10, cleat_l, 0, &[], tt, 0).expect("rope left");
            let segs2 = rope_segments(&engine.world, r2);
            assert_eq!(segs2[0].1, a0, "second rope must visibly attach to left anchor a0");
            assert_eq!(free_rope_slot_at(&engine.world, tt, a0.0, a0.1), None);
            assert_eq!(free_rope_slot_at(&engine.world, tt, a1.0, a1.1), None);

            // 2. Filtered hit-test passes through overlapping Bowling Ball (`0`).
            let ball = engine.world.spawn_created_part(0, a0.0 - 8, a0.1 - 8, Some(false));
            assert_eq!(engine.world.hit_test(a0.0, a0.1), Some(ball), "plain hit_test hits ball on top");
            assert_eq!(engine.world.hit_test_filtered(a0.0, a0.1, 4), Some(tt), "rope-filtered hit_test hits teeter-totter underneath ball");

            // 3. Selecting & deleting unlocked rope works even when endpoint part is locked.
            if let Some(p) = engine.world.part_mut(tt) {
                p.flags |= 0x8000;
            }
            assert_eq!(hit_test_connector(&engine.world, a1.0, a1.1), Some(r1), "unlocked rope must remain selectable at locked endpoint knot");
            let (bx, by, bw, bh) = part_selection_bounds(&engine.world, engine.world.part(r1).unwrap());
            assert!(bx > 0 && by > 0 && bw == 16 && bh == 14, "rope selection bounds must center on knot, got ({bx},{by},{bw},{bh})");

            // Delete Rope A and confirm BOTH endpoints release their slots cleanly.
            engine.world.return_part_to_bin(r1);
            if let Some(p) = engine.world.part_mut(tt) {
                p.flags &= !0x8000;
            }
            assert_eq!(free_rope_slot_at(&engine.world, tt, a1.0, a1.1), Some(1), "slot 1 must be free after deleting rope");
            assert_eq!(free_rope_slot_at(&engine.world, cleat_r, 294, 127), Some(0), "cleat_r slot 0 must be free after deleting rope");

            engine.world.return_part_to_bin(r2);
            engine.world.return_part_to_bin(ball);
            engine.world.return_part_to_bin(cleat_l);
            engine.world.return_part_to_bin(cleat_r);
            engine.world.return_part_to_bin(tt);
        }

        // 4. Belt selection bounds + deleting Belt clears `flags2 & 2` on both endpoints.
        let g1 = engine.world.spawn_created_part(14, 160, 200, Some(true));
        let g2 = engine.world.spawn_created_part(14, 240, 200, Some(true));
        let bid = connect_belt(&mut engine.world, g1, g2).expect("belt");
        let (bbx, bby, bbw, bbh) = part_selection_bounds(&engine.world, engine.world.part(bid).unwrap());
        assert!(bbx > 0 && bby > 0 && bbw >= 16 && bbh >= 16, "belt selection bounds must center on hub, got ({bbx},{bby},{bbw},{bbh})");
        assert!(!can_attach_belt(&engine.world, g1));
        assert!((engine.world.part(g1).unwrap().flags2 & 2) != 0);
        engine.world.return_part_to_bin(bid);
        assert!(can_attach_belt(&engine.world, g1) && can_attach_belt(&engine.world, g2));
        assert_eq!(engine.world.part(g1).unwrap().flags2 & 2, 0);
        assert_eq!(engine.world.part(g2).unwrap().flags2 & 2, 0);

        // 5. Interactive ConnectRope on Puzzle #4 via real mouse clicks: bin rope -> right end -> pulley -> undo pulley -> pulley -> cleat.
        engine.load_puzzle(3, true).expect("load TLEV4.LEV");
        engine.puzzle_splash_ticks = 0;
        let rope_slot = engine
            .world
            .bin_slots
            .iter()
            .position(|s| s.part_type == 10)
            .expect("TLEV4 bin should contain rope (10)");
        let rope_count_before = engine.world.bin_slots[rope_slot].count;
        let tt_id = engine.world.spawn_created_part(3, 200, 200, Some(true));
        let pulley_id = engine.world.spawn_created_part(7, 320, 120, Some(true));
        let cleat_id = engine.world.spawn_created_part(23, 380, 200, Some(true));
        engine.world.reset_part(tt_id, &engine.assets.part_anims);
        engine.world.reset_part(pulley_id, &engine.assets.part_anims);
        engine.world.reset_part(cleat_id, &engine.assets.part_anims);
        let tt_a1 = rope_anchor_world_pos(engine.world.part(tt_id).unwrap(), 1);
        let pul_c = rope_anchor_world_pos(engine.world.part(pulley_id).unwrap(), 0);
        let cl_a0 = rope_anchor_world_pos(engine.world.part(cleat_id).unwrap(), 0);
        let ox = engine.origin_x;
        let oy = engine.origin_y;
        let to_screen = |pt: (i32, i32)| (pt.0 + FIELD_LEFT - ox, pt.1 + FIELD_TOP - oy);

        // Scroll bin so rope_slot is visible and click it.
        engine.bin_scroll = rope_slot;
        engine.on_mouse_down(600, 90, false);
        engine.on_mouse_up(600, 90);
        let s_tt1 = to_screen(tt_a1);
        let s_pul = to_screen(pul_c);
        let s_cl = to_screen(cl_a0);
        engine.on_mouse_down(s_tt1.0, s_tt1.1, false);
        engine.on_mouse_up(s_tt1.0, s_tt1.1);
        // Click pulley to add, click again to undo, click again to re-add, then finish on cleat.
        engine.on_mouse_down(s_pul.0, s_pul.1, false);
        engine.on_mouse_up(s_pul.0, s_pul.1);
        engine.on_mouse_down(s_pul.0, s_pul.1, false);
        engine.on_mouse_up(s_pul.0, s_pul.1);
        engine.on_mouse_down(s_pul.0, s_pul.1, false);
        engine.on_mouse_up(s_pul.0, s_pul.1);
        engine.on_mouse_down(s_cl.0, s_cl.1, false);
        engine.on_mouse_up(s_cl.0, s_cl.1);

        assert!(engine.world.part(tt_id).unwrap().ropes[1].is_some(), "teeter-totter slot 1 must have the new rope");
        assert!(engine.world.part(tt_id).unwrap().ropes[0].is_none(), "teeter-totter slot 0 must stay free");
        assert!(engine.world.part(pulley_id).unwrap().ropes[1].is_some(), "pulley must hold rope ref");
        let new_count = engine
            .world
            .bin_slots
            .iter()
            .find(|s| s.part_type == 10)
            .map(|s| s.count)
            .unwrap_or(0);
        assert_eq!(new_count, rope_count_before - 1, "bin rope count must decrement by 1");

        // Deleting the pulley must cleanly orphan & remove the rope and free both endpoints!
        engine.world.return_part_to_bin(pulley_id);
        assert!(engine.world.part(tt_id).unwrap().ropes[1].is_none(), "deleting pulley must free teeter-totter slot 1");
        assert!(engine.world.part(cleat_id).unwrap().ropes[0].is_none(), "deleting pulley must free cleat slot 0");
    }

    #[test]
    fn test_tlev5_all_items_and_full_solution() {
        use super::game::Tim2Engine;
        use super::sim::belts_ropes::attach_socket;
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        // Load Level #5 ("Switches and Plugs", `TLEV5.LEV`) in puzzle mode.
        engine.load_puzzle(4, true).expect("load TLEV5.LEV");
        assert_eq!(engine.world.name, "Switches and Plugs");

        // Verify bin contains 1 Switch (21) and 2 Mixers (107), plus 5 pre-placed dynamic balls.
        let bin_count = |w: &super::sim::SimWorld, pt: u16| -> i32 {
            w.bin_slots.iter().filter(|s| s.part_type == pt).map(|s| s.count).sum()
        };
        assert_eq!(bin_count(&engine.world, 21), 1, "bin should have 1 Switch");
        assert_eq!(bin_count(&engine.world, 107), 2, "bin should have 2 Mixers");
        assert_eq!(engine.world.dynamic_ids.len(), 5, "playfield should have 5 pre-placed balls (head_b)");

        // Find key pre-placed parts by (type, pos).
        let find_part = |w: &super::sim::SimWorld, pt: u16, x: i32, y: i32| -> usize {
            w.parts
                .iter()
                .find(|p| p.part_type == pt && p.pos == (x, y))
                .unwrap_or_else(|| panic!("missing part type={pt} at ({x},{y})"))
                .id
        };
        let plug_2 = find_part(&engine.world, 120, 477, 314);
        let laser_green = find_part(&engine.world, 92, 458, 331);
        let plug_11 = find_part(&engine.world, 120, 290, 147);
        let motor_13 = find_part(&engine.world, 50, 224, 125);
        let fan_15 = find_part(&engine.world, 24, 286, 100);
        let sw_3 = find_part(&engine.world, 21, 328, 296);
        let laser_blue = find_part(&engine.world, 93, 350, 293);
        let vac_5 = find_part(&engine.world, 51, 265, 293);
        let sw_16 = find_part(&engine.world, 21, 104, 72);
        let toaster_17 = find_part(&engine.world, 81, 136, 63);
        let vac_18 = find_part(&engine.world, 51, 45, 62);
        let sw_19 = find_part(&engine.world, 21, 328, 40);
        let opener_20 = find_part(&engine.world, 67, 359, 28);
        let vac_21 = find_part(&engine.world, 51, 292, 7);
        let baseball = find_part(&engine.world, 28, 106, 49);
        let super_ball = find_part(&engine.world, 59, 328, 219);

        assert_eq!(engine.world.part(plug_2).unwrap().frame, 2, "plug [2] has 1 outlet occupied (slot 1)");
        assert_eq!(engine.world.part(plug_2).unwrap().saved_frame, 2);
        assert_eq!(engine.world.part(plug_11).unwrap().frame, 3, "plug [11] has both outlets occupied");

        // 1. Run the real TLEV5.LEV chain reaction with NO extra parts!
        let mut saw_sb_squash = false;
        let mut saw_bl_up_frame = false;
        let mut saw_gl_right_frame = false;
        let mut max_opener_frame = 0;
        engine.world.begin_run();
        for _ in 0..90 {
            engine.world.step();
            let sb = engine.world.part(super_ball).unwrap();
            assert!(sb.frame <= 2, "Super Ball frame must stay in 0..=2, got {}", sb.frame);
            if sb.frame == 2 {
                saw_sb_squash = true;
            }
            let gl = engine.world.part(laser_green).unwrap();
            if gl.state == 1 && (4..16).contains(&gl.frame) {
                saw_gl_right_frame = true;
            }
            let bl = engine.world.part(laser_blue).unwrap();
            if bl.state == 1 && (40..52).contains(&bl.frame) {
                saw_bl_up_frame = true;
            }
            max_opener_frame = max_opener_frame.max(engine.world.part(opener_20).unwrap().frame);
        }
        assert!(saw_gl_right_frame, "Green laser [1] must cycle orientation-0 firing frames (4..16)");
        assert!(engine.world.part(laser_green).unwrap().beam_path.len() >= 2, "Green laser [1] beam must not be blocked by Plug [2]");
        assert_eq!(engine.world.part(motor_13).unwrap().state, 1, "Motor [13] should be powered by Plug [11]");
        assert!(engine.world.part(motor_13).unwrap().frame >= 1, "Motor [13] should animate");
        assert_eq!(engine.world.part(fan_15).unwrap().state, 1, "Fan [15] should be powered by Plug [11]");
        assert_eq!(engine.world.part(sw_16).unwrap().state, 1, "Baseball must flip Switch [16] ON");
        assert_eq!(engine.world.part(toaster_17).unwrap().state, 1, "Toaster [17] must be powered by Switch [16]");
        assert_eq!(engine.world.part(toaster_17).unwrap().frame, 15, "Toaster [17] must cycle and pop cleanly");
        assert_eq!(engine.world.part(vac_18).unwrap().state, 1, "Vacuum [18] must be powered by Switch [16]");
        assert!((engine.world.part(baseball).unwrap().flags2 & 0x2000) != 0, "Vacuum [18] must swallow Baseball");
        assert!(saw_sb_squash, "Super Ball must squash to frame 2 on Brick Wall [0] bounce");
        assert_eq!(engine.world.part(sw_3).unwrap().state, 1, "Super Ball must flip upside-down Switch [3] ON");
        assert!(saw_bl_up_frame, "Blue laser [4] must cycle UP-pointing firing frames (40..52)");
        assert!(engine.world.part(laser_blue).unwrap().beam_path.len() >= 2, "Blue laser [4] should emit upward beam");
        assert_eq!(engine.world.part(vac_5).unwrap().state, 1, "Vacuum [5] must be powered by Switch [3]");
        assert_eq!(engine.world.part(sw_19).unwrap().state, 1, "Super Ball must flip upside-down Switch [19] ON");
        assert_eq!(max_opener_frame, 35, "Can Opener [20] must advance to final frame 35 and stop");
        assert_eq!(engine.world.part(vac_21).unwrap().state, 1, "Flipped Vacuum [21] must be powered by Switch [19]");
        assert!((engine.world.part(super_ball).unwrap().flags2 & 0x2000) != 0, "Flipped Vacuum [21] must swallow Super Ball");
        engine.world.end_run();

        // 2. Test Fan [15] blowing LEFT and Toaster [17] launching a ball upward.
        let blow_ball = engine.world.spawn_created_part(44, 200, 112, Some(false));
        let toast_ball = engine.world.spawn_created_part(44, 152, 48, Some(false));
        engine.world.reset_part(blow_ball, &engine.assets.part_anims);
        engine.world.reset_part(toast_ball, &engine.assets.part_anims);
        engine.world.begin_run();
        let mut toast_launched = false;
        let mut saw_sw3_on = false;
        for _ in 0..70 {
            engine.world.step();
            if engine.world.part(toast_ball).unwrap().vel.1 < -0x400 {
                toast_launched = true;
            }
            if engine.world.part(sw_3).unwrap().state == 1 {
                saw_sw3_on = true;
            }
        }
        assert!(engine.world.part(blow_ball).unwrap().vel.0 < 0, "Fan [15] should blow ball LEFT");
        assert!(saw_sw3_on, "Switch [3] should turn ON");
        assert!(toast_launched, "Toaster [17] must launch ball upward");
        engine.world.end_run();
        engine.world.return_part_to_bin(blow_ball);
        engine.world.return_part_to_bin(toast_ball);

        // 3. Test Vacuum [5] sucking up & swallowing a ball placed beneath its nozzle when powered,
        //    AND toggling Switch [3] back OFF by dropping a ball DOWN onto it after it flipped ON.
        engine.world.begin_run();
        for _ in 0..30 {
            engine.world.step();
        }
        assert_eq!(engine.world.part(sw_3).unwrap().state, 1);
        let vac_ball = engine.world.spawn_created_part(44, 273, 336, Some(false));
        engine.world.reset_part(vac_ball, &engine.assets.part_anims);
        for _ in 0..20 {
            engine.world.step();
        }
        assert!((engine.world.part(vac_ball).unwrap().flags2 & 0x2000) != 0, "Vacuum [5] must suck up and swallow ball beneath its nozzle");
        let down_ball = engine.world.spawn_created_part(44, 330, 270, Some(false));
        engine.world.reset_part(down_ball, &engine.assets.part_anims);
        for _ in 0..10 {
            engine.world.step();
        }
        assert_eq!(engine.world.part(sw_3).unwrap().state, 0, "Dropping a ball down on flipped Switch [3] must turn it OFF");
        assert_eq!(engine.world.part(laser_blue).unwrap().state, 0, "Blue laser [4] must turn OFF");
        assert_eq!(engine.world.part(vac_5).unwrap().state, 0, "Vacuum [5] must turn OFF");
        // After bouncing back up off Brick Wall [0], the ball toggles Switch [3] back ON!
        for _ in 0..10 {
            engine.world.step();
        }
        assert_eq!(engine.world.part(sw_3).unwrap().state, 1, "Bouncing back up through Switch [3] must turn it ON again");
        engine.world.end_run();
        engine.world.return_part_to_bin(vac_ball);
        engine.world.return_part_to_bin(down_ball);

        // 4. Full Level #5 solution using ONLY real bin parts -> `goal_status == 2`!
        let m1_slot = engine.world.bin_slots.iter().position(|s| s.part_type == 107).expect("mixer slot");
        let m1 = engine.world.spawn_part_from_bin(m1_slot, 472, 260, &engine.assets.part_anims).expect("spawn mixer 1");
        attach_socket(&mut engine.world, m1);

        let sw_slot = engine.world.bin_slots.iter().position(|s| s.part_type == 21).expect("switch slot");
        let sw_bin = engine.world.spawn_part_from_bin(sw_slot, 120, 280, &engine.assets.part_anims).expect("spawn switch");

        let m2_slot = engine.world.bin_slots.iter().position(|s| s.part_type == 107).expect("mixer 2 slot");
        let m2 = engine.world.spawn_part_from_bin(m2_slot, 153, 255, &engine.assets.part_anims).expect("spawn mixer 2");
        attach_socket(&mut engine.world, m2);

        assert!(engine.world.part(m1).unwrap().links[4] == Some(plug_2), "Mixer 1 must plug into always-ON Plug [2]");
        assert!(engine.world.part(m2).unwrap().links[4] == Some(sw_bin), "Mixer 2 must plug into placed Switch");

        engine.world.begin_run();
        for _ in 0..60 {
            engine.world.step();
            if engine.world.goal_status == 2 {
                break;
            }
        }
        assert_eq!(engine.world.goal_status, 2, "Level #5 must be SOLVED (goal_status == 2) when both mixers run!");
        assert!((1..=4).contains(&engine.world.part(m1).unwrap().frame));
        assert!((1..=4).contains(&engine.world.part(m2).unwrap().frame));
    }

    #[test]
    fn test_tlev7_all_items_and_full_solution() {
        use super::game::Tim2Engine;
        use super::sim::belts_ropes::{connect_rope, free_rope_slot_at, rope_anchor_world_pos};
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        // Load Level #7 ("Lights and Solar Panels", `TLEV7.LEV`) in puzzle mode.
        engine.load_puzzle(6, true).expect("load TLEV7.LEV");
        assert_eq!(engine.world.name, "Lights and Solar Panels");

        let bin_count = |w: &super::sim::SimWorld, pt: u16| -> i32 {
            w.bin_slots.iter().filter(|s| s.part_type == pt).map(|s| s.count).sum()
        };
        assert_eq!(bin_count(&engine.world, 76), 1, "bin must contain 1 Steel Cable (76)");
        assert_eq!(bin_count(&engine.world, 25), 1, "bin must contain 1 Flashlight (25)");

        let find_part = |w: &super::sim::SimWorld, pt: u16, x: i32, y: i32| -> usize {
            w.parts
                .iter()
                .find(|p| p.part_type == pt && p.pos == (x, y))
                .unwrap_or_else(|| panic!("missing part type={pt} at ({x},{y})"))
                .id
        };
        let tt_0 = find_part(&engine.world, 139, 288, 328);
        let lamp_3 = find_part(&engine.world, 29, 339, 173);
        let tt_7 = find_part(&engine.world, 3, 112, 296);
        let motor_8 = find_part(&engine.world, 50, 423, 200);
        let flash_9 = find_part(&engine.world, 25, 486, 172);
        let solar_10 = find_part(&engine.world, 38, 411, 169);
        let motor_11 = find_part(&engine.world, 50, 257, 58);
        let solar_12 = find_part(&engine.world, 38, 187, 50);
        let conv_13 = find_part(&engine.world, 5, 264, 40);
        let lamp_14 = find_part(&engine.world, 29, 163, 39);
        let conv_17 = find_part(&engine.world, 5, 392, 152);
        let bball_19 = find_part(&engine.world, 9, 451, 120);
        let bball_20 = find_part(&engine.world, 9, 267, 8);

        // Steel Cable [5] went to bin, so TT [0] slot 1 and Lava Lamp [3] slot 0 must be free!
        assert!(engine.world.part(tt_0).unwrap().ropes[1].is_none());
        assert!(engine.world.part(lamp_3).unwrap().ropes[0].is_none());
        // Locked Rope [15] and Belts [16]/[18] must remain on the playfield!
        assert!(engine.world.part(tt_7).unwrap().ropes[1].is_some());
        assert!(engine.world.part(lamp_14).unwrap().ropes[0].is_some());

        // 1. Pre-placed chain reactions BEFORE placing bin parts.
        engine.world.begin_run();
        let mut saw_conv17_left = false;
        let mut saw_conv13_right = false;
        for _ in 0..90 {
            engine.world.step();
            if engine.world.part(conv_17).unwrap().state < 0 {
                saw_conv17_left = true;
            }
            if engine.world.part(conv_13).unwrap().state > 0 {
                saw_conv13_right = true;
            }
        }
        assert!(engine.world.part(tt_7).unwrap().frame >= 1, "Cannonball [23] must tip TT [7] to pull Lava Lamp [14] chain");
        assert_eq!(engine.world.part(lamp_14).unwrap().state, 1, "Rope [15] must turn Lava Lamp [14] ON");
        assert!((7..=21).contains(&engine.world.part(lamp_14).unwrap().frame), "Lava Lamp [14] must loop in 7..=21, got {}", engine.world.part(lamp_14).unwrap().frame);
        assert_eq!(engine.world.part(solar_12).unwrap().state, 1, "Lava Lamp [14] must light Solar Panel [12]");
        assert_ne!(engine.world.part(solar_12).unwrap().frame & 4, 0, "Solar Panel [12] must show lit frame bit");
        assert_eq!(engine.world.part(motor_11).unwrap().state, 1, "Solar Panel [12] must power Motor [11]");
        assert!(saw_conv13_right, "Motor [11] must drive Conveyor [13] RIGHT");
        assert_eq!(engine.world.part(flash_9).unwrap().state, 1, "Ball [21] must turn ON H-flipped Flashlight [9]");
        assert_eq!(engine.world.part(flash_9).unwrap().frame, 2, "Flashlight [9] must stay lit at frame 2");
        assert_eq!(engine.world.part(solar_10).unwrap().state, 1, "Flashlight [9] must light Solar Panel [10]");
        assert_ne!(engine.world.part(solar_10).unwrap().frame & 4, 0, "Solar Panel [10] must show lit frame bit");
        assert_eq!(engine.world.part(motor_8).unwrap().state, 1, "Solar Panel [10] must power flipped Motor [8]");
        assert!(saw_conv17_left, "Flipped Motor [8] must drive Conveyor [17] LEFT");
        assert!(engine.world.part(bball_19).unwrap().pos.0 < 451, "Basketball [19] must roll LEFT off Conveyor [17]");
        assert!(engine.world.part(bball_20).unwrap().pos.0 > 267, "Basketball [20] must roll RIGHT off Conveyor [13]");
        assert_eq!(engine.world.part(lamp_3).unwrap().state, 0, "Lava Lamp [3] must stay OFF without Steel Cable");
        assert_ne!(engine.world.goal_status, 2, "Level #7 must NOT be solved before placing bin parts");
        engine.world.end_run();

        // 2. Flashlight direction check on Solar Panel (38): facing AWAY must NOT light panel.
        let away_fl = engine.world.spawn_created_part(25, 380, 169, Some(true));
        if let Some(p) = engine.world.part_mut(away_fl) {
            p.flags2 |= 0x10; // left of panel [10], flipped to face LEFT (away!)
            p.state = 1;
            p.frame = 2;
        }
        engine.world.reset_part(away_fl, &engine.assets.part_anims);
        let test_panel = engine.world.spawn_created_part(38, 411, 260, Some(true));
        engine.world.reset_part(test_panel, &engine.assets.part_anims);
        if let Some(p) = engine.world.part_mut(away_fl) {
            p.pos = (375, 260);
        }
        engine.world.begin_run();
        for _ in 0..5 {
            engine.world.step();
        }
        assert_eq!(engine.world.part(test_panel).unwrap().state, 0, "Flashlight facing AWAY must NOT light Solar Panel");
        engine.world.end_run();
        engine.world.return_part_to_bin(away_fl);
        engine.world.return_part_to_bin(test_panel);

        // 3. Full Level #7 solution using ONLY real bin parts -> `goal_status == 2`!
        let fl_slot = engine.world.bin_slots.iter().position(|s| s.part_type == 25).expect("flashlight bin slot");
        let fl_6 = engine.world.spawn_part_from_bin(fl_slot, 453, 312, &engine.assets.part_anims).expect("spawn flashlight");

        let a1 = rope_anchor_world_pos(engine.world.part(tt_0).unwrap(), 1);
        let l0 = rope_anchor_world_pos(engine.world.part(lamp_3).unwrap(), 0);
        let slot_tt = free_rope_slot_at(&engine.world, tt_0, a1.0, a1.1).expect("TT0 right slot free");
        let slot_lamp = free_rope_slot_at(&engine.world, lamp_3, l0.0, l0.1).expect("lamp3 slot free");
        assert_eq!(slot_tt, 1);
        assert_eq!(slot_lamp, 0);
        let cable_slot = engine.world.bin_slots.iter().position(|s| s.part_type == 76).expect("cable bin slot");
        let _cable = connect_rope(&mut engine.world, 76, tt_0, slot_tt, &[], lamp_3, slot_lamp).expect("connect steel cable");
        engine.world.bin_slots.remove(cable_slot);

        engine.world.begin_run();
        for _ in 0..180 {
            engine.world.step();
            if engine.world.goal_status == 2 {
                break;
            }
        }
        assert_eq!(engine.world.part(fl_6).unwrap().frame, 2, "Cannonball [22] must turn on placed Flashlight [6]");
        assert_eq!(engine.world.part(flash_9).unwrap().frame, 2, "Flashlight [9] must stay lit at frame 2");
        assert_eq!(engine.world.part(lamp_3).unwrap().state, 1, "Tipping TT [0] must pull Steel Cable and turn on Lava Lamp [3]");
        assert_eq!(engine.world.part(lamp_14).unwrap().state, 1, "Lava Lamp [14] must stay on");
        assert_eq!(engine.world.goal_status, 2, "Level #7 must be SOLVED (goal_status == 2) when all 4 lights are on!");
    }

    #[test]
    fn test_batch1_ropes_buckets_cutters_springs_traps() {
        use super::game::Tim2Engine;
        use super::gfx::framebuffer::SoundEvent;
        use super::sim::belts_ropes::connect_rope;
        use super::sim::behaviors::{on_collide, on_pull_checked};

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        engine.start_workshop();

        // 1. Balloon (4): color sub-sequence pop, SFX 3004, rope detach into type 49, pull_4 force checks.
        let b_color_start = engine.world.anim_start(4, 2);
        assert!(b_color_start > 0, "balloon variant 1 must start at > 0");
        let balloon = engine.world.spawn_created_part(4, 200, 200, Some(false));
        let cleat_b = engine.world.spawn_created_part(23, 216, 300, Some(true));
        if let Some(p) = engine.world.part_mut(balloon) {
            p.frame = b_color_start;
            p.saved_frame = b_color_start;
            p.force = 200;
        }
        engine.world.reset_part(balloon, &engine.assets.part_anims);
        let rope_b = connect_rope(&mut engine.world, 10, balloon, 0, &[], cleat_b, 0).expect("balloon rope");
        // pull_4: slack returns false; normal puller needs force >= 2 * target.force.
        assert!(!on_pull_checked(&mut engine.world, cleat_b, balloon, 0, 1, 10, 0));
        assert!(on_pull_checked(&mut engine.world, cleat_b, balloon, 0, 2, 10, 399));
        assert!(!on_pull_checked(&mut engine.world, cleat_b, balloon, 0, 2, 10, 400));
        // Pop balloon -> SFX 3004, spawns type 49 rope end, hides at end of its own sub-sequence.
        engine.world.begin_run();
        if let Some(p) = engine.world.part_mut(balloon) {
            p.state = 1;
        }
        engine.world.sound_queue.clear();
        engine.world.step();
        assert!(
            engine.world.sound_queue.iter().any(|e| matches!(e, SoundEvent::PlaySfx(3004))),
            "balloon pop must play SFX 3004"
        );
        assert!(engine.world.part(balloon).unwrap().ropes[0].is_none(), "popped balloon must detach rope");
        let new_first = engine.world.part(rope_b).unwrap().ropes[0].as_ref().unwrap().first.unwrap();
        assert_eq!(engine.world.part(new_first).unwrap().part_type, 49, "detached rope end must be type 49");
        for _ in 0..20 {
            engine.world.step();
            if (engine.world.part(balloon).unwrap().flags2 & 0x2000) != 0 {
                break;
            }
        }
        let bf = engine.world.part(balloon).unwrap();
        assert_ne!(bf.flags2 & 0x2000, 0, "balloon variant must hide after finishing its pop sequence");
        let next_color = engine.world.anim_start(4, 4);
        assert!(bf.frame < next_color, "balloon variant must stay inside its own sub-sequence ({} < {})", bf.frame, next_color);
        engine.world.end_run();
        engine.world.return_part_to_bin(balloon);
        engine.world.return_part_to_bin(cleat_b);
        engine.world.return_part_to_bin(rope_b);

        // 2. Wicker Basket (11) & Bucket (17): mass accumulation + pull_11/pull_17.
        let basket = engine.world.spawn_created_part(11, 100, 200, Some(false));
        let bucket = engine.world.spawn_created_part(17, 250, 200, Some(false));
        let bball = engine.world.spawn_created_part(0, 258, 208, Some(false));
        let puller = engine.world.spawn_created_part(9, 100, 100, Some(false));
        let base_bucket_mass = engine.world.part(bucket).unwrap().mass;
        let ball_mass = engine.world.part(bball).unwrap().mass;
        if let Some(p) = engine.world.part_mut(basket) {
            p.force = 100;
        }
        let y_before = engine.world.part(basket).unwrap().pos.1;
        assert!(on_pull_checked(&mut engine.world, puller, basket, 0, 2, 10, 199));
        assert!(!on_pull_checked(&mut engine.world, puller, basket, 0, 2, 10, 200));
        assert_eq!(engine.world.part(basket).unwrap().pos.1, y_before - 20, "pull_11 must lift basket by 20px");
        engine.world.begin_run();
        engine.world.step();
        let combined_mass = engine.world.part(bucket).unwrap().mass;
        assert_eq!(
            combined_mass,
            (base_bucket_mass + ball_mass).min(32000),
            "bucket (17) must accumulate carried ball mass"
        );
        engine.world.end_run();
        engine.world.return_part_to_bin(basket);
        engine.world.return_part_to_bin(bucket);
        engine.world.return_part_to_bin(bball);
        engine.world.return_part_to_bin(puller);

        // 3. Boat Cleat (23): V-flip anchor + idle blink animation.
        let cleat = engine.world.spawn_created_part(23, 150, 150, Some(true));
        engine.world.reset_part(cleat, &engine.assets.part_anims);
        assert_eq!(engine.world.part(cleat).unwrap().anchors[0], (14, 7));
        assert!(engine.world.flip_part(cleat, 1, &engine.assets.part_anims));
        assert_eq!(engine.world.part(cleat).unwrap().anchors[0], (14, 8));
        if let Some(p) = engine.world.part_mut(cleat) {
            p.timer = 1;
        }
        engine.world.begin_run();
        engine.world.step();
        assert_eq!(engine.world.part(cleat).unwrap().frame, 1, "cleat (23) must trigger idle blink");
        engine.world.end_run();
        engine.world.return_part_to_bin(cleat);

        // 4. Boxing Glove (35): top hit ignored, back hit punches horizontally, outline switches, wakes Flint (78).
        let glove = engine.world.spawn_created_part(35, 300, 200, Some(true));
        engine.world.reset_part(glove, &engine.assets.part_anims);
        let top_ball = engine.world.spawn_created_part(0, 310, 160, Some(false));
        engine.world.reset_part(top_ball, &engine.assets.part_anims);
        let flint = engine.world.spawn_created_part(78, 250, 200, Some(true));
        engine.world.reset_part(flint, &engine.assets.part_anims);
        let target_ball = engine.world.spawn_created_part(9, 255, 200, Some(false));
        engine.world.reset_part(target_ball, &engine.assets.part_anims);
        let vcoords = |world: &super::sim::SimWorld, id: usize| -> Vec<(i32, i32, i32)> {
            world.part(id).unwrap().vertices.iter().map(|v| (v.x, v.y, v.angle)).collect()
        };
        let retracted_v = vcoords(&engine.world, glove);
        on_collide(&mut engine.world, top_ball, glove, 0, 0x0000);
        assert_eq!(engine.world.part(glove).unwrap().state, 0, "top hit must NOT trigger boxing glove (35)");
        on_collide(&mut engine.world, top_ball, glove, 2, 0xC000);
        assert_eq!(engine.world.part(glove).unwrap().state, 1, "back button hit (0xC000) must trigger glove (35)");
        engine.world.begin_run();
        for _ in 0..15 {
            engine.world.step();
        }
        let extended_v = vcoords(&engine.world, glove);
        assert_ne!(extended_v, retracted_v, "extended glove (35) must switch outline");
        assert!(engine.world.part(target_ball).unwrap().vel.0 < 0, "glove must punch left");
        assert_eq!(engine.world.part(flint).unwrap().state, 1, "glove must activate flint & tinder (78)");
        engine.world.end_run();
        // Also verify H-flipped trigger angle 0x4000.
        assert!(engine.world.flip_part(glove, 1, &engine.assets.part_anims));
        if let Some(p) = engine.world.part_mut(glove) {
            p.state = 0;
        }
        on_collide(&mut engine.world, top_ball, glove, 2, 0xC000);
        assert_eq!(engine.world.part(glove).unwrap().state, 0, "flipped glove must ignore 0xC000");
        on_collide(&mut engine.world, top_ball, glove, 6, 0x4000);
        assert_eq!(engine.world.part(glove).unwrap().state, 1, "flipped glove must trigger on 0x4000");
        engine.world.return_part_to_bin(glove);
        engine.world.return_part_to_bin(top_ball);
        engine.world.return_part_to_bin(flint);
        engine.world.return_part_to_bin(target_ball);

        // 5. Hedge Trimmers (37) & Tin Snips (77): handle closes blades, tip pops balloon, cuts rope/cable into type 49.
        let shears = engine.world.spawn_created_part(37, 200, 200, Some(true));
        engine.world.reset_part(shears, &engine.assets.part_anims);
        let snips = engine.world.spawn_created_part(77, 400, 200, Some(true));
        engine.world.reset_part(snips, &engine.assets.part_anims);
        let test_bln = engine.world.spawn_created_part(4, 240, 200, Some(false));
        engine.world.reset_part(test_bln, &engine.assets.part_anims);
        let r_top1 = engine.world.spawn_created_part(23, 240, 150, Some(true));
        engine.world.reset_part(r_top1, &engine.assets.part_anims);
        let r_bot1 = engine.world.spawn_created_part(23, 240, 260, Some(true));
        engine.world.reset_part(r_bot1, &engine.assets.part_anims);
        let rope1 = connect_rope(&mut engine.world, 10, r_top1, 0, &[], r_bot1, 0).expect("rope1");
        let c_top1 = engine.world.spawn_created_part(23, 250, 150, Some(true));
        engine.world.reset_part(c_top1, &engine.assets.part_anims);
        let c_bot1 = engine.world.spawn_created_part(23, 250, 260, Some(true));
        engine.world.reset_part(c_bot1, &engine.assets.part_anims);
        let cable1 = connect_rope(&mut engine.world, 76, c_top1, 0, &[], c_bot1, 0).expect("cable1");
        let c_top2 = engine.world.spawn_created_part(23, 440, 150, Some(true));
        engine.world.reset_part(c_top2, &engine.assets.part_anims);
        let c_bot2 = engine.world.spawn_created_part(23, 440, 260, Some(true));
        engine.world.reset_part(c_bot2, &engine.assets.part_anims);
        let cable2 = connect_rope(&mut engine.world, 76, c_top2, 0, &[], c_bot2, 0).expect("cable2");
        // Tip (edge 3) pops balloon without closing handles.
        on_collide(&mut engine.world, test_bln, shears, 3, 0);
        assert_eq!(engine.world.part(test_bln).unwrap().state, 1, "shear tip (edge 3) must pop balloon");
        assert_eq!(engine.world.part(shears).unwrap().state, 0, "shear tip hit must not close handles");
        // Handle (edge 0) triggers cut on both.
        let shears_open_v = vcoords(&engine.world, shears);
        on_collide(&mut engine.world, r_bot1, shears, 0, 0);
        on_collide(&mut engine.world, c_bot2, snips, 0, 0);
        assert_eq!(engine.world.part(shears).unwrap().state, 1);
        assert_eq!(engine.world.part(snips).unwrap().state, 1);
        engine.world.begin_run();
        for _ in 0..4 {
            engine.world.step();
        }
        assert_ne!(vcoords(&engine.world, shears), shears_open_v, "closed shears must switch outline");
        let r1_last = engine.world.part(rope1).unwrap().ropes[0].as_ref().unwrap().last.unwrap();
        assert_eq!(engine.world.part(r1_last).unwrap().part_type, 49, "shears (37) must cut rope (10) into type 49");
        let c1_last = engine.world.part(cable1).unwrap().ropes[0].as_ref().unwrap().last.unwrap();
        assert_eq!(c1_last, c_bot1, "shears (37) must NOT cut steel cable (76)");
        let c2_last = engine.world.part(cable2).unwrap().ropes[0].as_ref().unwrap().last.unwrap();
        assert_eq!(engine.world.part(c2_last).unwrap().part_type, 49, "tin snips (77) must cut steel cable (76) into type 49");
        engine.world.end_run();
        for id in [shears, snips, test_bln, r_top1, r_bot1, c_top1, c_bot1, c_top2, c_bot2, rope1, cable1, cable2] {
            engine.world.return_part_to_bin(id);
        }

        // 6. Springboard (39): top hit bounces upward with -|vy| - 0x800 and animates to anim_start(39, 4).
        let spring = engine.world.spawn_created_part(39, 200, 260, Some(true));
        engine.world.reset_part(spring, &engine.assets.part_anims);
        let sball = engine.world.spawn_created_part(9, 210, 220, Some(false));
        engine.world.reset_part(sball, &engine.assets.part_anims);
        if let Some(p) = engine.world.part_mut(sball) {
            p.vel = (0, 0x400);
            p.flags2 &= !0x1000;
        }
        let bounce_ok = on_collide(&mut engine.world, sball, spring, 0, 0);
        assert!(!bounce_ok, "springboard (39) top hit handles bounce itself");
        assert_eq!(engine.world.part(sball).unwrap().vel.1, -0xC00, "springboard launch velocity must be -|vy| - 0x800");
        assert_eq!(engine.world.part(spring).unwrap().state, 1);
        let end39 = engine.world.anim_start(39, 4);
        if let Some(p) = engine.world.part_mut(sball) {
            p.pos = (50, 50);
            p.sync_fixed_from_pos();
        }
        engine.world.begin_run();
        for _ in 0..(end39 + 2) {
            engine.world.step();
        }
        assert_eq!(engine.world.part(spring).unwrap().frame, end39, "springboard must animate to anim_start(39, 4)");
        assert_eq!(engine.world.part(spring).unwrap().state, 0);
        engine.world.end_run();
        engine.world.return_part_to_bin(spring);
        engine.world.return_part_to_bin(sball);

        // 7. Thumb Tack (53): sharp point only pops balloons; 4 orientations pick distinct outlines.
        let tack = engine.world.spawn_created_part(53, 200, 200, Some(true));
        engine.world.reset_part(tack, &engine.assets.part_anims);
        let t_bln = engine.world.spawn_created_part(4, 200, 160, Some(false));
        engine.world.reset_part(t_bln, &engine.assets.part_anims);
        // Blunt edge (edge != 2) or non-vertex hit must NOT pop.
        on_collide(&mut engine.world, t_bln, tack, 0, 0x0000);
        assert_eq!(engine.world.part(t_bln).unwrap().state, 0, "blunt tack edge must NOT pop balloon");
        if let Some(p) = engine.world.part_mut(t_bln) {
            p.flags2 &= !0x1000;
        }
        on_collide(&mut engine.world, t_bln, tack, 2, 0x0000);
        assert_eq!(engine.world.part(t_bln).unwrap().state, 0, "tack without vertex flag (0x1000) must NOT pop balloon");
        // Orientation 0 (ANGLES_53[0] = 0x4000): sharp point hit with vertex flag pops!
        if let Some(p) = engine.world.part_mut(t_bln) {
            p.flags2 |= 0x1000;
        }
        on_collide(&mut engine.world, t_bln, tack, 2, 0x0000);
        assert_eq!(engine.world.part(t_bln).unwrap().state, 1, "sharp tack point must pop balloon");
        let v0 = vcoords(&engine.world, tack);
        assert!(engine.world.flip_part(tack, 15, &engine.assets.part_anims));
        let v1 = vcoords(&engine.world, tack);
        assert_ne!(v0, v1, "rotated tack (53) must pick a different outline");
        engine.world.return_part_to_bin(tack);
        engine.world.return_part_to_bin(t_bln);

        // 8. Pinball Bumper (64): radial launch at speed 0x1C00 and flash 0 -> 1 -> 0.
        let bumper = engine.world.spawn_created_part(64, 200, 200, Some(true));
        engine.world.reset_part(bumper, &engine.assets.part_anims);
        let pball = engine.world.spawn_created_part(43, 200, 160, Some(false));
        engine.world.reset_part(pball, &engine.assets.part_anims);
        assert!(!on_collide(&mut engine.world, pball, bumper, 0, 0));
        let pv = engine.world.part(pball).unwrap().vel;
        let spd = ((pv.0 as f64).hypot(pv.1 as f64)).round() as i32;
        assert!((spd - 0x1C00).abs() <= 64, "bumper (64) must launch near 0x1C00, got {}", spd);
        engine.world.begin_run();
        engine.world.step();
        assert_eq!(engine.world.part(bumper).unwrap().frame, 1, "bumper must flash frame 1");
        engine.world.step();
        assert_eq!(engine.world.part(bumper).unwrap().frame, 0, "bumper must return to frame 0");
        engine.world.end_run();
        engine.world.return_part_to_bin(bumper);
        engine.world.return_part_to_bin(pball);

        // 9. Boxes (71): outline matches frame; frame 4 renders cleanly on layer 0.
        let bx = engine.world.spawn_created_part(71, 300, 300, Some(true));
        if let Some(p) = engine.world.part_mut(bx) {
            p.frame = 4;
            p.saved_frame = 4;
        }
        engine.world.reset_part(bx, &engine.assets.part_anims);
        let mut rgba = vec![0u8; 640 * 480 * 4];
        engine.render(&mut rgba);
        engine.world.return_part_to_bin(bx);

        // 10. Type 72: animates to last_f and updates anchor along ANCHORS_72.
        let p72 = engine.world.spawn_created_part(72, 120, 120, Some(false));
        engine.world.reset_part(p72, &engine.assets.part_anims);
        let a0 = engine.world.part(p72).unwrap().anchors[0];
        engine.world.begin_run();
        for _ in 0..8 {
            engine.world.step();
        }
        let a1 = engine.world.part(p72).unwrap().anchors[0];
        assert!(engine.world.part(p72).unwrap().frame >= 1, "type 72 must advance animation");
        assert_ne!(a0, a1, "type 72 anchor must follow animation");
        engine.world.end_run();
        engine.world.return_part_to_bin(p72);

        // 11. Trap Door (73): ignores light mass <= 100, opens on mass > 100, animates & switches outline.
        let td = engine.world.spawn_created_part(73, 200, 200, Some(true));
        engine.world.reset_part(td, &engine.assets.part_anims);
        let light = engine.world.spawn_created_part(9, 210, 160, Some(false));
        engine.world.reset_part(light, &engine.assets.part_anims);
        if let Some(p) = engine.world.part_mut(light) {
            p.mass = 100;
        }
        on_collide(&mut engine.world, light, td, 0, 0);
        assert_eq!(engine.world.part(td).unwrap().state, 0, "trap door must ignore mass <= 100");
        let heavy = engine.world.spawn_created_part(0, 210, 160, Some(false));
        engine.world.reset_part(heavy, &engine.assets.part_anims);
        if let Some(p) = engine.world.part_mut(heavy) {
            p.mass = 150;
        }
        let closed_v = vcoords(&engine.world, td);
        on_collide(&mut engine.world, heavy, td, 0, 0);
        assert_eq!(engine.world.part(td).unwrap().state, 1, "trap door must open on mass > 100");
        engine.world.begin_run();
        let below = engine.world.spawn_created_part(9, 210, 220, Some(false));
        for _ in 0..8 {
            engine.world.step();
        }
        assert_ne!(vcoords(&engine.world, td), closed_v, "open trap door must switch outline");
        assert!(engine.world.part(td).unwrap().frame >= 2, "trap door must animate open");
        assert!(engine.world.part(below).unwrap().pos.1 > 220, "trap door must kick objects below");
        engine.world.end_run();
        engine.world.return_part_to_bin(below);
        engine.world.return_part_to_bin(td);
        engine.world.return_part_to_bin(light);
        engine.world.return_part_to_bin(heavy);

        // 12. Leaky Bucket (108): initializes span_b[0], decrements while animating, adds span_b >> 1 to mass.
        let lb = engine.world.spawn_created_part(108, 300, 180, Some(false));
        let full_start = engine.world.anim_start(108, 9);
        if let Some(p) = engine.world.part_mut(lb) {
            p.frame = full_start;
            p.saved_frame = full_start;
            p.span_b[0] = 0;
        }
        engine.world.reset_part(lb, &engine.assets.part_anims);
        assert_eq!(engine.world.part(lb).unwrap().span_b[0], 800, "leaky bucket full tier must init span_b = 800");
        let base_lb_mass = engine.world.part_types[108].mass;
        engine.world.begin_run();
        for _ in 0..5 {
            engine.world.step();
        }
        let lb_p = engine.world.part(lb).unwrap();
        assert_eq!(lb_p.span_b[0], 795, "leaky bucket must decrement span_b by 1 per tick");
        // DOS `_step_machine` runs `_accumulate_mass` before `_move_part` (`update_108`),
        // so after 5 ticks (`span_b` 800 -> 795) mass reflects tick 5's pre-decrement `span_b` (796).
        assert_eq!(lb_p.mass, base_lb_mass + (796 >> 1), "leaky bucket mass must include pre-decrement span_b >> 1");
        engine.render(&mut rgba);
        engine.world.end_run();
        engine.world.return_part_to_bin(lb);
    }

    #[test]
    fn test_batch2_pipes_pinball_pool_gadgets() {
        use super::game::Tim2Engine;
        use super::gfx::framebuffer::SoundEvent;
        use super::sim::belts_ropes::connect_rope;
        use super::sim::behaviors::on_collide;

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        engine.start_workshop();

        let vcoords = |world: &super::sim::SimWorld, id: usize| -> Vec<(i32, i32)> {
            world.part(id).unwrap().vertices.iter().map(|v| (v.x, v.y)).collect()
        };

        // 1. Curved Pipe Wall (47): 0 -> 2 -> 3 -> 1 -> 0 with distinct outlines.
        let cw = engine.world.spawn_created_part(47, 100, 100, Some(true));
        engine.world.reset_part(cw, &engine.assets.part_anims);
        let cw0 = vcoords(&engine.world, cw);
        assert!(engine.world.flip_part(cw, 15, &engine.assets.part_anims));
        assert_eq!(engine.world.part(cw).unwrap().frame, 2);
        let cw2 = vcoords(&engine.world, cw);
        assert_ne!(cw0, cw2, "curved pipe wall (47) outline must change on rotate");
        assert!(engine.world.flip_part(cw, 15, &engine.assets.part_anims));
        assert_eq!(engine.world.part(cw).unwrap().frame, 3);
        assert!(engine.world.flip_part(cw, 15, &engine.assets.part_anims));
        assert_eq!(engine.world.part(cw).unwrap().frame, 1);
        assert!(engine.world.flip_part(cw, 15, &engine.assets.part_anims));
        assert_eq!(engine.world.part(cw).unwrap().frame, 0);
        engine.world.return_part_to_bin(cw);

        // 2. Pool Ball (63): zero gravity & smooth damping.
        let pb = engine.world.spawn_created_part(63, 200, 200, Some(false));
        engine.world.reset_part(pb, &engine.assets.part_anims);
        engine.world.begin_run();
        if let Some(p) = engine.world.part_mut(pb) {
            p.vel = (0x1000, 0);
        }
        engine.world.step();
        let pb_after = engine.world.part(pb).unwrap();
        assert_eq!(pb_after.vel.1, 0, "pool ball (63) must have zero gravity");
        assert_eq!(pb_after.vel.0, 0x1000 - (0x1000 >> 8) - 8, "pool ball (63) exact DOS damping");
        engine.world.end_run();
        engine.world.return_part_to_bin(pb);

        // 3. Pool Wall (118): exact inset_vertices for horizontal/vertical normal & V-flipped.
        let pw = engine.world.spawn_created_part(118, 100, 100, Some(true));
        if let Some(p) = engine.world.part_mut(pw) {
            p.size = (64, 32);
            p.default_size = p.size;
            p.flags2 &= !0x20;
        }
        engine.world.reset_part(pw, &engine.assets.part_anims);
        assert_eq!(vcoords(&engine.world, pw), vec![(0, 0), (63, 0), (63, 28), (0, 28)]);
        if let Some(p) = engine.world.part_mut(pw) {
            p.flags2 |= 0x20;
        }
        engine.world.reset_part(pw, &engine.assets.part_anims);
        assert_eq!(vcoords(&engine.world, pw), vec![(0, 3), (63, 3), (63, 31), (0, 31)]);
        if let Some(p) = engine.world.part_mut(pw) {
            p.size = (32, 64);
            p.default_size = p.size;
            p.flags2 &= !0x20;
        }
        engine.world.reset_part(pw, &engine.assets.part_anims);
        assert_eq!(vcoords(&engine.world, pw), vec![(0, 0), (28, 0), (28, 63), (0, 63)]);
        if let Some(p) = engine.world.part_mut(pw) {
            p.flags2 |= 0x20;
        }
        engine.world.reset_part(pw, &engine.assets.part_anims);
        assert_eq!(vcoords(&engine.world, pw), vec![(3, 0), (31, 0), (31, 63), (3, 63)]);
        engine.world.return_part_to_bin(pw);

        // 4. Pipe Network (97 -> 57 -> 88 -> 98): 8 vertices, traversal, powered exit, tethered/oversized guards.
        let p97 = engine.world.spawn_created_part(97, 100, 100, Some(true));
        if let Some(p) = engine.world.part_mut(p97) {
            p.size = (64, 38);
            p.default_size = (64, 38);
        }
        engine.world.reset_part(p97, &engine.assets.part_anims);
        assert_eq!(engine.world.part(p97).unwrap().vertices.len(), 8, "straight pipe (97) must have 8 vertices");
        // Elbow (57) frame 0: enters right (dir 0) at (0,0), exits down (dir 2) at (32,64).
        let p57 = engine.world.spawn_created_part(57, 164, 100, Some(true));
        if let Some(p) = engine.world.part_mut(p57) {
            p.frame = 0;
            p.saved_frame = 0;
        }
        engine.world.reset_part(p57, &engine.assets.part_anims);
        // Accelerator Tube (88) vertical downward at (196, 164), exit (196, 164 + h).
        let p88 = engine.world.spawn_created_part(88, 196, 164, Some(true));
        let split88 = engine.world.anim_start(88, 21).max(1);
        if let Some(p) = engine.world.part_mut(p88) {
            p.frame = 0;
            p.saved_frame = 0;
            p.flags2 &= !0x30;
        }
        engine.world.reset_part(p88, &engine.assets.part_anims);
        let p88_sz = engine.world.part(p88).unwrap().size;
        assert_eq!(p88_sz, (40, 48), "vertical accelerator tube (88) must keep size (40, 48)");
        let p88_h = p88_sz.1;
        // Cross (98) entry dir 2 at (16,0) -> place at (180, 164 + p88_h).
        let p98 = engine.world.spawn_created_part(98, 180, 164 + p88_h, Some(true));
        engine.world.reset_part(p98, &engine.assets.part_anims);

        let small_ball = engine.world.spawn_created_part(43, 90, 104, Some(false));
        engine.world.reset_part(small_ball, &engine.assets.part_anims);
        // Side wall (edge 2) must bounce instead of entering pipe.
        assert!(on_collide(&mut engine.world, small_ball, p97, 2, 0));
        // Open mouth (edge 0) traverses entire 97 -> 57 -> 88 -> 98 chain!
        assert!(!on_collide(&mut engine.world, small_ball, p97, 0, 0));
        let sb = engine.world.part(small_ball).unwrap();
        assert_ne!(sb.flags3 & 0x4000, 0, "ball must be in-transit inside pipe (flags3 & 0x4000)");
        assert_eq!(sb.vel, (0, 0x2000), "powered pipe exit must set downward speed 0x2000");
        // Verify in-pipe countdown clears flags3 & 0x4000 after stepping (src/motion.asm:L1e25).
        engine.world.begin_run();
        let mut exited_pipe = false;
        for _ in 0..40 {
            if let Some(p) = engine.world.part_mut(small_ball) {
                p.flags |= 8;
            }
            engine.world.step();
            if (engine.world.part(small_ball).unwrap().flags3 & 0x4000) == 0 {
                exited_pipe = true;
                break;
            }
        }
        engine.world.end_run();
        assert!(exited_pipe, "ball must exit pipe when span_b[0] counts down to 0");

        // Oversized ball entering elbow gets trapped (flags2 |= 0x2000).
        let big_ball = engine.world.spawn_created_part(0, 90, 104, Some(false));
        engine.world.reset_part(big_ball, &engine.assets.part_anims);
        if let Some(p) = engine.world.part_mut(big_ball) {
            p.default_size = (44, 44);
        }
        assert!(!on_collide(&mut engine.world, big_ball, p97, 0, 0));
        assert_ne!(engine.world.part(big_ball).unwrap().flags2 & 0x2000, 0, "oversized ball must jam in elbow");

        // Tethered ball is refused entry into pipes.
        let tethered = engine.world.spawn_created_part(4, 90, 104, Some(false));
        engine.world.reset_part(tethered, &engine.assets.part_anims);
        let anchor_c = engine.world.spawn_created_part(23, 50, 104, Some(true));
        engine.world.reset_part(anchor_c, &engine.assets.part_anims);
        let tether_r = connect_rope(&mut engine.world, 10, tethered, 0, &[], anchor_c, 0).expect("tether");
        assert!(on_collide(&mut engine.world, tethered, p97, 0, 0), "tethered part must not enter pipe");

        // Accelerator Tube (88) animation must stay strictly within its vertical half (< split88).
        engine.world.begin_run();
        for _ in 0..(split88 + 5) {
            engine.world.step();
            assert!(
                engine.world.part(p88).unwrap().frame < split88,
                "vertical accelerator tube (88) must never cross into horizontal frames"
            );
        }
        engine.world.end_run();
        for id in [p97, p57, p88, p98, small_ball, big_ball, tethered, anchor_c, tether_r] {
            engine.world.return_part_to_bin(id);
        }

        // 5. Pinball Flipper (116): unflipped flicks LEFT+up; H-flipped mirrors edge & flicks RIGHT+up; flashes 0->1->0.
        let flp = engine.world.spawn_created_part(116, 200, 200, Some(true));
        engine.world.reset_part(flp, &engine.assets.part_anims);
        let b_f1 = engine.world.spawn_created_part(43, 210, 180, Some(false));
        engine.world.reset_part(b_f1, &engine.assets.part_anims);
        assert!(!on_collide(&mut engine.world, b_f1, flp, 0, 0));
        assert!(engine.world.part(b_f1).unwrap().vel.0 < 0 && engine.world.part(b_f1).unwrap().vel.1 < 0, "unflipped flipper must flick left+up");
        engine.world.begin_run();
        engine.world.step();
        assert_eq!(engine.world.part(flp).unwrap().frame, 1);
        engine.world.step();
        assert_eq!(engine.world.part(flp).unwrap().frame, 0);
        engine.world.end_run();
        assert!(engine.world.flip_part(flp, 1, &engine.assets.part_anims));
        let vc116 = engine.world.part(flp).unwrap().vertices.len() as i32;
        let flipped_top = (vc116 - 2) % vc116;
        assert!(!on_collide(&mut engine.world, b_f1, flp, flipped_top, 0));
        assert!(engine.world.part(b_f1).unwrap().vel.0 > 0 && engine.world.part(b_f1).unwrap().vel.1 < 0, "H-flipped flipper must flick right+up");
        engine.world.return_part_to_bin(flp);
        engine.world.return_part_to_bin(b_f1);

        // 6. Pool Cue (117): back-butt trigger, stays in its 7-frame orientation, raycasts pool ball at ~0x1C00.
        let cue = engine.world.spawn_created_part(117, 200, 200, Some(true));
        engine.world.reset_part(cue, &engine.assets.part_anims);
        let target_pb = engine.world.spawn_created_part(63, 270, 224, Some(false));
        engine.world.reset_part(target_pb, &engine.assets.part_anims);
        // Back butt angle rejected (0x8000 for orient 0 where ANGLES_117[0] == 0).
        on_collide(&mut engine.world, target_pb, cue, 0, 0x8000);
        assert_eq!(engine.world.part(cue).unwrap().state, 0, "front hit must not trigger pool cue (117)");
        on_collide(&mut engine.world, target_pb, cue, 0, 0x0000);
        assert_eq!(engine.world.part(cue).unwrap().state, 1, "back hit must trigger pool cue (117)");
        engine.world.begin_run();
        for _ in 0..10 {
            engine.world.step();
        }
        let cp = engine.world.part(cue).unwrap();
        assert_eq!(cp.frame, 6, "pool cue (117) must stop at frame 6 inside its orientation");
        assert_eq!(cp.state, 0);
        let tpv = engine.world.part(target_pb).unwrap().vel;
        let spd = (tpv.0 as f64).hypot(tpv.1 as f64);
        assert!(spd > 0x1000 as f64, "pool cue raycast must launch pool ball, got vel={:?}", tpv);
        engine.world.end_run();
        engine.world.return_part_to_bin(cue);
        engine.world.return_part_to_bin(target_pb);

        // 7. Pool Pocket (119): ignores side edge, swallows on edge 0, frame += 8, reset uses frame % 8.
        let pkt = engine.world.spawn_created_part(119, 300, 300, Some(true));
        if let Some(p) = engine.world.part_mut(pkt) {
            p.frame = 2;
            p.saved_frame = 2;
        }
        engine.world.reset_part(pkt, &engine.assets.part_anims);
        let pv0 = vcoords(&engine.world, pkt);
        let pkb = engine.world.spawn_created_part(63, 300, 290, Some(false));
        engine.world.reset_part(pkb, &engine.assets.part_anims);
        on_collide(&mut engine.world, pkb, pkt, 2, 0);
        assert_eq!(engine.world.part(pkb).unwrap().flags2 & 0x2000, 0, "pocket side edge must not swallow");
        on_collide(&mut engine.world, pkb, pkt, 0, 0);
        assert_ne!(engine.world.part(pkb).unwrap().flags2 & 0x2000, 0, "pocket edge 0 must swallow ball");
        assert_eq!(engine.world.part(pkt).unwrap().frame, 10, "filled pocket must advance frame += 8");
        engine.world.reset_part(pkt, &engine.assets.part_anims);
        assert_eq!(vcoords(&engine.world, pkt), pv0, "reset_119 must map frame % 8 to original outline");
        engine.world.return_part_to_bin(pkt);
        engine.world.return_part_to_bin(pkb);

        // 8. Message Computer (136): defaults to 'A', ignores non-0 edge, edge 0 sets state=1, frame=1, SFX 0xC40.
        let comp = engine.world.spawn_created_part(136, 150, 250, Some(true));
        engine.world.reset_part(comp, &engine.assets.part_anims);
        assert_eq!(engine.world.part(comp).unwrap().span_a[0], b'A' as i32);
        let cball = engine.world.spawn_created_part(9, 155, 220, Some(false));
        on_collide(&mut engine.world, cball, comp, 2, 0);
        assert_eq!(engine.world.part(comp).unwrap().state, 0, "computer must ignore non-0 edge");
        engine.world.sound_queue.clear();
        on_collide(&mut engine.world, cball, comp, 0, 0);
        let cp = engine.world.part(comp).unwrap();
        assert_eq!((cp.state, cp.frame), (1, 1));
        assert!(engine.world.sound_queue.iter().any(|e| matches!(e, SoundEvent::PlaySfx(0xC40))));
        engine.world.return_part_to_bin(comp);
        engine.world.return_part_to_bin(cball);

        // 9. Egg Timer (137): top edge starts countdown, outline swaps, rings 0xC41, punches ball & activates Flint (78).
        let timer = engine.world.spawn_created_part(137, 200, 200, Some(true));
        engine.world.reset_part(timer, &engine.assets.part_anims);
        let t_idle_v = vcoords(&engine.world, timer);
        let t_shelf = engine.world.spawn_created_part(1, 248, 242, Some(true));
        if let Some(p) = engine.world.part_mut(t_shelf) {
            p.size = (64, 16);
        }
        engine.world.reset_part(t_shelf, &engine.assets.part_anims);
        let t_ball = engine.world.spawn_created_part(9, 255, 210, Some(false));
        engine.world.reset_part(t_ball, &engine.assets.part_anims);
        let t_flint = engine.world.spawn_created_part(78, 260, 216, Some(true));
        engine.world.reset_part(t_flint, &engine.assets.part_anims);
        on_collide(&mut engine.world, t_ball, timer, 2, 0);
        assert_eq!(engine.world.part(timer).unwrap().state, 0, "egg timer must ignore side edge");
        engine.world.sound_queue.clear();
        on_collide(&mut engine.world, t_ball, timer, 0, 0);
        assert_eq!(engine.world.part(timer).unwrap().state, 1);
        assert!(engine.world.sound_queue.iter().any(|e| matches!(e, SoundEvent::PlaySfx(0xCA5))));
        assert_ne!(vcoords(&engine.world, timer), t_idle_v, "triggered egg timer must switch outline");
        engine.world.sound_queue.clear();
        engine.world.begin_run();
        let mut saw_ring = false;
        for _ in 0..320 {
            engine.world.step();
            if engine.world.sound_queue.iter().any(|e| matches!(e, SoundEvent::PlaySfx(0xC41))) {
                saw_ring = true;
            }
            if engine.world.part(t_flint).unwrap().state != 0 {
                break;
            }
        }
        assert!(saw_ring, "egg timer (137) must play tick/ring SFX 0xC41 during countdown");
        assert_eq!(engine.world.part(t_flint).unwrap().state, 1, "egg timer arm must activate flint (78)");
        assert!(engine.world.part(t_ball).unwrap().vel.0 > 0, "egg timer arm must punch ball right");
        engine.world.end_run();
        engine.world.return_part_to_bin(timer);
        engine.world.return_part_to_bin(t_shelf);
        engine.world.return_part_to_bin(t_ball);
        engine.world.return_part_to_bin(t_flint);
    }

    #[test]
    fn test_batch3_gears_motors_lasers_electric() {
        use super::game::Tim2Engine;
        use super::sim::belts_ropes::{attach_socket, connect_belt, connect_rope};
        use super::sim::behaviors::{mixer_idle_frames, on_collide, on_pull_checked};

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        engine.start_workshop();

        // 1. Mouse Motor (6): bump activates span_a=100, drives belt partner +/-2, stops after 100 ticks.
        let mouse = engine.world.spawn_created_part(6, 100, 100, Some(true));
        engine.world.reset_part(mouse, &engine.assets.part_anims);
        let conv = engine.world.spawn_created_part(5, 160, 100, Some(true));
        engine.world.reset_part(conv, &engine.assets.part_anims);
        let mbelt = connect_belt(&mut engine.world, mouse, conv).expect("mouse-conv belt");
        on_collide(&mut engine.world, conv, mouse, 0, 0);
        assert_eq!(engine.world.part(mouse).unwrap().span_a[0], 100);
        engine.world.begin_run();
        engine.world.step();
        assert_eq!(engine.world.part(conv).unwrap().state, 2, "mouse motor (6) must drive belt partner at 2x");
        for _ in 0..101 {
            engine.world.step();
        }
        assert_eq!(engine.world.part(mouse).unwrap().state, 0, "mouse motor (6) must stop after 100 ticks");
        engine.world.end_run();
        // Curie Cat (12) proximity wakes mouse motor.
        let cat = engine.world.spawn_created_part(12, 110, 110, Some(false));
        engine.world.reset_part(cat, &engine.assets.part_anims);
        engine.world.begin_run();
        engine.world.step();
        assert_eq!(engine.world.part(mouse).unwrap().state, 1, "cat (12) proximity must wake mouse motor (6)");
        engine.world.end_run();
        for id in [mouse, conv, mbelt, cat] {
            engine.world.return_part_to_bin(id);
        }

        // 2. Jack-in-the-Box (13): winds across revolutions before popping & launching ball diagonally.
        let jack = engine.world.spawn_created_part(13, 200, 200, Some(true));
        engine.world.reset_part(jack, &engine.assets.part_anims);
        let jball = engine.world.spawn_created_part(9, 202, 168, Some(false));
        engine.world.reset_part(jball, &engine.assets.part_anims);
        let jshelf = engine.world.spawn_created_part(1, 192, 198, Some(true));
        engine.world.reset_part(jshelf, &engine.assets.part_anims);
        let s5 = engine.world.anim_start(13, 5).max(1);
        engine.world.begin_run();
        if let Some(p) = engine.world.part_mut(jack) {
            p.state = 2; // drive fast (req = 8 >> 1 = 4 revolutions)
            p.span_a[0] = 3; // one revolution away from popping
        }
        let mut popped = false;
        let mut launched = false;
        for _ in 0..30 {
            engine.world.step();
            if engine.world.part(jack).unwrap().frame >= s5 {
                popped = true;
            }
            let jv = engine.world.part(jball).unwrap().vel;
            if jv.0 < 0 && jv.1 < -0x400 {
                launched = true;
            }
        }
        assert!(popped, "jack-in-the-box (13) must pop after winding required revolutions");
        assert!(launched, "jack-in-the-box (13) must launch ball diagonally up-left");
        engine.world.end_run();
        for id in [jack, jball, jshelf] {
            engine.world.return_part_to_bin(id);
        }

        // 3. Gears (14, 86): ratio doubling, odd-loop jam, AND CCW spin pops balloons & pushes balls.
        let g1 = engine.world.spawn_created_part(14, 100, 100, Some(true));
        let g2 = engine.world.spawn_created_part(86, 132, 108, Some(true));
        engine.world.reset_part(g1, &engine.assets.part_anims);
        engine.world.reset_part(g2, &engine.assets.part_anims);
        let gball = engine.world.spawn_created_part(9, 100, 60, Some(false));
        let gbln = engine.world.spawn_created_part(4, 100, 60, Some(false));
        engine.world.begin_run();
        if let Some(p) = engine.world.part_mut(g1) {
            p.state = -1; // CCW spin!
        }
        engine.world.step();
        let g2_spin = engine.world.part(g2).unwrap().span_b[0];
        assert_eq!(g2_spin, 2, "large->small gear must invert and double speed (-1 -> +2)");
        // Now collide ball & balloon with CCW-spinning gear g1 (span_b[0] = -1).
        on_collide(&mut engine.world, gball, g1, 0, 0);
        assert!(engine.world.part(gball).unwrap().vel.0 < 0, "CCW gear must push ball LEFT on edge 0");
        on_collide(&mut engine.world, gbln, g1, 0, 0);
        assert_eq!(engine.world.part(gbln).unwrap().state, 1, "CCW gear must pop balloon");
        engine.world.end_run();
        for id in [g1, g2, gball, gbln] {
            engine.world.return_part_to_bin(id);
        }

        // 4. Generator (26) + Santa Claus (34): belt powers generator -> Santa animates -> stops when gen stops.
        let gen26 = engine.world.spawn_created_part(26, 200, 200, Some(true));
        engine.world.reset_part(gen26, &engine.assets.part_anims);
        let santa = engine.world.spawn_created_part(34, 208, 208, Some(true));
        engine.world.reset_part(santa, &engine.assets.part_anims);
        attach_socket(&mut engine.world, santa);
        assert_eq!(engine.world.part(gen26).unwrap().links[4], Some(santa), "santa (34) must plug into generator (26)");
        assert_eq!(engine.world.part(gen26).unwrap().frame, 1, "gen idle frame must show socket 0 plugged");
        engine.world.begin_run();
        if let Some(p) = engine.world.part_mut(gen26) {
            p.state = 2;
        }
        for _ in 0..4 {
            engine.world.step();
        }
        assert_eq!(engine.world.part(santa).unwrap().state, 2, "generator must power plugged-in santa (34)");
        assert!(engine.world.part(santa).unwrap().frame >= 1, "powered santa (34) must animate");
        if let Some(p) = engine.world.part_mut(gen26) {
            p.state = 0;
        }
        for _ in 0..3 {
            engine.world.step();
        }
        assert_eq!(engine.world.part(santa).unwrap().frame, 0, "unpowered santa (34) must return to idle frame 0");
        engine.world.end_run();
        for id in [gen26, santa] {
            engine.world.return_part_to_bin(id);
        }

        // 5. Captain Z Super Phazer (27) + Phazer Pulse (20): directional pull, fires pulse with vertices, pops balloon.
        let phazer = engine.world.spawn_created_part(27, 100, 200, Some(true));
        engine.world.reset_part(phazer, &engine.assets.part_anims);
        let p_bln = engine.world.spawn_created_part(4, 240, 200, Some(false));
        engine.world.reset_part(p_bln, &engine.assets.part_anims);
        let p_wall = engine.world.spawn_created_part(1, 320, 180, Some(true));
        if let Some(p) = engine.world.part_mut(p_wall) {
            p.size = (32, 64);
        }
        engine.world.reset_part(p_wall, &engine.assets.part_anims);
        assert!(on_pull_checked(&mut engine.world, p_bln, phazer, 0, 0x10, 10, 100), "unflipped phazer must block left pull");
        assert!(!on_pull_checked(&mut engine.world, p_bln, phazer, 0, 0x08, 10, 100), "unflipped phazer must fire on right pull");
        assert_eq!(engine.world.part(phazer).unwrap().state, 1);
        engine.world.begin_run();
        let mut saw_pulse_verts = false;
        for _ in 0..30 {
            engine.world.step();
            for p in &engine.world.parts {
                if p.part_type == 20 && !p.vertices.is_empty() {
                    saw_pulse_verts = true;
                }
            }
        }
        assert!(saw_pulse_verts, "spawned phazer pulse (20) must have collision vertices");
        assert_ne!(engine.world.part(p_bln).unwrap().state, 0, "phazer pulse (20) must pop balloon (4)");
        engine.world.end_run();
        for id in [phazer, p_bln, p_wall] {
            engine.world.return_part_to_bin(id);
        }

        // 6. Magnifying Glass (30): focuses Flashlight (25) light onto Dynamite (19) fuse!
        let fl = engine.world.spawn_created_part(25, 100, 200, Some(true));
        if let Some(p) = engine.world.part_mut(fl) {
            p.state = 1;
            p.frame = 2;
        }
        engine.world.reset_part(fl, &engine.assets.part_anims);
        let mag = engine.world.spawn_created_part(30, 150, 200, Some(true));
        engine.world.reset_part(mag, &engine.assets.part_anims);
        let dyn19 = engine.world.spawn_created_part(19, 190, 206, Some(false));
        engine.world.reset_part(dyn19, &engine.assets.part_anims);
        // Hold dynamite in place with a shelf so it doesn't fall away from beam.
        let dshelf = engine.world.spawn_created_part(1, 180, 224, Some(true));
        engine.world.reset_part(dshelf, &engine.assets.part_anims);
        engine.world.begin_run();
        for _ in 0..10 {
            engine.world.step();
        }
        assert_eq!(engine.world.part(mag).unwrap().links[4], Some(dyn19), "magnifying glass (30) must lock onto dynamite fuse");
        assert!(engine.world.part(dyn19).unwrap().span_b[0] >= 5, "magnifying glass (30) must heat fuse span_b");
        engine.world.end_run();
        for id in [fl, mag, dyn19, dshelf] {
            engine.world.return_part_to_bin(id);
        }

        // 7. Pinwheel (40): exact hub (26,26), radius 3, drives belt partner +/-2 respecting H-flip.
        let pw = engine.world.spawn_created_part(40, 100, 100, Some(true));
        engine.world.reset_part(pw, &engine.assets.part_anims);
        assert_eq!((engine.world.part(pw).unwrap().hub, engine.world.part(pw).unwrap().radius), ((26, 26), 3));
        let pw_conv = engine.world.spawn_created_part(5, 160, 100, Some(true));
        engine.world.reset_part(pw_conv, &engine.assets.part_anims);
        let pwb = connect_belt(&mut engine.world, pw, pw_conv).expect("pinwheel belt");
        engine.world.begin_run();
        if let Some(p) = engine.world.part_mut(pw) {
            p.span_b[0] = 5;
        }
        engine.world.step();
        assert_eq!(engine.world.part(pw_conv).unwrap().state, 2, "unflipped pinwheel drives +2");
        for _ in 0..6 {
            engine.world.step();
        }
        assert_eq!(engine.world.part(pw).unwrap().state, 0, "pinwheel stops when span_b expires");
        engine.world.end_run();
        for id in [pw, pw_conv, pwb] {
            engine.world.return_part_to_bin(id);
        }

        // 8. Trans-Roto-Matic (89): edge 0 triggers 9-frame cycle, switches outline > 3, drives belt on 2..=7, resets.
        let trm = engine.world.spawn_created_part(89, 200, 200, Some(true));
        engine.world.reset_part(trm, &engine.assets.part_anims);
        let v89_idle: Vec<(i32, i32)> = engine.world.part(trm).unwrap().vertices.iter().map(|v| (v.x, v.y)).collect();
        let trm_conv = engine.world.spawn_created_part(5, 280, 200, Some(true));
        engine.world.reset_part(trm_conv, &engine.assets.part_anims);
        let trmb = connect_belt(&mut engine.world, trm, trm_conv).expect("trm belt");
        on_collide(&mut engine.world, trm_conv, trm, 0, 0);
        assert_eq!(engine.world.part(trm).unwrap().state, 1);
        engine.world.begin_run();
        let mut saw_trm_outline = false;
        let mut saw_trm_drive = false;
        for _ in 0..10 {
            engine.world.step();
            let vnow: Vec<(i32, i32)> = engine.world.part(trm).unwrap().vertices.iter().map(|v| (v.x, v.y)).collect();
            if vnow != v89_idle {
                saw_trm_outline = true;
            }
            if engine.world.part(trm_conv).unwrap().state == 2 {
                saw_trm_drive = true;
            }
        }
        assert!(saw_trm_outline, "trans-roto-matic (89) must swap outline at frame > 3");
        assert!(saw_trm_drive, "trans-roto-matic (89) must drive belt partner at 2");
        assert_eq!(engine.world.part(trm).unwrap().frame, 0, "trans-roto-matic (89) must reset to frame 0");
        engine.world.end_run();
        for id in [trm, trm_conv, trmb] {
            engine.world.return_part_to_bin(id);
        }

        // 9. Roto-Trans Converter (90): placed below Lava Lamp (29), pulls chain DOWN turning lamp ON.
        let rtc = engine.world.spawn_created_part(90, 200, 320, Some(true));
        engine.world.reset_part(rtc, &engine.assets.part_anims);
        let a90_0 = engine.world.part(rtc).unwrap().anchors[0];
        let lamp90 = engine.world.spawn_created_part(29, 190, 160, Some(true));
        engine.world.reset_part(lamp90, &engine.assets.part_anims);
        let r90 = connect_rope(&mut engine.world, 10, rtc, 0, &[], lamp90, 0).expect("rtc-lamp rope");
        engine.world.begin_run();
        if let Some(p) = engine.world.part_mut(rtc) {
            p.state = 2;
        }
        let mut saw_anchor_move = false;
        for _ in 0..8 {
            engine.world.step();
            if engine.world.part(rtc).unwrap().anchors[0] != a90_0 {
                saw_anchor_move = true;
            }
        }
        assert!(saw_anchor_move, "roto-trans (90) anchor must oscillate with frame");
        assert_eq!(engine.world.part(lamp90).unwrap().state, 1, "roto-trans (90) must pull lava lamp (29) ON");
        engine.world.end_run();
        for id in [rtc, lamp90, r90] {
            engine.world.return_part_to_bin(id);
        }

        // 10. Lasers (91, 92) + Mirror (94) + Mixer (95) + Plug (96) + Detector (148).
        let l_red = engine.world.spawn_created_part(91, 60, 100, Some(true)); // faces RIGHT (0), port (51,26) -> y=126
        if let Some(p) = engine.world.part_mut(l_red) { p.state = 1; p.frame = 0; p.saved_frame = 0; }
        engine.world.reset_part(l_red, &engine.assets.part_anims);
        let l_grn = engine.world.spawn_created_part(92, 60, 180, Some(true)); // faces RIGHT (0), port (51,26) -> y=206
        if let Some(p) = engine.world.part_mut(l_grn) { p.state = 1; p.frame = 0; p.saved_frame = 0; }
        engine.world.reset_part(l_grn, &engine.assets.part_anims);
        // Mirror (94) frame 3 reflects RIGHT (dir 0) -> UP (dir 3) on front face (edge 0).
        let mir = engine.world.spawn_created_part(94, 200, 110, Some(true));
        if let Some(p) = engine.world.part_mut(mir) { p.frame = 3; p.saved_frame = 3; }
        engine.world.reset_part(mir, &engine.assets.part_anims);
        // Detector (148) above mirror at x=193, y=20 (sensor x=9..15 covers beam x=205).
        let det = engine.world.spawn_created_part(148, 193, 20, Some(true));
        engine.world.reset_part(det, &engine.assets.part_anims);
        // Laser Mixer (95) facing RIGHT (side 0) at x=200, y=186 -> receives green beam on edge 0.
        let mix_idle = mixer_idle_frames(&engine.world);
        let mixer = engine.world.spawn_created_part(95, 200, 186, Some(true));
        if let Some(p) = engine.world.part_mut(mixer) {
            p.frame = mix_idle[0];
            p.saved_frame = mix_idle[0];
        }
        engine.world.reset_part(mixer, &engine.assets.part_anims);
        // Green Plug (96, color = 2) at x=300, y=190.
        let plug_g = engine.world.spawn_created_part(96, 300, 190, Some(true));
        if let Some(p) = engine.world.part_mut(plug_g) {
            p.frame = 2;
            p.saved_frame = 2;
        }
        engine.world.reset_part(plug_g, &engine.assets.part_anims);
        assert_eq!(engine.world.part(plug_g).unwrap().frame, 2, "reset_96 must keep color 2 when unplugged");
        engine.world.begin_run();
        for _ in 0..5 {
            engine.world.step();
        }
        assert!(engine.world.part(l_red).unwrap().beam_path.len() >= 3, "red laser must reflect off mirror (94) front face");
        assert!(engine.world.part(det).unwrap().frame > 0, "reflected red laser must activate detector (148)");
        assert_eq!(engine.world.part(mixer).unwrap().state, 2, "green beam entering mixer (95) must set green bit 2");
        assert_eq!(engine.world.part(plug_g).unwrap().state, 1, "mixer green beam must power green plug (96)");
        // Now block the green beam with a Brick Wall (1) -> mixer & plug must turn OFF!
        let blocker = engine.world.spawn_created_part(1, 140, 180, Some(true));
        if let Some(p) = engine.world.part_mut(blocker) {
            p.size = (32, 48);
            p.default_size = p.size;
        }
        engine.world.reset_part(blocker, &engine.assets.part_anims);
        for _ in 0..3 {
            engine.world.step();
        }
        assert_eq!(engine.world.part(mixer).unwrap().state, 0, "blocked beam must turn mixer (95) OFF");
        assert_eq!(engine.world.part(plug_g).unwrap().state, 0, "blocked beam must turn plug (96) OFF");
        engine.world.end_run();
        for id in [l_red, l_grn, mir, det, mixer, plug_g] {
            engine.world.return_part_to_bin(id);
        }
    }

    #[test]
    fn test_batch4_fire_air_explosives_rockets() {
        use super::game::Tim2Engine;
        use super::sim::belts_ropes::connect_rope;
        use super::sim::behaviors::{on_collide, on_pull_checked};

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        // 1. Bike Pump (16): mirrored edge check, outline update, blows dynamic ball,
        //    extinguishes Candle (138), and spins Pinwheel (40).
        engine.start_workshop();
        let pump = engine.world.spawn_created_part(16, 200, 200, Some(true));
        engine.world.reset_part(pump, &engine.assets.part_anims);
        let p_w = engine.world.part(pump).unwrap().size.0.max(engine.world.part(pump).unwrap().default_size.0);
        let p_mid_y = engine.world.part(pump).unwrap().size.1.max(engine.world.part(pump).unwrap().default_size.1) >> 1;
        let ball = engine.world.spawn_created_part(9, 200 + p_w + 16, 200 + p_mid_y - 10, Some(false));
        engine.world.reset_part(ball, &engine.assets.part_anims);
        let candle = engine.world.spawn_created_part(138, 200 + p_w + 20, 200 + p_mid_y - 8, Some(false));
        engine.world.reset_part(candle, &engine.assets.part_anims);
        let c_flame = engine.world.anim_start(138, 2);
        if let Some(cp) = engine.world.part_mut(candle) {
            cp.state = 1;
            cp.frame = c_flame;
            cp.span_b[0] = 25;
        }
        let pin = engine.world.spawn_created_part(40, 200 + p_w + 48, 200 + p_mid_y - 16, Some(true));
        engine.world.reset_part(pin, &engine.assets.part_anims);
        let v0 = engine.world.part(pump).unwrap().vertices.clone();
        // Flip pump horizontally and verify edge mirroring (edge 1 on flipped maps differently).
        let vc = v0.len() as i32;
        if let Some(pp) = engine.world.part_mut(pump) {
            pp.flags2 |= 0x10;
        }
        on_collide(&mut engine.world, ball, pump, 1, 0);
        assert_eq!(engine.world.part(pump).unwrap().state, 0, "flipped pump ignores non-mirrored top edge");
        let mirrored_edge_for_0 = (vc - 0 - 2).rem_euclid(vc);
        on_collide(&mut engine.world, ball, pump, mirrored_edge_for_0, 0);
        assert_eq!(engine.world.part(pump).unwrap().state, 1, "flipped pump triggers on mirrored edge 0");
        // Unflip so it blows RIGHT onto ball, candle, and pinwheel.
        if let Some(pp) = engine.world.part_mut(pump) {
            pp.flags2 &= !0x10;
            pp.state = 1;
        }
        engine.world.reset_part(pump, &engine.assets.part_anims);
        engine.world.begin_run();
        engine.world.step();
        assert_eq!(engine.world.part(pump).unwrap().frame, 1);
        assert!(engine.world.part(ball).unwrap().vel.0 > 0, "Bike Pump (16) must blow ball RIGHT");
        assert_eq!(engine.world.part(candle).unwrap().state, 0, "Bike Pump (16) must extinguish Candle (138)");
        assert_eq!(engine.world.part(pin).unwrap().state, 1, "Bike Pump (16) must spin Pinwheel (40)");
        engine.world.end_run();

        // 2. Cannon (18): reset_18 sets exact outline/contact & fires Cannonball (43) at fires[orient].
        engine.start_workshop();
        let c_starts = [
            engine.world.anim_start(18, 1),
            engine.world.anim_start(18, 4),
            engine.world.anim_start(18, 7),
            engine.world.anim_start(18, 34),
            engine.world.anim_start(18, 41),
            engine.world.anim_start(18, 47),
        ];
        let c_fires = [
            engine.world.anim_start(18, 29),
            engine.world.anim_start(18, 30),
            engine.world.anim_start(18, 31),
            engine.world.anim_start(18, 39),
            engine.world.anim_start(18, 44),
            engine.world.anim_start(18, 51),
        ];
        let cannon = engine.world.spawn_created_part(18, 200, 200, Some(true));
        if let Some(cp) = engine.world.part_mut(cannon) {
            cp.frame = c_starts[1];
            cp.saved_frame = c_starts[1];
        }
        engine.world.reset_part(cannon, &engine.assets.part_anims);
        assert_eq!(engine.world.part(cannon).unwrap().contact, (43, 14), "Cannon orient 1 contact");
        assert!(!engine.world.part(cannon).unwrap().vertices.is_empty(), "Cannon must have outline vertices");
        if let Some(cp) = engine.world.part_mut(cannon) {
            cp.state = 1;
        }
        engine.world.begin_run();
        let mut fired_ball = None;
        for _ in 0..40 {
            engine.world.step();
            if let Some(bp) = engine.world.parts.iter().find(|p| p.part_type == 43) {
                fired_ball = Some(bp.id);
                assert_eq!(engine.world.part(cannon).unwrap().frame, c_fires[1], "Cannon must fire at exact fire frame");
                break;
            }
        }
        let bid = fired_ball.expect("Cannon (18) must spawn Cannonball (43)");
        assert!(!engine.world.part(bid).unwrap().vertices.is_empty(), "Fired Cannonball (43) must have outline");
        assert!(engine.world.part(bid).unwrap().vel.0 > 0, "Cannon orient 1 must shoot RIGHT");
        engine.world.end_run();

        // 3. Dynamite (19): fuse lights via span_b > 20, burns to frame_end == -1, spawns Explosion (41), hides.
        engine.start_workshop();
        let dyn19 = engine.world.spawn_created_part(19, 200, 200, Some(true));
        engine.world.reset_part(dyn19, &engine.assets.part_anims);
        assert!(!engine.world.part(dyn19).unwrap().vertices.is_empty(), "Dynamite must have outline");
        if let Some(dp) = engine.world.part_mut(dyn19) {
            dp.span_b[0] = 25;
        }
        engine.world.begin_run();
        for _ in 0..50 {
            engine.world.step();
        }
        assert_ne!(engine.world.part(dyn19).unwrap().flags2 & 0x2000, 0, "Dynamite (19) must hide after detonating");
        assert!(engine.world.parts.iter().any(|p| p.part_type == 41), "Dynamite (19) must spawn Explosion (41)");
        engine.world.end_run();

        // 4. Remote Control (22) & RC Explosives (55): impact_angle==0 only, pull_22 rules, spawns TWO explosions.
        engine.start_workshop();
        let rc = engine.world.spawn_created_part(22, 100, 100, Some(true));
        engine.world.reset_part(rc, &engine.assets.part_anims);
        assert!(!engine.world.part(rc).unwrap().vertices.is_empty(), "Remote Control must have outline");
        let exp55 = engine.world.spawn_created_part(55, 250, 200, Some(true));
        engine.world.reset_part(exp55, &engine.assets.part_anims);
        assert!(!engine.world.part(exp55).unwrap().vertices.is_empty(), "RC Explosives must have outline");
        if let Some(rp) = engine.world.part_mut(rc) {
            rp.links[1] = Some(exp55);
        }
        let dummy = engine.world.spawn_created_part(9, 100, 60, Some(false));
        assert!(on_pull_checked(&mut engine.world, dummy, rc, 0, 2, 10, 100), "pull_22 must block UP (2)");
        on_collide(&mut engine.world, dummy, rc, 0, 0x4000);
        assert_eq!(engine.world.part(rc).unwrap().state, 0, "collide_22 must ignore non-zero impact_angle");
        on_collide(&mut engine.world, dummy, rc, 1, 0);
        assert_eq!(engine.world.part(rc).unwrap().state, 1, "collide_22 triggers on impact_angle==0");
        engine.world.begin_run();
        for _ in 0..40 {
            engine.world.step();
        }
        assert_eq!(engine.world.part(rc).unwrap().state, 2, "Remote Control must reach state 2");
        assert!(on_pull_checked(&mut engine.world, dummy, rc, 0, 4, 10, 100), "pull_22 must block DOWN once pressed");
        assert_ne!(engine.world.part(exp55).unwrap().flags2 & 0x2000, 0, "RC Explosives (55) must hide after blast");
        let blast_count = engine.world.parts.iter().filter(|p| p.part_type == 41).count();
        assert_eq!(blast_count, 2, "RC Explosives (55) must spawn TWO Explosions (41)");
        engine.world.end_run();

        // 5. Explosion (41): splits a long horizontal Brick Wall (1) into TWO segments & pushes ball radially.
        engine.start_workshop();
        let long_wall = engine.world.spawn_created_part(1, 104, 200, Some(true));
        if let Some(w) = engine.world.part_mut(long_wall) {
            w.size = (256, 16);
            w.default_size = (256, 16);
            w.extent = (256, 16);
            w.set_rect_vertices();
        }
        let pushed_ball = engine.world.spawn_created_part(9, 250, 190, Some(false));
        engine.world.reset_part(pushed_ball, &engine.assets.part_anims);
        let blast = engine.world.spawn_created_part(41, 196, 182, Some(true));
        if let Some(b) = engine.world.part_mut(blast) {
            b.flags |= 0x10;
            b.sync_fixed_from_pos();
        }
        engine.world.begin_run();
        engine.world.step();
        let walls: Vec<_> = engine
            .world
            .parts
            .iter()
            .filter(|p| p.part_type == 1 && (p.flags2 & 0x2000) == 0)
            .collect();
        assert_eq!(walls.len(), 2, "Explosion (41) must split long horizontal wall into 2 surviving segments");
        assert!(walls.iter().all(|w| w.size.0 < 256), "Both split wall segments must be shorter than original");
        assert!(engine.world.part(pushed_ball).unwrap().vel.0 > 0, "Explosion (41) must push right-side ball RIGHT");
        engine.world.end_run();

        // 6. Rocket (36): stays in its single orientation sub-sequence, thrusts upward, lights fuse in exhaust box.
        engine.start_workshop();
        let r_s1 = engine.world.anim_start(36, 12);
        let rocket = engine.world.spawn_created_part(36, 200, 200, Some(false));
        engine.world.reset_part(rocket, &engine.assets.part_anims);
        let r_shelf = engine.world.spawn_created_part(1, 200, 280, Some(true));
        if let Some(sp) = engine.world.part_mut(r_shelf) {
            sp.size = (80, 16);
            sp.default_size = (80, 16);
            sp.set_rect_vertices();
        }
        let dyn_below = engine.world.spawn_created_part(19, 240, 270, Some(true));
        engine.world.reset_part(dyn_below, &engine.assets.part_anims);
        if let Some(rp) = engine.world.part_mut(rocket) {
            rp.state = 1;
        }
        engine.world.begin_run();
        let mut saw_thrust = false;
        for _ in 0..40 {
            engine.world.step();
            let rp = engine.world.part(rocket).unwrap();
            assert!(rp.frame < r_s1, "UP Rocket (36) must stay inside orient-0 frames (< {}), got {}", r_s1, rp.frame);
            if rp.vel.1 < 0 {
                saw_thrust = true;
            }
        }
        assert!(saw_thrust, "UP Rocket (36) must thrust upward");
        assert_eq!(engine.world.part(dyn_below).unwrap().state, 1, "Rocket exhaust must light dynamite fuse below");
        engine.world.end_run();

        // 7. Missile (70): armed contact detonates into 4 Explosions (41).
        engine.start_workshop();
        let m_armed = engine.world.anim_start(70, 3);
        let missile = engine.world.spawn_created_part(70, 200, 200, Some(false));
        engine.world.reset_part(missile, &engine.assets.part_anims);
        let m_wall = engine.world.spawn_created_part(1, 180, 150, Some(true));
        engine.world.reset_part(m_wall, &engine.assets.part_anims);
        if let Some(mp) = engine.world.part_mut(missile) {
            mp.state = 1;
            mp.frame = m_armed + 1;
            mp.contact_part = Some(m_wall);
        }
        engine.world.begin_run();
        engine.world.step();
        let m_blasts = engine.world.parts.iter().filter(|p| p.part_type == 41).count();
        assert_eq!(m_blasts, 4, "Missile (70) must detonate into 4 Explosions (41)");
        engine.world.end_run();

        // 8. Aladdin's Lamp (45) & Flint & Tinder (78): outlines, edge-filtered Flint trigger, flame loops.
        engine.start_workshop();
        let lamp = engine.world.spawn_created_part(45, 200, 200, Some(false));
        engine.world.reset_part(lamp, &engine.assets.part_anims);
        assert_eq!(engine.world.part(lamp).unwrap().contact, (48, 3));
        assert!(!engine.world.part(lamp).unwrap().vertices.is_empty());
        let flint = engine.world.spawn_created_part(78, 300, 200, Some(true));
        engine.world.reset_part(flint, &engine.assets.part_anims);
        let f_ball = engine.world.spawn_created_part(9, 300, 180, Some(false));
        on_collide(&mut engine.world, f_ball, flint, 1, 0);
        assert_eq!(engine.world.part(flint).unwrap().state, 0, "Flint (78) must ignore edge 1");
        on_collide(&mut engine.world, f_ball, flint, 0, 0);
        assert_eq!(engine.world.part(flint).unwrap().state, 1, "Flint (78) must spark on edge 0");
        let lamp_s2 = engine.world.anim_start(45, 2);
        let flint_s7 = engine.world.anim_start(78, 7);
        if let Some(lp) = engine.world.part_mut(lamp) { lp.state = 1; }
        engine.world.begin_run();
        for _ in 0..40 {
            engine.world.step();
        }
        assert!(engine.world.part(lamp).unwrap().frame >= lamp_s2, "Lit Lamp (45) must stay in flame frames");
        assert!(engine.world.part(flint).unwrap().frame >= flint_s7, "Lit Flint (78) must stay in flame frames");
        engine.world.end_run();

        // 9. Match-on-a-Spring (75): directional pull_75, detaches rope into Peg (72), lights fuse.
        engine.start_workshop();
        let m75 = engine.world.spawn_created_part(75, 200, 200, Some(true));
        engine.world.reset_part(m75, &engine.assets.part_anims);
        let peg_other = engine.world.spawn_created_part(23, 280, 200, Some(true));
        engine.world.reset_part(peg_other, &engine.assets.part_anims);
        let _r75 = connect_rope(&mut engine.world, 10, m75, 0, &[], peg_other, 0).expect("rope 75");
        assert!(on_pull_checked(&mut engine.world, peg_other, m75, 0, 8, 10, 100), "unflipped 75 blocks dir 8");
        assert!(!on_pull_checked(&mut engine.world, peg_other, m75, 0, 16, 10, 100), "unflipped 75 fires on dir 16");
        assert_eq!(engine.world.part(m75).unwrap().state, 1);
        engine.world.begin_run();
        for _ in 0..25 {
            engine.world.step();
        }
        assert!(engine.world.part(m75).unwrap().ropes[0].is_none(), "Match-on-a-Spring (75) must detach rope");
        assert!(engine.world.parts.iter().any(|p| p.part_type == 72), "Match-on-a-Spring (75) must spawn Peg (72)");
        engine.world.end_run();

        // 10. Coffee Pot (62): heats up when state=1, boils at frame >= s4 pushing ball & cooling when state=0.
        engine.start_workshop();
        let pot = engine.world.spawn_created_part(62, 200, 200, Some(false));
        engine.world.reset_part(pot, &engine.assets.part_anims);
        assert!(!engine.world.part(pot).unwrap().vertices.is_empty());
        let pot_ball = engine.world.spawn_created_part(9, 175, 175, Some(false));
        engine.world.reset_part(pot_ball, &engine.assets.part_anims);
        let pot_s4 = engine.world.anim_start(62, 4);
        engine.world.begin_run();
        for _ in 0..25 {
            if let Some(pp) = engine.world.part_mut(pot) {
                pp.state = 1;
            }
            engine.world.step();
        }
        assert!(engine.world.part(pot).unwrap().frame >= pot_s4, "Heated Coffee Pot (62) must boil");
        assert!(engine.world.part(pot_ball).unwrap().vel.0 < 0, "Unflipped boiling Coffee Pot must push steam LEFT");
        engine.world.end_run();

        // 11. Anti-Gravity Pad (69): sets flags3 & 0x800 for aligned part above & animates frame > 0.
        engine.start_workshop();
        let pad = engine.world.spawn_created_part(69, 200, 300, Some(true));
        engine.world.reset_part(pad, &engine.assets.part_anims);
        let over = engine.world.spawn_created_part(9, 200, 200, Some(false));
        engine.world.reset_part(over, &engine.assets.part_anims);
        let off = engine.world.spawn_created_part(9, 350, 200, Some(false));
        engine.world.reset_part(off, &engine.assets.part_anims);
        engine.world.begin_run();
        engine.world.step();
        assert!(engine.world.part(pad).unwrap().frame > 0, "Anti-Gravity Pad (69) must animate when active");
        assert!(engine.world.part(over).unwrap().vel.1 < 0, "Aligned ball above Anti-Gravity Pad must rise");
        assert!(engine.world.part(off).unwrap().vel.1 > 0, "Unaligned ball must still fall with gravity");
        engine.world.end_run();

        // 12. Nitroglycerine (74): explodes on collision spawning Explosion (41).
        engine.start_workshop();
        let nitro = engine.world.spawn_created_part(74, 200, 200, Some(false));
        engine.world.reset_part(nitro, &engine.assets.part_anims);
        assert!(!engine.world.part(nitro).unwrap().vertices.is_empty());
        let n_ball = engine.world.spawn_created_part(9, 200, 170, Some(false));
        on_collide(&mut engine.world, n_ball, nitro, 0, 0);
        assert_ne!(engine.world.part(nitro).unwrap().flags2 & 0x2000, 0, "Nitroglycerine (74) must hide on collision");
        assert!(engine.world.parts.iter().any(|p| p.part_type == 41), "Nitroglycerine (74) must spawn Explosion (41)");

        // 13. Hot Air Balloon (79): pull_79 blocks when lit, rises when lit, detaches rope into 49 when shot.
        engine.start_workshop();
        let hab = engine.world.spawn_created_part(79, 200, 200, Some(false));
        engine.world.reset_part(hab, &engine.assets.part_anims);
        let hab_cleat = engine.world.spawn_created_part(23, 217, 320, Some(true));
        engine.world.reset_part(hab_cleat, &engine.assets.part_anims);
        let _r79 = connect_rope(&mut engine.world, 10, hab, 0, &[], hab_cleat, 0).expect("rope 79");
        if let Some(hp) = engine.world.part_mut(hab) {
            hp.state = 1;
        }
        assert!(on_pull_checked(&mut engine.world, hab_cleat, hab, 0, 4, 10, 10000), "pull_79 blocks when lit");
        let pulse = engine.world.spawn_created_part(20, 180, 200, Some(false));
        engine.world.begin_run();
        engine.world.step();
        assert!(engine.world.part(hab).unwrap().vel.1 < 0, "Lit Hot Air Balloon (79) must rise");
        on_collide(&mut engine.world, pulse, hab, 0, 0);
        assert_eq!(engine.world.part(hab).unwrap().state, 2);
        engine.world.step();
        assert!(engine.world.part(hab).unwrap().ropes[0].is_none(), "Shot Hot Air Balloon must detach rope");
        assert!(engine.world.parts.iter().any(|p| p.part_type == 49), "Shot Hot Air Balloon must spawn type 49 end");
        engine.world.end_run();

        // 14. Fireworks (80): launches upward, bursts in air with vel==(0,0), activates Mouse Motor (6).
        engine.start_workshop();
        let fw = engine.world.spawn_created_part(80, 200, 200, Some(false));
        engine.world.reset_part(fw, &engine.assets.part_anims);
        assert_eq!(engine.world.part(fw).unwrap().contact, (13, 75));
        let fw_shelf = engine.world.spawn_created_part(1, 180, 286, Some(true));
        engine.world.reset_part(fw_shelf, &engine.assets.part_anims);
        let fw_mouse = engine.world.spawn_created_part(6, 200, 50, Some(true));
        engine.world.reset_part(fw_mouse, &engine.assets.part_anims);
        if let Some(fp) = engine.world.part_mut(fw) {
            fp.state = 1;
        }
        let fw_burst = engine.world.anim_start(80, 6);
        engine.world.begin_run();
        let mut saw_launch = false;
        let mut saw_burst = false;
        for _ in 0..90 {
            engine.world.step();
            let fp = engine.world.part(fw).unwrap();
            if fp.vel.1 < 0 {
                saw_launch = true;
            }
            if saw_launch && fp.frame >= fw_burst && fp.vel.1 >= 0 {
                saw_burst = true;
            }
        }
        assert!(saw_launch, "Fireworks (80) must launch upward");
        assert!(saw_burst, "Fireworks (80) must burst and stop");
        assert_ne!(engine.world.part(fw).unwrap().flags2 & 0x2000, 0, "Fireworks (80) must hide after bursting");
        assert_eq!(
            engine.world.part(fw_mouse).unwrap().state,
            1,
            "Fireworks burst must wake Mouse Motor (6), fw={:?} size={:?} mouse={:?}",
            engine.world.part(fw).unwrap().pos,
            engine.world.part(fw).unwrap().size,
            engine.world.part(fw_mouse).unwrap().pos
        );
        engine.world.end_run();

        // 15. Blimp (109): unflipped cruises LEFT, flipped cruises RIGHT, wall turn via mover collide,
        //     deflates on state=1, explodes on state=2.
        engine.start_workshop();
        let blimp_l = engine.world.spawn_created_part(109, 250, 150, Some(false));
        engine.world.reset_part(blimp_l, &engine.assets.part_anims);
        let blimp_r = engine.world.spawn_created_part(109, 250, 250, Some(false));
        if let Some(bp) = engine.world.part_mut(blimp_r) {
            bp.flags2 |= 0x10;
        }
        engine.world.reset_part(blimp_r, &engine.assets.part_anims);
        engine.world.begin_run();
        engine.world.step();
        assert!(engine.world.part(blimp_l).unwrap().vel.0 < 0, "Unflipped Blimp (109) must cruise LEFT");
        assert!(engine.world.part(blimp_r).unwrap().vel.0 > 0, "Flipped Blimp (109) must cruise RIGHT");
        super::sim::behaviors::air_fire::on_blimp_mover_collide(&mut engine.world, blimp_l);
        assert_eq!(engine.world.part(blimp_l).unwrap().state, 4, "Unflipped Blimp wall hit sets turn state 4");
        if let Some(bp) = engine.world.part_mut(blimp_r) {
            bp.state = 2;
        }
        engine.world.step();
        assert!(engine.world.parts.iter().any(|p| p.part_type == 41), "Exploding Blimp (109) must spawn Explosion (41)");
        engine.world.end_run();
    }

    #[test]
    fn test_batch5_creatures_animals_holiday() {
        use super::game::Tim2Engine;
        use super::sim::belts_ropes::connect_belt;
        use super::sim::behaviors::{creatures, on_collide, on_pull_checked};

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        // 1. Mandrill Motor (31): pull_31 blocks UP (2), starts DOWN (4), drives belt only while pedaling, bonk dazes.
        engine.start_workshop();
        let mand = engine.world.spawn_created_part(31, 100, 150, Some(true));
        engine.world.reset_part(mand, &engine.assets.part_anims);
        assert!(!engine.world.part(mand).unwrap().vertices.is_empty(), "Mandrill (31) must have outline");
        let mconv = engine.world.spawn_created_part(5, 220, 180, Some(true));
        engine.world.reset_part(mconv, &engine.assets.part_anims);
        let _mbelt = connect_belt(&mut engine.world, mand, mconv).expect("mandrill-conv belt");
        let dummy = engine.world.spawn_created_part(9, 400, 100, Some(false));
        assert!(on_pull_checked(&mut engine.world, dummy, mand, 0, 2, 10, 100), "pull_31 blocks UP (2)");
        assert!(!on_pull_checked(&mut engine.world, dummy, mand, 0, 4, 10, 100), "pull_31 starts DOWN (4)");
        assert_eq!(engine.world.part(mand).unwrap().state, -1, "unflipped Mandrill pedals state=-1");
        engine.world.begin_run();
        for _ in 0..30 {
            engine.world.step();
        }
        assert_eq!(
            engine.world.part(mconv).unwrap().state,
            -2,
            "Mandrill (31) must drive belt partner at 2x (mand frame={} state={} s4={} s9={} s5={} s7={} s8={})",
            engine.world.part(mand).unwrap().frame,
            engine.world.part(mand).unwrap().state,
            engine.world.anim_start(31, 4),
            engine.world.anim_start(31, 9),
            engine.world.anim_start(31, 5),
            engine.world.anim_start(31, 7),
            engine.world.anim_start(31, 8),
        );
        // Bonk head on edge 0 -> dazes (span_a=48), stops state & stops belt partner.
        on_collide(&mut engine.world, dummy, mand, 0, 0);
        assert_eq!(engine.world.part(mand).unwrap().span_a[0], 48);
        assert_eq!(engine.world.part(mand).unwrap().state, 0);
        engine.world.step();
        assert_eq!(engine.world.part(mconv).unwrap().state, 0, "Dazed Mandrill stops driving belt");
        engine.world.end_run();

        // 2. Fish Tank (15): swims intact, shatters on bump (returns false, clears vertices).
        engine.start_workshop();
        let tank = engine.world.spawn_created_part(15, 200, 200, Some(true));
        engine.world.reset_part(tank, &engine.assets.part_anims);
        assert!(!engine.world.part(tank).unwrap().vertices.is_empty());
        let tball = engine.world.spawn_created_part(9, 200, 160, Some(false));
        let bounce = on_collide(&mut engine.world, tball, tank, 0, 0);
        assert!(!bounce, "First hit breaking Fish Tank (15) must return false");
        assert!(engine.world.part(tank).unwrap().vertices.is_empty(), "Broken Fish Tank clears vertices");
        engine.world.begin_run();
        for _ in 0..10 {
            engine.world.step();
        }
        assert!(engine.world.part(tank).unwrap().frame >= 1);
        engine.world.end_run();

        // 3. Boris the Bat (32): hangs with outline at frame 0, bump sets state=1, clears outline & flies.
        engine.start_workshop();
        let bat = engine.world.spawn_created_part(32, 200, 150, Some(false));
        engine.world.reset_part(bat, &engine.assets.part_anims);
        assert!(!engine.world.part(bat).unwrap().vertices.is_empty(), "Hanging Bat has outline");
        let bball = engine.world.spawn_created_part(9, 200, 180, Some(false));
        on_collide(&mut engine.world, bball, bat, 0, 0);
        assert_eq!(engine.world.part(bat).unwrap().state, 1);
        engine.world.begin_run();
        engine.world.step();
        assert!(engine.world.part(bat).unwrap().frame >= 1, "Flying Bat animates");
        assert!(engine.world.part(bat).unwrap().vertices.is_empty(), "Flying Bat clears outline");
        engine.world.end_run();

        // 4. Cupid (33): flies horizontally, flips on wall collide, pops Balloon (4) & Hot Air Balloon (79).
        engine.start_workshop();
        let cupid = engine.world.spawn_created_part(33, 250, 200, Some(false));
        engine.world.reset_part(cupid, &engine.assets.part_anims);
        let balloon = engine.world.spawn_created_part(4, 230, 200, Some(false));
        engine.world.reset_part(balloon, &engine.assets.part_anims);
        let hab = engine.world.spawn_created_part(79, 270, 200, Some(false));
        engine.world.reset_part(hab, &engine.assets.part_anims);
        engine.world.begin_run();
        engine.world.step();
        assert_eq!(engine.world.part(cupid).unwrap().vel.0, -0x200, "Unflipped Cupid flies LEFT");
        // Cupid (unflipped) arrow hits balloon on angle with bit 0x8000 set.
        on_collide(&mut engine.world, balloon, cupid, 0, 0x8000);
        assert_eq!(engine.world.part(balloon).unwrap().state, 1, "Cupid pops Balloon (4)");
        // Wall collision flips Cupid to RIGHT.
        creatures::on_cupid_mover_collide(&mut engine.world, cupid, hab, 0x8000);
        assert_ne!(engine.world.part(cupid).unwrap().flags2 & 0x10, 0, "Cupid flips on wall hit");
        assert_eq!(engine.world.part(hab).unwrap().state, 2, "Flipped Cupid pops Hot Air Balloon (79 -> state 2)");
        engine.world.end_run();

        // 5. Curie Cat (12): startled by bump (s_scared), leaps ±44px.
        engine.start_workshop();
        let cat = engine.world.spawn_created_part(12, 200, 200, Some(false));
        engine.world.reset_part(cat, &engine.assets.part_anims);
        let c_shelf = engine.world.spawn_created_part(1, 160, 242, Some(true));
        if let Some(s) = engine.world.part_mut(c_shelf) {
            s.size = (200, 16);
            s.default_size = (200, 16);
            s.set_rect_vertices();
        }
        let c_scared = engine.world.anim_start(12, 4);
        let c_ball = engine.world.spawn_created_part(9, 180, 200, Some(false));
        on_collide(&mut engine.world, c_ball, cat, 0, 0);
        assert_eq!(engine.world.part(cat).unwrap().frame, c_scared, "Bump startles Cat (12)");
        engine.world.begin_run();
        for _ in 0..16 {
            engine.world.step();
        }
        assert!(
            engine.world.part(cat).unwrap().pos.0 > 200,
            "Startled Cat (12) leaps forward: cat={:?} size={:?} frame={} span_a={} flags2={:#x} c_scared={c_scared}",
            engine.world.part(cat).unwrap().pos,
            engine.world.part(cat).unwrap().size,
            engine.world.part(cat).unwrap().frame,
            engine.world.part(cat).unwrap().span_a[0],
            engine.world.part(cat).unwrap().flags2,
        );
        engine.world.end_run();

        // 6. Newton Mouse (42) & Mouse Hole (66) & Cheese (52): Mouse eats cheese & enters hole.
        engine.start_workshop();
        let mouse = engine.world.spawn_created_part(42, 200, 200, Some(false));
        engine.world.reset_part(mouse, &engine.assets.part_anims);
        let hole = engine.world.spawn_created_part(66, 198, 200, Some(true));
        engine.world.reset_part(hole, &engine.assets.part_anims);
        engine.world.begin_run();
        engine.world.step();
        assert_ne!(engine.world.part(mouse).unwrap().flags2 & 0x2000, 0, "Mouse Hole (66) hides Newton Mouse (42)");
        assert_eq!(engine.world.part(hole).unwrap().state, 1, "Mouse Hole (66) animates on entry");
        engine.world.end_run();
        engine.start_workshop();
        let m2 = engine.world.spawn_created_part(42, 200, 200, Some(false));
        engine.world.reset_part(m2, &engine.assets.part_anims);
        let m2_shelf = engine.world.spawn_created_part(1, 160, 224, Some(true));
        if let Some(s) = engine.world.part_mut(m2_shelf) {
            s.size = (200, 16);
            s.default_size = (200, 16);
            s.set_rect_vertices();
        }
        let cheese = engine.world.spawn_created_part(52, 210, 208, Some(false));
        engine.world.reset_part(cheese, &engine.assets.part_anims);
        let m_eat = engine.world.anim_start(42, 10);
        engine.world.begin_run();
        let mut saw_eat = false;
        for _ in 0..10 {
            engine.world.step();
            if engine.world.part(m2).unwrap().frame >= m_eat {
                saw_eat = true;
            }
        }
        assert!(saw_eat, "Newton Mouse (42) reacts to / eats adjacent Cheese (52)");
        engine.world.end_run();

        // 7. Mel Schlemming (54) & Mel's House (58): wakes, walks, enters House, hard fall splats.
        engine.start_workshop();
        let mel = engine.world.spawn_created_part(54, 200, 200, Some(false));
        engine.world.reset_part(mel, &engine.assets.part_anims);
        let m_shelf = engine.world.spawn_created_part(1, 160, 240, Some(true));
        if let Some(s) = engine.world.part_mut(m_shelf) {
            s.size = (200, 16);
            s.default_size = (200, 16);
            s.set_rect_vertices();
        }
        let m_ball = engine.world.spawn_created_part(9, 190, 200, Some(false));
        on_collide(&mut engine.world, m_ball, mel, 0, 0x0000);
        assert_eq!(engine.world.part(mel).unwrap().span_a[0], 1, "Bump wakes Mel (54)");
        engine.world.begin_run();
        let start_x = engine.world.part(mel).unwrap().pos.0;
        for _ in 0..12 {
            engine.world.step();
        }
        assert!(engine.world.part(mel).unwrap().pos.0 > start_x, "Awake Mel (54) walks forward");
        engine.world.end_run();
        // Mel enters House (58).
        engine.start_workshop();
        let mel_h = engine.world.spawn_created_part(54, 210, 220, Some(false));
        engine.world.reset_part(mel_h, &engine.assets.part_anims);
        let house = engine.world.spawn_created_part(58, 200, 180, Some(true));
        engine.world.begin_run();
        engine.world.step();
        assert_ne!(engine.world.part(mel_h).unwrap().flags2 & 0x2000, 0, "Mel's House (58) hides Mel (54)");
        assert!(engine.world.part(house).unwrap().state >= 1, "Mel's House (58) celebrates entry");
        engine.world.end_run();
        // Hard fall splats Mel (54).
        engine.start_workshop();
        let mel_f = engine.world.spawn_created_part(54, 200, 100, Some(false));
        engine.world.reset_part(mel_f, &engine.assets.part_anims);
        let m_fall = engine.world.anim_start(54, 8);
        let m_land = engine.world.anim_start(54, 9);
        let floor = engine.world.spawn_created_part(1, 180, 200, Some(true));
        if let Some(m) = engine.world.part_mut(mel_f) {
            m.frame = m_fall;
            m.vel = (0, 0x2000);
        }
        creatures::on_mel_mover_collide(&mut engine.world, mel_f, floor, 0x0000);
        assert_eq!(engine.world.part(mel_f).unwrap().frame, m_land, "Hard landing enters Mel land/splat frame");
        assert_eq!(engine.world.part(mel_f).unwrap().span_b[0], 1, "vy > 0x1C00 marks Mel splat");

        // 8. Alligator (61): eats Mouse (42)/Mel (54), chomps & launches Ball (9) upward.
        engine.start_workshop();
        let gator = engine.world.spawn_created_part(61, 200, 200, Some(true));
        engine.world.reset_part(gator, &engine.assets.part_anims);
        let g_mouse = engine.world.spawn_created_part(42, 200, 180, Some(false));
        let eat_bounce = on_collide(&mut engine.world, g_mouse, gator, 0, 0);
        assert!(!eat_bounce);
        assert_ne!(engine.world.part(g_mouse).unwrap().flags2 & 0x2000, 0, "Alligator (61) eats Mouse (42)");
        let g_ball = engine.world.spawn_created_part(9, 200, 180, Some(false));
        let chomp_bounce = on_collide(&mut engine.world, g_ball, gator, 0, 0);
        assert!(!chomp_bounce);
        assert!(engine.world.part(g_ball).unwrap().vel.1 < -0x800, "Alligator (61) launches ball upward");

        // 9. Leprechaun (65): bump dances 4 loops then stops (state = 0).
        engine.start_workshop();
        let lep = engine.world.spawn_created_part(65, 200, 200, Some(false));
        let l_ball = engine.world.spawn_created_part(9, 500, 180, Some(false));
        on_collide(&mut engine.world, l_ball, lep, 0, 0);
        assert_eq!(engine.world.part(lep).unwrap().state, 1);
        assert_eq!(engine.world.part(lep).unwrap().span_b[0], 4);
        engine.world.begin_run();
        for _ in 0..200 {
            engine.world.step();
        }
        assert_eq!(engine.world.part(lep).unwrap().state, 0, "Leprechaun (65) stops after 4 dance loops");
        engine.world.end_run();
    }

    #[test]
    fn test_all_206_levels_load_step_and_render() {
        use super::game::engine::TOTAL_PUZZLES;
        use super::game::Tim2Engine;
        use super::gfx::{SCREEN_HEIGHT, SCREEN_WIDTH};
        use std::collections::BTreeSet;

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        let total = TOTAL_PUZZLES;
        let mut rgba = vec![0u8; SCREEN_WIDTH * SCREEN_HEIGHT * 4];
        let mut seen_types: BTreeSet<u16> = BTreeSet::new();
        for idx in 0..total {
            engine
                .load_puzzle(idx, true)
                .unwrap_or_else(|e| panic!("Failed to load level #{idx}: {e}"));
            for p in &engine.world.parts {
                seen_types.insert(p.part_type);
            }
            for s in &engine.world.bin_slots {
                seen_types.insert(s.part_type);
            }
            engine.world.begin_run();
            for _ in 0..30 {
                engine.world.step();
            }
            engine.render(&mut rgba);
            // Ensure no part has a negative or corrupted frame index.
            for p in &engine.world.parts {
                assert!(
                    p.frame >= 0,
                    "Level #{idx} ({}) part type {} has negative frame {}",
                    engine.world.name,
                    p.part_type,
                    p.frame
                );
            }
            engine.world.end_run();
        }
        assert!(
            seen_types.len() >= 100,
            "Expected wide part coverage across 206 levels, saw {} types",
            seen_types.len()
        );
    }

    #[test]
    fn test_enhanced_mode_undo_trails_rec_and_icons() {
        use super::game::Tim2Engine;
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        // 1. Classic vs Enhanced resolution switching.
        engine.load_puzzle(0, true).expect("load TLEV1");
        let mut buf = Vec::new();
        let (cw, ch) = engine.render_into(&mut buf);
        assert_eq!((cw, ch), (640, 480));
        assert_eq!(buf.len(), 640 * 480 * 4);
        engine.set_enhanced_mode(true);
        let (ew, eh) = engine.render_into(&mut buf);
        assert_eq!((ew, eh), (640, 400));
        assert_eq!(buf.len(), 640 * 400 * 4);

        // 2. Multi-step Undo / Redo across Workshop place, move, flip, delete.
        engine.start_workshop();
        assert!(!engine.can_undo());
        let id = engine.place_workshop_part_at(18, 200, 150).expect("place cannon");
        assert!(engine.can_undo());
        assert_eq!(engine.world.parts.len(), 1);
        engine.apply_selected_action("rotate");
        let rotated_frame = engine.world.part(id).unwrap().frame;
        assert!(engine.undo());
        assert_ne!(engine.world.part(id).unwrap().frame, rotated_frame);
        assert!(engine.redo());
        assert_eq!(engine.world.part(id).unwrap().frame, rotated_frame);
        engine.apply_selected_action("delete");
        assert_eq!(engine.world.parts.len(), 0);
        assert!(engine.undo());
        assert_eq!(engine.world.parts.len(), 1);

        // 3. Ghost trails captured on run -> stop.
        engine.load_puzzle(4, true).expect("load TLEV5");
        engine.toggle_run();
        for _ in 0..20 {
            engine.tick();
        }
        engine.toggle_run();
        assert!(!engine.last_run_trails.is_empty(), "Expected dynamic part trails after run");

        // 4. Draft export / import preserves placed parts + remaining bin counts.
        let orig_bins: Vec<(u16, i32)> = engine.world.bin_slots.iter().map(|s| (s.part_type, s.count)).collect();
        let draft = engine.export_draft_bytes();
        engine.start_workshop();
        engine.import_draft_bytes(4, &draft).expect("import draft");
        let restored_bins: Vec<(u16, i32)> = engine.world.bin_slots.iter().map(|s| (s.part_type, s.count)).collect();
        assert_eq!(restored_bins, orig_bins);

        // 5. .REC recording & playback roundtrip.
        engine.rec_start();
        engine.on_mouse_move(120, 100);
        engine.tick();
        engine.on_mouse_move(200, 140);
        engine.tick();
        let rec = engine.rec_stop();
        assert!(!rec.is_empty());
        assert!(engine.rec_play_bytes(rec));
        engine.tick();
        engine.tick();
        engine.rec_stop_playback();

        // 6. Part icons render non-transparent pixels.
        for pt in [0u16, 3, 6, 18, 24, 36, 54, 91] {
            let icon = engine.render_part_icon_rgba(pt, 48);
            assert_eq!(icon.len(), 48 * 48 * 4);
            assert!(icon.chunks(4).any(|px| px[3] > 0), "Icon for part {pt} must have opaque pixels");
        }

        // 7. JSON exports are well-formed and contain all 206 puzzles.
        let cat = engine.export_puzzle_catalog_json();
        assert!(cat.starts_with('[') && cat.ends_with(']') && cat.contains("TLEV1.LEV") && cat.contains("HH50.LEV"));
        let ui = engine.export_ui_state_json();
        assert!(ui.starts_with('{') && ui.contains("\"enhanced_mode\":true"));
        let ov = engine.export_overlay_json();
        assert!(ov.starts_with('{') && ov.contains("\"trails\":["));
    }

    #[test]
    fn test_draft_preserves_locked_parts_and_level12_belt_range() {
        let archive = load_game_archive();
        let mut engine = crate::game::Tim2Engine::new(archive).expect("init engine");
        engine.set_enhanced_mode(true);
        engine.load_puzzle(11, true).expect("load TLEV12");
        engine.puzzle_splash_ticks = 0;

        // 1. All pre-placed parts are locked (0x8000) and cannot be selected, flipped, resized, or deleted.
        let conv_id = engine
            .world
            .static_ids
            .iter()
            .copied()
            .find(|&id| {
                engine
                    .world
                    .part(id)
                    .map(|p| p.part_type == 5 && (p.pos.0 - 344).abs() <= 2 && (p.pos.1 - 136).abs() <= 2)
                    .unwrap_or(false)
            })
            .expect("pre-placed conveyor A[13] in TLEV12");
        assert_ne!(engine.world.part(conv_id).unwrap().flags & 0x8000, 0);
        assert!(!engine.world.flip_part(conv_id, 1, &engine.assets.part_anims));
        assert!(!engine.world.grow_or_shrink_part(conv_id, 16, &engine.assets.part_anims));
        engine.selected = Some(conv_id);
        assert!(!engine.apply_selected_action("delete"));
        assert!(!engine.apply_selected_action("flip_h"));
        assert!(!engine.apply_selected_action("duplicate"));
        engine.selected = None;

        // 2. Pinwheel placed >140px away cannot connect to conveyor via belt and sets clear status message.
        let pw_slot = engine
            .world
            .bin_slots
            .iter()
            .position(|s| s.part_type == 40)
            .expect("pinwheel in bin");
        let belt_slot = engine
            .world
            .bin_slots
            .iter()
            .position(|s| s.part_type == 8)
            .expect("belt in bin");
        let pw_id = engine
            .place_from_bin_at(pw_slot, 540, 220)
            .expect("place pinwheel far");
        assert!(crate::sim::belts_ropes::connect_belt(&mut engine.world, conv_id, pw_id).is_none());

        let pw_center = engine.world.part(pw_id).map(|p| (p.pos.0 + p.hub.0, p.pos.1 + p.hub.1)).unwrap();
        let conv_center = engine.world.part(conv_id).map(|p| (p.pos.0 + p.hub.0, p.pos.1 + p.hub.1)).unwrap();
        engine.start_bin_drag(belt_slot);
        engine.on_mouse_down(conv_center.0, conv_center.1, false);
        engine.on_mouse_down(pw_center.0, pw_center.1, false);
        assert!(
            engine.status_message.contains("Belt too long"),
            "Expected out-of-range message, got: {}",
            engine.status_message
        );
        engine.cancel_drag();

        // 3. Moving pinwheel within 140px succeeds and creates an unlocked belt.
        if let Some(p) = engine.world.part_mut(pw_id) {
            p.pos = (351, 188);
            p.saved_pos = (351, 188);
            p.sync_fixed_from_pos();
        }
        let bid = crate::sim::belts_ropes::connect_belt(&mut engine.world, conv_id, pw_id)
            .expect("connect belt within 140px");
        assert_eq!(engine.world.part(bid).unwrap().flags & 0x8000, 0);
        assert_eq!(engine.world.part(bid).unwrap().flags3 & 0x0040, 0);

        // 4. Exporting & re-importing draft preserves lock on pre-placed parts while keeping player parts unlocked.
        let draft = engine.export_draft_bytes();
        engine.import_draft_bytes(11, &draft).expect("re-import draft");
        let conv_after = engine
            .world
            .static_ids
            .iter()
            .copied()
            .find(|&id| {
                engine
                    .world
                    .part(id)
                    .map(|p| p.part_type == 5 && (p.pos.0 - 344).abs() <= 2 && (p.pos.1 - 136).abs() <= 2)
                    .unwrap_or(false)
            })
            .expect("conveyor after draft restore");
        let pw_after = engine
            .world
            .static_ids
            .iter()
            .copied()
            .find(|&id| {
                engine
                    .world
                    .part(id)
                    .map(|p| p.part_type == 40 && (p.pos.0 - 351).abs() <= 2 && (p.pos.1 - 188).abs() <= 2)
                    .unwrap_or(false)
            })
            .expect("pinwheel after draft restore");
        let belt_after = crate::sim::belts_ropes::belt_owner_of(&engine.world, pw_after)
            .expect("belt after draft restore");
        assert_ne!(
            engine.world.part(conv_after).unwrap().flags & 0x8000,
            0,
            "Pre-placed conveyor MUST remain locked after draft restore"
        );
        assert_eq!(
            engine.world.part(pw_after).unwrap().flags & 0x8000,
            0,
            "Player-placed pinwheel MUST remain unlocked after draft restore"
        );
        assert_eq!(
            engine.world.part(belt_after).unwrap().flags & 0x8000,
            0,
            "Player-placed belt MUST remain unlocked after draft restore"
        );
        assert!(!engine.world.flip_part(conv_after, 1, &engine.assets.part_anims));
        assert!(!engine.world.grow_or_shrink_part(conv_after, 16, &engine.assets.part_anims));
        assert!(engine.world.flip_part(pw_after, 1, &engine.assets.part_anims));
    }

    #[test]
    fn test_tlev14_blimps_full_solution() {
        let archive = load_game_archive();
        let mut engine = crate::game::Tim2Engine::new(archive).expect("init engine");
        engine.set_enhanced_mode(true);
        engine.load_puzzle(13, true).expect("load TLEV14");
        engine.puzzle_splash_ticks = 0;

        assert_ne!(engine.world.goal_status, 2, "Level #14 must not start solved");
        let tack_slot = engine
            .world
            .bin_slots
            .iter()
            .position(|s| s.part_type == 53)
            .expect("tack in bin");
        let tack_id = engine
            .world
            .spawn_part_from_bin(tack_slot, 127, 80, &engine.assets.part_anims)
            .expect("spawn tack");
        if let Some(t) = engine.world.part_mut(tack_id) {
            t.frame = 12;
            t.saved_frame = 12;
        }
        engine.world.reset_part(tack_id, &engine.assets.part_anims);

        let blimp_slot = engine
            .world
            .bin_slots
            .iter()
            .position(|s| s.part_type == 109)
            .expect("blimp in bin");
        let blimp_id = engine
            .world
            .spawn_part_from_bin(blimp_slot, 174, 96, &engine.assets.part_anims)
            .expect("spawn blimp");
        if let Some(b) = engine.world.part_mut(blimp_id) {
            b.flags2 |= 0x10;
            b.saved_flags2 = b.flags2;
        }
        engine.world.reset_part(blimp_id, &engine.assets.part_anims);

        engine.toggle_run();
        for _ in 0..400 {
            engine.world.step();
            if engine.world.goal_status == 2 {
                break;
            }
        }
        let blimp_states: Vec<(usize, (i32, i32), i32, bool)> = engine
            .world
            .dynamic_ids
            .iter()
            .filter_map(|&id| {
                let p = engine.world.part(id)?;
                if p.part_type == 109 {
                    Some((id, p.pos, p.frame, (p.flags2 & 0x2000) != 0))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(
            engine.world.goal_status, 2,
            "Level #14 must be SOLVED when all 4 blimps are popped! blimps={blimp_states:?}"
        );
        let ui = engine.export_ui_state_json();
        assert_eq!(
            ui.matches("\"satisfied\":true").count(),
            4,
            "All 4 blimp goals must report satisfied:true in UI JSON: {ui}"
        );
    }

    #[test]
    fn test_tlev18_flipped_incline_rendering_and_solution() {
        let archive = load_game_archive();
        let mut engine = crate::game::Tim2Engine::new(archive).expect("init engine");
        engine.set_enhanced_mode(true);
        engine.load_puzzle(17, true).expect("load TLEV18");
        engine.puzzle_splash_ticks = 0;

        // 1. Verify the H-flipped Yellow Brick Incline (A[4]) has extent == size == (64, 32).
        let (inc_id, inc_pos, inc_size, inc_extent) = engine
            .world
            .parts
            .iter()
            .find(|p| p.part_type == 126 && (p.flags2 & 0x10) != 0)
            .map(|p| (p.id, p.pos, p.size, p.extent))
            .expect("flipped type-126 incline in TLEV18");
        assert_eq!(inc_pos, (456, 200));
        assert_eq!(inc_size, (64, 32));
        assert_eq!(inc_extent, (64, 32));

        // 2. Render A[4] in isolation onto a clear framebuffer and verify exact X bounds.
        let saved_flags: Vec<(usize, u16)> = engine
            .world
            .parts
            .iter()
            .filter(|p| p.id != inc_id)
            .map(|p| (p.id, p.flags2))
            .collect();
        for &(id, _) in &saved_flags {
            if let Some(p) = engine.world.part_mut(id) {
                p.flags2 |= 0x2000;
            }
        }
        let mut fb = crate::gfx::framebuffer::Framebuffer::new();
        const BG: u8 = 250;
        fb.clear(BG);
        crate::gfx::render::render_world(
            &mut fb,
            &engine.world,
            &engine.assets.part_anims,
            &engine.assets.bitmaps,
            0,
            0,
            None,
            false,
            false,
        );
        for &(id, fl) in &saved_flags {
            if let Some(p) = engine.world.part_mut(id) {
                p.flags2 = fl;
            }
        }

        let mut min_x = fb.width as i32;
        let mut max_x = -1i32;
        let mut under_ball_px = 0usize;
        for y in 0..fb.height as i32 {
            for x in 0..fb.width as i32 {
                if fb.pixels[(y as usize) * fb.width + (x as usize)] != BG {
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                    if (492..=518).contains(&x) && (200..=231).contains(&y) {
                        under_ball_px += 1;
                    }
                }
            }
        }
        assert!(
            min_x >= 456 && max_x <= 519,
            "Flipped incline A[4] rendered out of bounds: x=[{min_x}, {max_x}] (expected within [456, 519])"
        );
        assert!(
            under_ball_px > 0,
            "Expected yellow-brick pixels under Tennis Ball at x=492..518, y=200..231"
        );

        // 3. Verify physics: spawn the bin Boxing Glove (type 35) flipped right to punch the
        //    Balloon Dog, and verify the right Tennis Ball rolls down A[4] to trigger A[5].
        let right_glove_id = engine
            .world
            .parts
            .iter()
            .find(|p| p.part_type == 35 && p.pos == (397, 193))
            .map(|p| p.id)
            .expect("pre-placed right boxing glove");
        let glove_slot = engine
            .world
            .bin_slots
            .iter()
            .position(|s| s.part_type == 35)
            .expect("boxing glove in bin");
        let left_glove_id = engine
            .world
            .spawn_part_from_bin(glove_slot, 184, 259, &engine.assets.part_anims)
            .expect("spawn left boxing glove");
        engine.world.flip_part(left_glove_id, 1, &engine.assets.part_anims);

        engine.toggle_run();
        let mut right_glove_triggered = false;
        for _ in 0..600 {
            engine.world.step();
            if let Some(rg) = engine.world.part(right_glove_id) {
                if rg.frame != rg.saved_frame || rg.state != rg.saved_state {
                    right_glove_triggered = true;
                }
            }
            if engine.world.goal_status == 2 {
                break;
            }
        }
        let gloves: Vec<(usize, (i32, i32), i32, i32, u16)> = engine
            .world
            .parts
            .iter()
            .filter(|p| p.part_type == 35)
            .map(|p| (p.id, p.pos, p.frame, p.state, p.flags2))
            .collect();
        let balloons: Vec<(usize, (i32, i32), i32, u16)> = engine
            .world
            .parts
            .iter()
            .filter(|p| p.part_type == 4)
            .map(|p| (p.id, p.pos, p.frame, p.flags2))
            .collect();
        assert!(
            right_glove_triggered,
            "Right boxing glove A[5] must be triggered by Tennis Ball rolling down A[4]! gloves={gloves:?} balloons={balloons:?}"
        );
        assert_eq!(
            engine.world.goal_status, 2,
            "Level #18 must be SOLVED with left glove at (184, 259) flipped right! gloves={gloves:?} balloons={balloons:?}"
        );
    }

    #[test]
    fn test_tlev21_large_pipes_and_accelerator_tube() {
        let archive = load_game_archive();
        let mut engine = crate::game::Tim2Engine::new(archive).expect("init engine");
        engine.set_enhanced_mode(true);
        engine.load_puzzle(20, true).expect("load TLEV21");
        engine.puzzle_splash_ticks = 0;

        // 1. Pre-placed horizontal Accelerator Tube (type 88) must keep size (48, 38).
        let pre_acc = engine
            .world
            .parts
            .iter()
            .find(|p| p.part_type == 88)
            .map(|p| (p.id, p.pos, p.size, p.default_size, p.frame, p.flags2))
            .expect("pre-placed accelerator tube in TLEV21");
        assert_eq!(pre_acc.2, (48, 38), "horizontal accelerator tube size");
        assert_eq!(pre_acc.3, (48, 38), "horizontal accelerator tube default_size");

        // 2. Test 1: Pre-placed right pipe run carries the right Bowling Ball into the right steel cage.
        let right_ball = engine
            .world
            .parts
            .iter()
            .find(|p| p.part_type == 0 && p.pos.0 > 300)
            .map(|p| p.id)
            .expect("right bowling ball");
        let left_ball = engine
            .world
            .parts
            .iter()
            .find(|p| p.part_type == 0 && p.pos.0 < 200)
            .map(|p| p.id)
            .expect("left bowling ball");

        engine.toggle_run();
        let mut saw_in_pipe = false;
        let mut saw_exit_up = false;
        for _ in 0..300 {
            engine.world.step();
            if let Some(rb) = engine.world.part(right_ball) {
                if (rb.flags3 & 0x4000) != 0 {
                    saw_in_pipe = true;
                } else if saw_in_pipe && rb.vel.1 < 0 {
                    saw_exit_up = true;
                }
            }
        }
        let ui_mid = engine.export_ui_state_json();
        assert!(saw_in_pipe, "right bowling ball must enter the right pipe chain");
        assert!(saw_exit_up, "right bowling ball must exit the pipe chain upward");
        assert!(
            ui_mid.contains("\"satisfied\":true"),
            "right bowling ball must satisfy 1 of the 2 steel cage goals! ui={ui_mid} rb={:?}",
            engine.world.part(right_ball).map(|p| (p.pos, p.vel, p.flags3))
        );
        engine.toggle_run();

        // 3. Test 2: Full solution with all 3 bin parts placed at canonical Level #21 positions.
        let s57 = engine.world.bin_slots.iter().position(|s| s.part_type == 57).expect("type 57 in bin");
        let id57 = engine.world.spawn_part_from_bin(s57, 56, 291, &engine.assets.part_anims).expect("spawn 57");
        for _ in 0..4 {
            if engine.world.part(id57).unwrap().frame == 3 {
                break;
            }
            engine.world.flip_part(id57, 15, &engine.assets.part_anims);
        }
        assert_eq!(engine.world.part(id57).unwrap().frame, 3, "left curved pipe rotated to frame 3");

        let s88 = engine.world.bin_slots.iter().position(|s| s.part_type == 88).expect("type 88 in bin");
        let id88 = engine.world.spawn_part_from_bin(s88, 120, 323, &engine.assets.part_anims).expect("spawn 88");
        let split88 = engine.world.anim_start(88, 21).max(1);
        for _ in 0..4 {
            let p = engine.world.part(id88).unwrap();
            if p.frame >= split88 && (p.flags2 & 0x30) == 0 {
                break;
            }
            engine.world.flip_part(id88, 15, &engine.assets.part_anims);
        }
        {
            let p = engine.world.part(id88).unwrap();
            assert!(p.frame >= split88 && (p.flags2 & 0x30) == 0, "bin accelerator tube horizontal right");
            assert_eq!(p.size, (48, 38), "placed horizontal accelerator tube size");
        }

        let s97 = engine.world.bin_slots.iter().position(|s| s.part_type == 97).expect("type 97 in bin");
        let id97 = engine.world.spawn_part_from_bin(s97, 168, 323, &engine.assets.part_anims).expect("spawn 97");
        if let Some(p) = engine.world.part_mut(id97) {
            p.size = (48, 38);
            p.default_size = (48, 38);
        }
        engine.world.reset_part(id97, &engine.assets.part_anims);

        engine.toggle_run();
        for _ in 0..400 {
            engine.world.step();
            if engine.world.goal_status == 2 {
                break;
            }
        }
        assert_eq!(
            engine.world.goal_status, 2,
            "Level #21 must be SOLVED with all 3 bin pipes placed! lb={:?} rb={:?} ui={}",
            engine.world.part(left_ball).map(|p| (p.pos, p.vel, p.flags2, p.flags3)),
            engine.world.part(right_ball).map(|p| (p.pos, p.vel, p.flags2, p.flags3)),
            engine.export_ui_state_json()
        );
    }

    #[test]
    fn test_check_overlap_allow_overlap_and_pipe_flag() {
        use super::game::Tim2Engine;

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        // Allowed overlapping creature pairs (`src/overlap.c:allow_overlap`).
        let allowed_pairs = [(42u16, 42u16), (42, 52), (12, 42), (54, 54)];
        for (t1, t2) in allowed_pairs {
            engine.start_workshop();
            let a = engine.world.spawn_created_part(t1, 200, 200, Some(false));
            engine.world.reset_part(a, &engine.assets.part_anims);
            let b = engine.world.spawn_created_part(t2, 204, 200, Some(false));
            engine.world.reset_part(b, &engine.assets.part_anims);
            assert!(
                !engine.world.check_overlap(a),
                "check_overlap must allow pair ({t1}, {t2})"
            );
            assert!(
                !engine.world.check_overlap(b),
                "check_overlap must allow pair ({t2}, {t1})"
            );
        }

        // Overlapping solid bowling balls (0, 0) must collide, unless one is inside a pipe (flags3 & 0x4000).
        engine.start_workshop();
        let b1 = engine.world.spawn_created_part(0, 200, 200, Some(false));
        engine.world.reset_part(b1, &engine.assets.part_anims);
        let b2 = engine.world.spawn_created_part(0, 204, 200, Some(false));
        engine.world.reset_part(b2, &engine.assets.part_anims);
        assert!(
            engine.world.check_overlap(b1),
            "overlapping bowling balls must report overlap"
        );
        if let Some(p) = engine.world.part_mut(b2) {
            p.flags3 |= 0x4000;
        }
        assert!(
            !engine.world.check_overlap(b1),
            "check_overlap must skip parts with flags3 & 0x4000 (inside pipe)"
        );
    }

    #[test]
    fn test_detach_rope_end_syncs_through_pulley() {
        use super::game::Tim2Engine;
        use super::sim::belts_ropes::connect_rope;

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        engine.start_workshop();

        let balloon = engine.world.spawn_created_part(4, 200, 200, Some(false));
        engine.world.reset_part(balloon, &engine.assets.part_anims);
        let pulley = engine.world.spawn_created_part(7, 260, 120, Some(true));
        engine.world.reset_part(pulley, &engine.assets.part_anims);
        let tt = engine.world.spawn_created_part(139, 320, 200, Some(true));
        engine.world.reset_part(tt, &engine.assets.part_anims);

        let rope_id = connect_rope(&mut engine.world, 10, balloon, 0, &[pulley], tt, 1)
            .expect("rope via pulley");
        assert_eq!(
            engine.world.part(tt).unwrap().ropes[1].as_ref().and_then(|r| r.first),
            Some(balloon),
            "teeter-totter slot 1 must initially reference balloon"
        );

        engine.world.begin_run();
        if let Some(bp) = engine.world.part_mut(balloon) {
            bp.state = 1;
        }
        engine.world.step();
        engine.world.step();

        assert!(
            engine.world.part(balloon).unwrap().ropes[0].is_none(),
            "popped balloon must detach its rope reference"
        );
        let owner_first = engine
            .world
            .part(rope_id)
            .unwrap()
            .ropes[0]
            .as_ref()
            .and_then(|r| r.first)
            .expect("owner rope must still have a first endpoint");
        assert_ne!(owner_first, balloon, "owner rope first must point to new free end");
        assert_eq!(
            engine.world.part(owner_first).unwrap().part_type,
            49,
            "new detached rope endpoint must be type 49"
        );
        assert_eq!(
            engine.world.part(pulley).unwrap().ropes[1].as_ref().and_then(|r| r.first),
            Some(owner_first),
            "pulley ropes[1] must be synced after detach_rope_end"
        );
        assert_eq!(
            engine.world.part(tt).unwrap().ropes[1].as_ref().and_then(|r| r.first),
            Some(owner_first),
            "teeter-totter ropes[1] must be synced across pulley after detach_rope_end"
        );

        engine.world.end_run();
    }

    #[test]
    fn test_batch4c_spawn_explosion_trimmers_and_terminal_vel() {
        use super::game::Tim2Engine;
        use super::res::part_par::ParAsset;
        use super::sim::belts_ropes::connect_rope;
        use super::sim::physics;

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        // 1. spawn_created_part keeps zero-vertex spawned parts collisionless (type 49 & 72),
        //    type 49 size == (0, 0), and destructible walls (type 1) keep 4 rectangle vertices.
        engine.start_workshop();
        let end49 = engine.world.spawn_created_part(49, 100, 100, Some(false));
        let p49 = engine.world.part(end49).unwrap();
        assert_eq!(p49.size, (0, 0), "type 49 cut rope end must have (0,0) size");
        assert!(p49.vertices.is_empty(), "type 49 cut rope end must have no collision vertices");

        let peg72 = engine.world.spawn_created_part(72, 120, 120, Some(false));
        let p72 = engine.world.part(peg72).unwrap();
        assert_eq!(p72.size, (15, 10), "type 72 detached match peg must keep (15,10) extent");
        assert!(p72.vertices.is_empty(), "type 72 detached match peg must have no collision vertices");

        let wall1 = engine.world.spawn_created_part(1, 200, 200, Some(true));
        let w1 = engine.world.part(wall1).unwrap();
        assert_eq!(w1.vertices.len(), 4, "destructible wall type 1 must keep 4 rectangle vertices");

        // 2. detach_rope_end resets type 72 anchors before syncing rope state (both unflipped & flipped).
        for flipped in [false, true] {
            engine.start_workshop();
            let match_p = engine.world.spawn_created_part(75, 200, 200, Some(true));
            if flipped {
                if let Some(mp) = engine.world.part_mut(match_p) {
                    mp.flags2 |= 0x10;
                }
            }
            engine.world.reset_part(match_p, &engine.assets.part_anims);
            let cleat = engine.world.spawn_created_part(23, 280, 120, Some(true));
            engine.world.reset_part(cleat, &engine.assets.part_anims);
            let rope_id = connect_rope(&mut engine.world, 10, match_p, 0, &[], cleat, 0)
                .expect("rope to match-on-spring");
            let s_detach = engine.world.anim_start(75, 3);
            if let Some(mp) = engine.world.part_mut(match_p) {
                mp.state = 1;
                mp.frame = s_detach - 1;
            }
            engine.world.begin_run();
            engine.world.step();
            let detached_id = engine
                .world
                .part(rope_id)
                .unwrap()
                .ropes[0]
                .as_ref()
                .and_then(|r| r.first)
                .expect("rope first endpoint");
            let dp = engine.world.part(detached_id).unwrap();
            assert_eq!(dp.part_type, 72);
            assert_eq!(
                dp.frame, 1,
                "detached type 72 (flipped={flipped}) must step once on its spawn tick (src/motion.asm:3164)"
            );
            let expected_anchor = if flipped { (2, 6) } else { (13, 6) };
            assert_eq!(
                dp.anchors[0], expected_anchor,
                "detached type 72 (flipped={flipped}) must have stepped anchor {expected_anchor:?}"
            );
            let rope_end = engine
                .world
                .part(rope_id)
                .unwrap()
                .ropes[0]
                .as_ref()
                .unwrap()
                .ends[0];
            assert_eq!(
                rope_end,
                (dp.pos.0 + expected_anchor.0, dp.pos.1 + expected_anchor.1),
                "rope endpoint must be synced using reset type 72 anchor immediately on detach"
            );
            engine.world.end_run();
        }

        // 3. Explosion 41 uses PART41.ANM frame-1 bounds (133x121) for carve_wall_41.
        engine.start_workshop();
        assert_eq!(engine.world.anim_frame_bounds(41, 1), Some((-31, -36, 133, 121)));
        let blast = engine.world.spawn_created_part(41, 100, 100, Some(true));
        if let Some(bp) = engine.world.part_mut(blast) {
            bp.frame = 0;
        }
        // Horizontal brick wall spanning x=80..240, y=140..156.
        // With frame-1 center (100 + 66 = 166), left cut is (166-64)&!15 + 8 = 104, right cut is (166+24)&!15 + 8 = 200.
        // With old 70x66 center (135), left cut would be (135-64)&!15 + 8 = 72 (would wipe left half!).
        let hwall = engine.world.spawn_created_part(1, 80, 140, Some(true));
        if let Some(wp) = engine.world.part_mut(hwall) {
            wp.size = (160, 16);
            wp.default_size = (160, 16);
            wp.set_rect_vertices();
        }
        engine.world.begin_run();
        engine.world.step();
        assert_eq!(
            engine.world.part(blast).unwrap().size,
            (133, 121),
            "explosion 41 must resize to frame-1 bounds (133x121)"
        );
        let wp = engine.world.part(hwall).unwrap();
        assert_eq!(
            (wp.pos.0, wp.size.0),
            (80, 24),
            "left wall fragment must stop at x=104 (166-64=102 -> 96+8=104), got pos={} w={}",
            wp.pos.0,
            wp.size.0
        );
        engine.world.end_run();

        // 4. PART37.PAR (Hedge Trimmers) truncates uneven outline to vertex_count = 7 for all outlines,
        //    and flipped right-handle back edge triggers close (state=1).
        let raw37 = engine.assets.archive.get("PART37.PAR").expect("PART37.PAR");
        let par37 = ParAsset::from_bytes(raw37).expect("parse PART37.PAR");
        assert_eq!(par37.vertex_count, 7, "PART37.PAR vertex_count must be 15 / 2 = 7");
        for (i, ol) in par37.outlines.iter().enumerate() {
            assert_eq!(ol.len(), 7, "PART37.PAR outline {i} must have 7 vertices");
        }
        engine.start_workshop();
        let trim = engine.world.spawn_created_part(37, 200, 200, Some(true));
        if let Some(tp) = engine.world.part_mut(trim) {
            tp.flags2 |= 0x10;
        }
        engine.world.reset_part(trim, &engine.assets.part_anims);
        assert_eq!(engine.world.part(trim).unwrap().vertices.len(), 7);
        let pulse = engine.world.spawn_created_part(20, 255, 210, Some(false));
        if let Some(pp) = engine.world.part_mut(pulse) {
            pp.vel = (-1000, 0);
        }
        let _ = super::sim::behaviors::on_collide(&mut engine.world, pulse, trim, 6, 0x4000);
        assert_eq!(
            engine.world.part(trim).unwrap().state,
            1,
            "flipped Hedge Trimmers must close on back-handle edge 6"
        );

        // 5. update_part_forces sets terminal_velocity = 0x2600 - air (not 0x2600 - g).
        engine.world.gravity = 500;
        engine.world.air_density = 100;
        physics::update_part_forces(&mut engine.world);
        let (g, air) = physics::environment_forces(engine.world.gravity, engine.world.air_density);
        assert_ne!(g, air);
        assert_eq!(
            engine.world.part_types[0].terminal_velocity,
            0x2600 - air,
            "terminal_velocity must be 0x2600 - air (DOS motion.asm:512-514)"
        );
    }

    #[test]
    fn test_batch4d_apply_effects_teeter_slap_and_switch_collide() {
        use super::game::Tim2Engine;
        use super::sim::behaviors;
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        // 1. apply_effects respects push direction for Switch (21):
        //    frame < 4 only toggles on downward push (effect=1) hitting y+7;
        //    frame >= 4 only toggles on upward push (effect=0) hitting y+25.
        engine.start_workshop();
        let src = engine.world.spawn_created_part(139, 100, 100, Some(true));
        let sw = engine.world.spawn_created_part(21, 110, 95, Some(true));
        engine.world.reset_part(sw, &engine.assets.part_anims);
        if let Some(p) = engine.world.part_mut(sw) {
            p.frame = 0;
            p.saved_frame = 0;
            p.state = 0;
        }
        // Upward push (effect=0) must NOT toggle a switch at frame 0.
        behaviors::apply_effects(&mut engine.world, src, 0, 0, 40, -10, 30);
        assert_eq!(engine.world.part(sw).unwrap().frame, 0);
        // Downward push (effect=1) hitting sw.y+7=102 DOES toggle frame 0 -> 4.
        behaviors::apply_effects(&mut engine.world, src, 1, 0, 40, -10, 30);
        assert_eq!(engine.world.part(sw).unwrap().frame, 4);
        assert_eq!(engine.world.part(sw).unwrap().state, 1);
        // Downward push (effect=1) must NOT toggle a switch at frame 4.
        behaviors::apply_effects(&mut engine.world, src, 1, 0, 40, -10, 35);
        assert_eq!(engine.world.part(sw).unwrap().frame, 4);
        // Upward push (effect=0) hitting sw.y+25=120 DOES toggle frame 4 -> 0.
        behaviors::apply_effects(&mut engine.world, src, 0, 0, 40, 10, 30);
        assert_eq!(engine.world.part(sw).unwrap().frame, 0);
        assert_eq!(engine.world.part(sw).unwrap().state, 0);

        // 2. Teeter-Totter (139) transitioning 1->0 slaps a Hamster Cage (6) on its right side (#057 pattern).
        engine.start_workshop();
        let tt = engine.world.spawn_created_part(139, 344, 288, Some(true));
        if let Some(p) = engine.world.part_mut(tt) {
            p.frame = 1;
            p.prev_frame = 1;
            p.state = -1;
            p.force = 10000;
        }
        engine.world.reset_part(tt, &engine.assets.part_anims);
        let cage = engine.world.spawn_created_part(6, 392, 264, Some(true));
        engine.world.reset_part(cage, &engine.assets.part_anims);
        engine.world.begin_run();
        engine.world.step();
        assert_eq!(engine.world.part(tt).unwrap().frame, 0);
        assert_ne!(
            engine.world.part(cage).unwrap().state,
            0,
            "teeter-totter 1->0 transition must slap hamster cage via apply_effects"
        );
        engine.world.end_run();

        // 3. Diagonal bowling ball (43) dropping onto Switch (21) toggles it in #104 (Laser Coffee).
        engine.load_puzzle(103, false).expect("load #104 Laser Coffee");
        engine.world.begin_run();
        let mut sw_toggled = false;
        for _ in 0..30 {
            engine.world.step();
            if engine.world.part(11).map(|p| p.state != 0).unwrap_or(false) {
                sw_toggled = true;
                break;
            }
        }
        assert!(sw_toggled, "#104 switch 11 must toggle when bowling ball hits it");
        engine.world.end_run();
    }

    #[test]
    fn level_load_solution_strips_0x0100_decoys() {
        use super::game::Tim2Engine;
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        // #074 (Fire Ball): decoys have (flags3 & 0x0100) != 0 and (flags3 & 0x0040) == 0.
        engine.load_puzzle_solution(73).expect("load #074 solution");
        assert!(
            !engine.world.bin_slots.is_empty(),
            "#074 solution mode must move decoy parts into the parts bin"
        );
        for &id in engine
            .world
            .static_ids
            .iter()
            .chain(engine.world.dynamic_ids.iter())
        {
            let p = engine.world.part(id).unwrap();
            let is_locked = (p.flags3 & 0x0040) != 0;
            let is_decoy = (p.flags3 & 0x0100) != 0;
            assert!(
                is_locked || !is_decoy,
                "unlocked decoy part id={} type={} f3={:#x} must be moved to bin",
                p.id,
                p.part_type,
                p.flags3
            );
            if (p.flags3 & 0x0140) == 0 {
                assert_eq!(
                    p.flags & 0x8000,
                    0,
                    "solution part id={} type={} should be unlocked",
                    p.id,
                    p.part_type
                );
            } else if is_locked {
                assert_ne!(
                    p.flags & 0x8000,
                    0,
                    "pre-placed locked part id={} type={} must stay locked",
                    p.id,
                    p.part_type
                );
            }
        }
    }

    #[test]
    fn find_neighbors_uses_live_anim_bounds_for_cat_can_opener() {
        use super::game::Tim2Engine;
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        // #056 (Kitty in a Cage): Cat 12 (id=33) faces left toward Can Opener 67 (id=10).
        engine.load_puzzle_solution(55).expect("load #056 solution");
        let open_frame = engine.world.anim_count(67).saturating_sub(1) as i32;
        if let Some(can) = engine.world.part_mut(10) {
            can.frame = open_frame;
        }
        let limits_closed_or_open = engine
            .world
            .find_neighbors(33, 0x3000, -400, 0, 0, 0);
        let found = limits_closed_or_open.iter().find(|&&(qid, _, _)| qid == 10);
        assert!(
            found.is_some(),
            "Cat id=33 must find Can Opener id=10 via find_neighbors"
        );
        let (_, sep_x, _) = *found.unwrap();
        assert!(
            sep_x.abs() < 224 || {
                // Confirm live limits actually expanded beyond static pos+size if DOS expects <224.
                let (_, qr, _, _) = engine
                    .world
                    .part_neighbor_limits(engine.world.part(10).unwrap());
                let (cl, _, _, _) = engine
                    .world
                    .part_neighbor_limits(engine.world.part(33).unwrap());
                cl - qr == sep_x.abs()
            },
            "find_neighbors separation_x={sep_x} mismatch against live limits"
        );
    }

    #[test]
    fn trap_door_73_uses_inclusive_find_neighbors_for_flush_ball() {
        use super::game::Tim2Engine;
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        engine.start_workshop();
        let door = engine.world.spawn_created_part(73, 200, 200, Some(true));
        engine.world.reset_part(door, &engine.assets.part_anims);
        if let Some(p) = engine.world.part_mut(door) {
            p.state = 1;
            p.frame = 1;
        }
        let (_, _, dt, _) = engine.world.part_neighbor_limits(engine.world.part(door).unwrap());
        let ball = engine.world.spawn_created_part(0, 208, dt - 32, Some(false));
        engine.world.reset_part(ball, &engine.assets.part_anims);
        let (_, _, _, bb) = engine.world.part_neighbor_limits(engine.world.part(ball).unwrap());
        let shift_y = dt - bb;
        if let Some(bp) = engine.world.part_mut(ball) {
            bp.pos.1 += shift_y;
            bp.sync_fixed_from_pos();
        }
        // Confirm ball bottom is exactly flush with trap door top (`qb == t`).
        let (_, _, dt_check, _) = engine.world.part_neighbor_limits(engine.world.part(door).unwrap());
        let (_, _, _, bb_check) = engine.world.part_neighbor_limits(engine.world.part(ball).unwrap());
        assert_eq!(bb_check, dt_check, "ball must rest flush on trap door top");

        super::sim::behaviors::mechanical::update(&mut engine.world, door, 73);
        assert!(
            engine.world.part(ball).unwrap().vel.1 >= 0x800,
            "trap door frame 2 must kick flush ball downward by +0x800"
        );

        // Also verify #175 solves cleanly with its embedded solution.
        engine.load_puzzle_solution(174).expect("load #175 solution");
        engine.world.begin_run();
        let mut solved = false;
        for _ in 0..2400 {
            engine.world.step();
            if engine.world.goal_status == 2 {
                solved = true;
                break;
            }
        }
        assert!(solved, "#175 must solve once trap door 73 uses find_neighbors");
    }

    #[test]
    fn laser_pops_dynamic_balloon_4_in_beam_contact() {
        use super::game::Tim2Engine;
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        // Synthetic test: Red laser pointing right toward a dynamic Balloon (4).
        engine.start_workshop();
        let laser = engine.world.spawn_created_part(91, 100, 150, Some(true));
        if let Some(lp) = engine.world.part_mut(laser) {
            lp.frame = 0;
            lp.saved_frame = 0;
            lp.state = 1;
        }
        engine.world.reset_part(laser, &engine.assets.part_anims);
        let balloon = engine.world.spawn_created_part(4, 240, 152, Some(false));
        engine.world.reset_part(balloon, &engine.assets.part_anims);

        super::sim::behaviors::electric_light::trace_all_lasers(&mut engine.world);
        super::sim::behaviors::electric_light::check_all_lasers(&mut engine.world);
        assert_eq!(
            engine.world.part(balloon).unwrap().state,
            1,
            "laser beam_contact must pop dynamic Balloon (4)"
        );

        // Also verify #051 (Beach Blast) solves cleanly with its embedded solution.
        engine.load_puzzle_solution(50).expect("load #051 solution");
        engine.world.begin_run();
        let mut solved = false;
        for _ in 0..2400 {
            engine.world.step();
            if engine.world.goal_status == 2 {
                solved = true;
                break;
            }
        }
        assert!(solved, "#051 (Beach Blast) must solve once lasers trace static-only first");
    }

    #[test]
    fn gear_push_up_and_push_left_match_dos_positive_threshold() {
        use super::game::Tim2Engine;
        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        engine.start_workshop();
        let gear = engine.world.spawn_created_part(86, 100, 100, Some(true));
        if let Some(gp) = engine.world.part_mut(gear) {
            gp.span_b[0] = 2; // positive spin
        }
        let ball = engine.world.spawn_created_part(0, 100, 80, Some(false));

        // Edge 4 -> push_left(speed=0x1000): starting at 0x1800, 0x1800 - 0x1000 = 0x0800 < +0x1000 -> snaps to -0x1000!
        if let Some(bp) = engine.world.part_mut(ball) {
            bp.vel = (0x1800, 0);
        }
        assert!(super::sim::behaviors::motors::on_collide(&mut engine.world, ball, gear, 86, 4, 0));
        assert_eq!(
            engine.world.part(ball).unwrap().vel.0,
            -0x1000,
            "push_left must snap to -speed when (vx - speed) < +speed"
        );

        // Edge 6 -> push_up(speed=0x1000): starting at 0x1800, 0x1800 - 0x1000 = 0x0800 < +0x1000 -> snaps to -0x1000!
        if let Some(bp) = engine.world.part_mut(ball) {
            bp.vel = (0, 0x1800);
        }
        assert!(super::sim::behaviors::motors::on_collide(&mut engine.world, ball, gear, 86, 6, 0));
        assert_eq!(
            engine.world.part(ball).unwrap().vel.1,
            -0x1000,
            "push_up must snap to -speed when (vy - speed) < +speed"
        );

        // Edge 5 -> push_left(half=0x800) and push_up(half=0x800): starting at (0x0C00, 0x0C00) -> both < +0x800 -> (-0x800, -0x800).
        if let Some(bp) = engine.world.part_mut(ball) {
            bp.vel = (0x0C00, 0x0C00);
        }
        assert!(super::sim::behaviors::motors::on_collide(&mut engine.world, ball, gear, 86, 5, 0));
        assert_eq!(engine.world.part(ball).unwrap().vel, (-0x800, -0x800));
    }

    #[test]
    fn pulley_does_not_reorient_mid_run_and_level_87_solves() {
        use super::game::Tim2Engine;
        use super::sim::belts_ropes::{connect_rope, update_all_belts_and_ropes};

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");

        // 1. `update_all_belts_and_ropes` must not reorient pulleys while `world.running == true`
        //    (`src/connect.c:orient_pulley` is edit-mode only).
        engine.start_workshop();
        let a = engine.world.spawn_created_part(23, 100, 100, Some(true));
        let pul = engine.world.spawn_created_part(7, 200, 100, Some(true));
        let b = engine.world.spawn_created_part(23, 200, 260, Some(true));
        engine.world.reset_part(a, &engine.assets.part_anims);
        engine.world.reset_part(pul, &engine.assets.part_anims);
        engine.world.reset_part(b, &engine.assets.part_anims);
        let _rope = connect_rope(&mut engine.world, 10, a, 0, &[pul], b, 0)
            .expect("connect rope through pulley");
        engine.world.begin_run();
        let initial_frame = engine.world.part(pul).unwrap().frame;
        let initial_anchors = engine.world.part(pul).unwrap().anchors;
        // Move endpoint `b` sharply so an edit-mode `orient_pulley` would rotate the pulley quadrant.
        if let Some(bp) = engine.world.part_mut(b) {
            bp.pos = (320, 40);
        }
        update_all_belts_and_ropes(&mut engine.world);
        let after = engine.world.part(pul).unwrap();
        assert_eq!(after.frame, initial_frame, "pulley frame must stay fixed mid-run");
        assert_eq!(after.anchors, initial_anchors, "pulley anchors must stay fixed mid-run");
        engine.world.end_run();

        // 2. `#087` Blow Up (`MLEV21.LEV`, index 86) solves cleanly in mode 9 (embedded solution).
        engine.load_puzzle_solution(86).expect("load #087 Blow Up solution");
        engine.puzzle_splash_ticks = 0;
        engine.world.begin_run();
        let mut solved_tick = None;
        for t in 1..=2400 {
            engine.world.step();
            if engine.world.goal_status == 2 {
                solved_tick = Some(t);
                break;
            }
        }
        engine.world.end_run();
        assert!(
            solved_tick.is_some(),
            "MLEV21.LEV (#087 Blow Up) must solve in mode 9"
        );
    }

    #[test]
    fn level_42_remote_control_pairing_bin_placement_detonation_and_removal() {
        use super::game::Tim2Engine;

        let mut engine = Tim2Engine::new(load_game_archive()).expect("create engine");
        engine.enhanced_mode = true;
        engine.puzzle_splash_ticks = 0;

        // 1. Load Level #42 ("Yellow Brick Path", ELEV2.LEV, index 41) in Puzzle mode.
        engine.load_puzzle(41, true).expect("load level #42");
        engine.puzzle_splash_ticks = 0;
        let rc_slot = engine
            .world
            .bin_slots
            .iter()
            .position(|s| s.part_type == 22)
            .expect("Remote Control (22) must be in bin");
        assert_eq!(engine.world.bin_slots[rc_slot].count, 1);
        assert!(
            engine.world.bin_slots.iter().all(|s| s.part_type != 55),
            "RC Explosives (55) must NEVER appear as a standalone item in the Parts Bin"
        );

        // 2. Live-drag Remote Control (22) from bin, move to (520, 240), and drop it.
        assert!(engine.begin_live_bin_drag(rc_slot, 520, 240));
        // While dragging 22, paired 55 must NOT be spawned yet.
        assert!(
            !engine.world.parts.iter().any(|p| p.part_type == 55),
            "paired 55 must not spawn while still dragging 22"
        );
        engine.on_mouse_move(520, 240);
        engine.on_mouse_up(520, 240);

        // Dropping 22 must immediately spawn a paired 55 and enter `place_paired`.
        assert_eq!(
            engine.drag_kind_str(),
            "place_paired",
            "dropping 22 must enter follow-up placement mode for paired 55"
        );
        let rc_id = engine
            .world
            .parts
            .iter()
            .find(|p| p.part_type == 22)
            .map(|p| p.id)
            .expect("placed 22");
        let exp_id = engine
            .world
            .parts
            .iter()
            .find(|p| p.part_type == 55)
            .map(|p| p.id)
            .expect("spawned paired 55");
        let rc = engine.world.part(rc_id).unwrap();
        let ex = engine.world.part(exp_id).unwrap();
        assert_eq!(rc.links[1], Some(exp_id), "22.links[1] must reference paired 55");
        assert_eq!(ex.links[1], Some(rc_id), "55.links[1] must reference paired 22");
        assert_eq!(ex.flags & 0x0010, 0, "paired 55 must not keep transient spawn flag");

        // Moving cursor without holding mouse button repositions paired 55; clicking places it.
        engine.on_mouse_move(400, 120);
        let moved_pos = engine.world.part(exp_id).unwrap().pos;
        engine.on_mouse_down(400, 120, false);
        assert_eq!(engine.drag_kind_str(), "none");
        assert_eq!(engine.world.part(exp_id).unwrap().pos, moved_pos);

        // 3. Dropping cheese (52) straight onto placed Remote Control (22) detonates paired 55!
        let rc_pos = engine.world.part(rc_id).unwrap().pos;
        let cheese = engine.world.spawn_part_by_type(52, rc_pos.0 + 4, rc_pos.1 - 24, &engine.assets.part_anims);
        assert!(engine.world.part(cheese).is_some());
        engine.world.begin_run();
        for _ in 0..120 {
            engine.world.step();
        }
        let rc_after = engine.world.part(rc_id).unwrap();
        let ex_after = engine.world.part(exp_id).unwrap();
        let ch_after = engine.world.part(cheese).unwrap();
        assert_ne!(
            ex_after.flags2 & 0x2000,
            0,
            "paired RC Explosives (55) must detonate when cheese drops onto Remote Control (22): rc=pos{:?} s={} f={} l1={:?}, ex=pos{:?} s={} f={} f2={:#x}, cheese=pos{:?} c={:?}",
            rc_after.pos, rc_after.state, rc_after.frame, rc_after.links[1],
            ex_after.pos, ex_after.state, ex_after.frame, ex_after.flags2,
            ch_after.pos, ch_after.contact_part
        );
        engine.world.end_run();
        engine.world.return_part_to_bin(cheese);

        // 4. Deleting paired 55 removes BOTH 55 and 22, returning 1x 22 (and 0x 55) to the bin.
        engine.world.return_part_to_bin(exp_id);
        assert!(engine.world.part(exp_id).is_none());
        assert!(engine.world.part(rc_id).is_none());
        assert_eq!(
            engine.world.bin_slots.iter().filter(|s| s.part_type == 22).map(|s| s.count).sum::<i32>(),
            1,
            "removing paired 55 must return 1x Remote Control (22) to the bin"
        );
        assert!(
            engine.world.bin_slots.iter().all(|s| s.part_type != 55),
            "removing paired 55 must never add 55 to the bin"
        );

        // 5. #087 (MLEV21.LEV) in Puzzle mode also keeps 55 out of the bin (while 22 is unlocked/paired).
        engine.load_puzzle(86, true).expect("load #087");
        assert!(
            engine.world.bin_slots.iter().all(|s| s.part_type != 55),
            "#087 Puzzle mode bin must never contain standalone RC Explosives (55)"
        );
        assert!(
            engine.world.bin_slots.iter().any(|s| s.part_type == 22),
            "#087 Puzzle mode bin must contain paired Remote Control (22)"
        );
    }
}
