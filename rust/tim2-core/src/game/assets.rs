use crate::res::anim::AnimAsset;
use crate::res::audio_bank::parse_id_name_res;
use crate::res::bitmap::{BitmapAsset, BitmapFrame};
use crate::res::font::FontAsset;
use crate::res::iface::InterfaceAsset;
use crate::res::level::LevelData;
use crate::res::palette::Palette;
use crate::res::part_par::ParAsset;
use crate::res::screen::ScreenImage;
use crate::res::sound::load_raw_sfx;
use crate::res::strings::{
    parse_cursor_points, parse_info_res, parse_levels_inf, parse_part_names_from_solve,
    parse_progpart_res, parse_res_id_map, parse_res_lines, LevelText, ProgChoice,
};
use crate::res::ResourceArchive;
use std::collections::HashMap;

/// Loads and caches original decoded assets directly from `ResourceArchive`
/// at runtime (zero pre-extraction to disk).
pub struct AssetCache {
    pub archive: ResourceArchive,
    pub game_palette: Palette,
    pub sierra_palette: Palette,
    pub title_palette: Palette,
    pub sierra_screen: Option<ScreenImage>,
    pub title_screen: Option<ScreenImage>,
    pub sys_font: FontAsset,
    pub small_font: FontAsset,
    pub title_font: FontAsset,
    pub bitmaps: HashMap<String, BitmapAsset>,
    pub part_anims: HashMap<u16, AnimAsset>,
    pub part_pars: HashMap<u16, ParAsset>,
    pub ui_anims: HashMap<String, AnimAsset>,
    pub interfaces: HashMap<String, InterfaceAsset>,
    pub cursor_points: Vec<(i32, i32)>,
    pub levels_inf: Vec<LevelText>,
    pub descript_res: HashMap<u32, String>,
    pub credits_lines: Vec<String>,
    pub part_names: Vec<String>,
    pub icon_banks: Vec<BitmapAsset>,
    pub part_info: Vec<(String, String)>,
    pub prog_choices: HashMap<u16, Vec<ProgChoice>>,
    pub profesor_lines: Vec<String>,
    pub music_tracks: Vec<(i32, String)>,
    pub sound_names: Vec<(i32, String)>,
    pub binsolve_lines: Vec<String>,
    pub help_entries: Vec<(u32, String)>,
}

