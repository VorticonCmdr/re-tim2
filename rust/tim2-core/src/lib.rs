pub mod res;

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
    fn test_language_override_loads() {
        let mut arch = load_game_archive();
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let fr = std::fs::read(root.join("game/FRENCH.DAT")).expect("read FRENCH.DAT");
        arch.set_language_data("FRENCH.DAT", fr).expect("set french");
        let sys = arch.get("SYSTEM.RES").unwrap();
        assert!(sys.starts_with(b"Fran"), "expected French SYSTEM.RES, got {:?}", &sys[..20.min(sys.len())]);
    }
}
