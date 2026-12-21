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

        // Puzzle Picker
        engine.on_mouse_down(120, 240, false); // button 16013
        engine.on_mouse_up(120, 240);
        assert_eq!(engine.mode, ScreenMode::PuzzlePicker);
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
}