impl AssetCache {
    pub fn load(archive: ResourceArchive) -> Result<Self, String> {
        let game_palette = archive
            .get("TIM.PAL")
            .and_then(|d| Palette::from_bytes(d).ok())
            .unwrap_or_default();
        let sierra_palette = archive
            .get("SIERRA.PAL")
            .and_then(|d| Palette::from_bytes(d).ok())
            .unwrap_or_else(|| game_palette.clone());
        let title_palette = archive
            .get("TITLE.PAL")
            .and_then(|d| Palette::from_bytes(d).ok())
            .unwrap_or_else(|| game_palette.clone());

        let sierra_screen = archive
            .get("SIERRA.SCR")
            .and_then(|d| ScreenImage::from_bytes(d).ok());
        let title_screen = archive
            .get("TITLE.SCR")
            .and_then(|d| ScreenImage::from_bytes(d).ok());

        let sys_font = FontAsset::from_bytes(
            archive.get("SYS12.FNT").ok_or("Missing SYS12.FNT")?,
        )?;
        let small_font = FontAsset::from_bytes(
            archive.get("MEMOFNT8.FNT").ok_or("Missing MEMOFNT8.FNT")?,
        )?;
        let title_font = archive
            .get("RMN1_18.FNT")
            .and_then(|d| FontAsset::from_bytes(d).ok())
            .unwrap_or_else(|| sys_font.clone());

        let mut bitmaps = HashMap::new();
        let mut part_anims = HashMap::new();
        let mut part_pars = HashMap::new();

        // Preload core part metadata & animations from the in-memory archive.
        for ty in 0..149u16 {
            let par_name = format!("PART{}.PAR", ty);
            if let Some(d) = archive.get(&par_name) {
                if let Ok(par) = ParAsset::from_bytes(d) {
                    part_pars.insert(ty, par);
                }
            }
            let anm_name = format!("PART{}.ANM", ty);
            if let Some(d) = archive.get(&anm_name) {
                if let Ok(anm) = AnimAsset::from_bytes(d) {
                    for bn in &anm.bitmap_names {
                        let key = bn.to_ascii_uppercase();
                        if !bitmaps.contains_key(&key) {
                            if let Some(bd) = archive.get(&key) {
                                if let Ok(bmp) = BitmapAsset::from_bytes(bd) {
                                    bitmaps.insert(key, bmp);
                                }
                            }
                        }
                    }
                    part_anims.insert(ty, anm);
                }
            }
        }

        // Preload core UI interfaces & their referenced animations/bitmaps.
        let mut ui_anims = HashMap::new();
        let mut interfaces = HashMap::new();
        for itf_name in [
            "MAINMENU.ITF",
            "CNTRLPNL.ITF",
            "PARTSBIN.ITF",
            "GOALBAR.ITF",
            "HEDTOHED.ITF",
            "TOUR.ITF",
            "MUSICBOX.ITF",
            "CREDITS.ITF",
            "BINSOLVE.ITF",
            "SIGNIN.ITF",
        ] {
            if let Some(d) = archive.get(itf_name) {
                if let Ok(itf) = InterfaceAsset::from_bytes(d) {
                    let anm_key = itf.anim_name.to_ascii_uppercase();
                    if !ui_anims.contains_key(&anm_key) {
                        if let Some(ad) = archive.get(&anm_key) {
                            if let Ok(anm) = AnimAsset::from_bytes(ad) {
                                for bn in &anm.bitmap_names {
                                    let bk = bn.to_ascii_uppercase();
                                    if !bitmaps.contains_key(&bk) {
                                        if let Some(bd) = archive.get(&bk) {
                                            if let Ok(bmp) = BitmapAsset::from_bytes(bd) {
                                                bitmaps.insert(bk, bmp);
                                            }
                                        }
                                    }
                                }
                                ui_anims.insert(anm_key, anm);
                            }
                        }
                    }
                    interfaces.insert(itf_name.to_string(), itf);
                }
            }
        }

        // Preload extra UI bitmaps used for backdrops, cursors, handles, and Professor Tim.
        for bmp_name in [
            "MAINBUTN.BMP",
            "CURSORS.BMP",
            "HANDLES.BMP",
            "SIGN_IN.BMP",
            "PROFESR1.BMP",
            "PROFESR2.BMP",
            "PROFESR3.BMP",
            "BUTTONS.BMP",
            "CREDITS.BMP",
        ] {
            if !bitmaps.contains_key(bmp_name) {
                if let Some(bd) = archive.get(bmp_name) {
                    if let Ok(bmp) = BitmapAsset::from_bytes(bd) {
                        bitmaps.insert(bmp_name.to_string(), bmp);
                    }
                }
            }
        }

        // Preload `HANDLES.ANM`, `PROFESOR.ANM`, `PROFESR2.ANM`, and `CREDITS.ANM`.
        for anm_name in ["HANDLES.ANM", "PROFESOR.ANM", "PROFESR2.ANM", "CREDITS.ANM"] {
            if let Some(ad) = archive.get(anm_name) {
                if let Ok(anm) = AnimAsset::from_bytes(ad) {
                    for bn in &anm.bitmap_names {
                        let bk = bn.to_ascii_uppercase();
                        if !bitmaps.contains_key(&bk) {
                            if let Some(bd) = archive.get(&bk) {
                                if let Ok(bmp) = BitmapAsset::from_bytes(bd) {
                                    bitmaps.insert(bk, bmp);
                                }
                            }
                        }
                    }
                    ui_anims.insert(anm_name.to_string(), anm);
                }
            }
        }

        // Preload original Parts Bin icon sheets `ICONS1.BMP`..`ICONS10.BMP` (`src/partbin.c:576-601`).
        let mut icon_banks = Vec::with_capacity(10);
        for i in 1..=10 {
            let name = format!("ICONS{}.BMP", i);
            if let Some(bd) = archive.get(&name) {
                if let Ok(bmp) = BitmapAsset::from_bytes(bd) {
                    icon_banks.push(bmp);
                }
            }
        }

        let cursor_points = archive
            .get("CURSOR.RES")
            .map(parse_cursor_points)
            .unwrap_or_default();
        let levels_inf = archive
            .get("LEVELS.INF")
            .map(parse_levels_inf)
            .unwrap_or_default();
        let descript_res = archive
            .get("DESCRIPT.RES")
            .map(parse_res_id_map)
            .unwrap_or_default();
        let credits_lines = archive
            .get("CREDITS.RES")
            .map(parse_res_lines)
            .unwrap_or_default();
        let part_names = archive
            .get("SOLVE.RES")
            .map(parse_part_names_from_solve)
            .unwrap_or_default();
        let part_info = archive
            .get("INFO.RES")
            .map(parse_info_res)
            .unwrap_or_default();
        let prog_choices = archive
            .get("PROGPART.RES")
            .map(parse_progpart_res)
            .unwrap_or_default();
        let profesor_lines = archive
            .get("PROFESOR.RES")
            .map(parse_res_lines)
            .unwrap_or_default();
        let music_tracks = archive
            .get("MUSIC.RES")
            .map(parse_id_name_res)
            .unwrap_or_default();
        let sound_names = archive
            .get("SOUND.RES")
            .map(parse_id_name_res)
            .unwrap_or_default();
        let binsolve_lines = archive
            .get("BINSOLVE.RES")
            .map(parse_res_lines)
            .unwrap_or_default();
        let mut help_entries: Vec<(u32, String)> = archive
            .get("HELP.RES")
            .map(parse_res_id_map)
            .unwrap_or_default()
            .into_iter()
            .collect();
        help_entries.sort_by_key(|(id, _)| *id);

        Ok(Self {
            archive,
            game_palette,
            sierra_palette,
            title_palette,
            sierra_screen,
            title_screen,
            sys_font,
            small_font,
            title_font,
            bitmaps,
            part_anims,
            part_pars,
            ui_anims,
            interfaces,
            cursor_points,
            levels_inf,
            descript_res,
            credits_lines,
            part_names,
            icon_banks,
            part_info,
            prog_choices,
            profesor_lines,
            music_tracks,
            sound_names,
            binsolve_lines,
            help_entries,
        })
    }

    pub fn reload_language(&mut self, lang_name: &str, lang_dat: Vec<u8>) -> Result<(), String> {
        self.archive.set_language_data(lang_name, lang_dat)?;
        if let Some(d) = self.archive.get("LEVELS.INF") {
            self.levels_inf = parse_levels_inf(d);
        }
        if let Some(d) = self.archive.get("CREDITS.RES") {
            self.credits_lines = parse_res_lines(d);
        }
        if let Some(d) = self.archive.get("DESCRIPT.RES") {
            self.descript_res = parse_res_id_map(d);
        }
        if let Some(d) = self.archive.get("SYS12.FNT") {
            if let Ok(f) = FontAsset::from_bytes(d) {
                self.sys_font = f;
            }
        }
        Ok(())
    }

    pub fn load_level(&self, filename: &str) -> Result<LevelData, String> {
        let data = self
            .archive
            .get(filename)
            .ok_or_else(|| format!("Level not found: {}", filename))?;
        LevelData::from_bytes(data)
    }

    pub fn raw_sfx(&self, id: u32) -> Option<&[u8]> {
        load_raw_sfx(&self.archive, id)
    }

    pub fn part_name(&self, part_type: u16) -> String {
        self.part_info
            .get(part_type as usize)
            .map(|(t, _)| t.clone())
            .filter(|s| !s.is_empty())
            .or_else(|| self.part_names.get(part_type as usize).cloned())
            .unwrap_or_else(|| format!("Part {}", part_type))
    }

    /// Return the original parts bin icon matching `src/partbin.c:576-601`.
    pub fn part_icon(&self, part_type: u16) -> Option<&BitmapFrame> {
        let mut idx = part_type as usize;
        for bank in &self.icon_banks {
            if idx < bank.frames.len() {
                return Some(&bank.frames[idx]);
            }
            idx -= bank.frames.len();
        }
        self.icon_banks.first().and_then(|b| b.frames.first())
    }
}
