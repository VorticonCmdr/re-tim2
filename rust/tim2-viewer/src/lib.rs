//! Runtime asset inspection without Bevy, a canvas dependency or extracted resources.
use serde_json::{Value, json};
use tim2_core::{
    game::{AssetCache, Tim2Engine, engine::TOTAL_PUZZLES},
    gfx::{Framebuffer, render::render_world},
    res::{
        ResourceArchive, anim::AnimAsset, bitmap::BitmapAsset, font::FontAsset,
        iface::InterfaceAsset, palette::Palette, replay_ilbm::RecPlayer, screen::ScreenImage,
    },
    sim::SimWorld,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Viewer {
    cache: AssetCache,
    world: SimWorld,
    fb: Framebuffer,
}

// Keep the palette indices intact so switching palettes never requires re-decoding.
fn pixels(width: usize, height: usize, stride: usize, data: &[u8]) -> Vec<u8> {
    let mut packed = Vec::with_capacity(width * height + 4);
    packed.extend((width as u16).to_le_bytes());
    packed.extend((height as u16).to_le_bytes());
    if stride > 0 {
        for row in data.chunks_exact(stride).take(height) {
            packed.extend(&row[..width]);
        }
    }
    packed
}

#[wasm_bindgen]
impl Viewer {
    #[wasm_bindgen(constructor)]
    pub fn new(map: Vec<u8>, volume: Vec<u8>, lang: &str, dat: Vec<u8>) -> Result<Viewer, String> {
        let archive = ResourceArchive::from_bytes(map, volume, lang, dat, vec![], vec![])?;
        let mut cache = AssetCache::load(archive)?;
        // The game preloads only the interface assets needed for play.
        for name in cache.archive.list_names() {
            if let Some(data) = cache.archive.get(&name) {
                if name.ends_with(".BMP") && !cache.bitmaps.contains_key(&name) {
                    if let Ok(b) = BitmapAsset::from_bytes(data) {
                        cache.bitmaps.insert(name, b);
                    }
                } else if name.ends_with(".ANM") && !cache.ui_anims.contains_key(&name) {
                    if let Ok(a) = AnimAsset::from_bytes(data) {
                        cache.ui_anims.insert(name, a);
                    }
                } else if name.ends_with(".ITF") && !cache.interfaces.contains_key(&name) {
                    if let Ok(i) = InterfaceAsset::from_bytes(data) {
                        cache.interfaces.insert(name, i);
                    }
                }
            }
        }
        let world = SimWorld::new(&cache.part_pars);
        Ok(Viewer {
            cache,
            world,
            fb: Framebuffer::new(),
        })
    }

    pub fn catalog(&self) -> String {
        let a = &self.cache;
        let mut meta = serde_json::Map::new();
        for (name, b) in &a.bitmaps {
            meta.insert(
                name.clone(),
                json!({"frames":b.frames.len(),
                "sizes": b.frames.iter().map(|f|[f.width,f.height]).collect::<Vec<_>>()}),
            );
        }
        for (name, anim) in &a.ui_anims {
            let origins: Vec<_> = (0..anim.count())
                .map(|i| anim.frame_at(i).map(|f| [f.x, f.y]))
                .collect();
            let sounds: std::collections::BTreeSet<_> = (0..anim.count())
                .flat_map(|i| anim.frame_sounds(i))
                .collect();
            meta.insert(name.clone(),json!({"frames":anim.count(),"size":[anim.width,anim.height],
                "origins":origins,"sounds":sounds,
                "links":anim.bitmap_names,"tags":anim.tags.iter().map(|t|[t.id,t.frame]).collect::<Vec<_>>()}));
        }
        for (name, itf) in &a.interfaces {
            let widgets: Vec<_> = itf
                .widgets
                .iter()
                .map(|w| json!([w.id, w.widget_type, w.x, w.y, w.w, w.h, w.tag]))
                .collect();
            meta.insert(
                name.clone(),
                json!({"widgets":widgets,"links":[itf.anim_name],"version":itf.version}),
            );
        }
        for (&id, p) in &a.part_pars {
            let choices = a
                .prog_choices
                .get(&id)
                .into_iter()
                .flatten()
                .map(|c| json!([c.frame_tag, c.label]))
                .collect::<Vec<_>>();
            meta.insert(format!("PART{id}.PAR"),json!({"id":id,"name":a.part_name(id),
                "description":a.part_info.get(id as usize).map(|p|&p.1),
                "choices":choices,"mass":p.mass,"density":p.density,"bounce":p.bounce,"friction":p.friction,
                "terminal":p.terminal_velocity,"min":p.min_size,"max":p.max_size,"extent":p.extent,
                "options":p.options,"vertices":p.vertex_count,
                "outlines":p.outlines.iter().take(p.orig_frame_count).map(|v|v.iter().map(|p|[p.x,p.y]).collect::<Vec<_>>()).collect::<Vec<_>>()}));
        }
        let mut puzzle = SimWorld::new(&a.part_pars);
        for i in 0..TOTAL_PUZZLES {
            let file = Tim2Engine::puzzle_filename(i);
            if let Ok(l) = a.load_level(&file) {
                let info = a.levels_inf.get(i);
                let name = info
                    .map(|v| &v.name)
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&l.name);
                let goal = info
                    .map(|v| &v.goal)
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&l.goal);
                // Both save lists can contain locked pieces. Use the same bin
                // separation and connector rules as the playable puzzle.
                puzzle.load_level(&l, &a.part_anims, true);
                let bin: Vec<_> = puzzle
                    .bin_slots
                    .iter()
                    .flat_map(|slot| {
                        std::iter::repeat_n(slot.part_type, slot.count.max(0) as usize)
                    })
                    .collect();
                let parts: Vec<_> = puzzle
                    .parts
                    .iter()
                    .map(|p| {
                        json!([
                            p.part_type,
                            p.pos.0,
                            p.pos.1,
                            p.size.0,
                            p.size.1,
                            p.saved_frame,
                            p.flags2
                        ])
                    })
                    .collect();
                let goals: Vec<_> = l
                    .goals
                    .iter()
                    .map(|g| json!([g.part_index, g.first, g.last, g.count, g.x, g.y, g.w, g.h]))
                    .collect();
                let hints: Vec<_> = l
                    .hints
                    .iter()
                    .enumerate()
                    .map(|(i, h)| {
                        info.and_then(|v| v.hints.get(i))
                            .filter(|s| !s.is_empty())
                            .unwrap_or(&h.text)
                    })
                    .collect();
                meta.insert(
                    file,
                    json!({"name":name,"id":i+1,"description":goal,"hints":hints,"goals":goals,
                    "gravity":l.gravity,"air":l.air_density,"music":l.sound_id,"parts":parts,
                    "bin":bin}),
                );
            }
        }
        for file in a.archive.list_with_ext("FNT") {
            if let Ok(f) = FontAsset::from_bytes(a.archive.get(&file).unwrap()) {
                meta.insert(file,json!({"first":f.first_char,"count":f.char_count,"height":f.height,"width":f.max_width,"baseline":f.baseline}));
            }
        }
        Value::Object(meta).to_string()
    }

    pub fn palette(&self, name: &str) -> Result<Vec<u8>, String> {
        Ok(Palette::from_bytes(self.data(name)?)?.colors.concat())
    }

    pub fn replay(&self, name: &str) -> Result<String, String> {
        let mut rec = RecPlayer::from_bytes(self.data(name)?.to_vec());
        let mut frames = vec![];
        while let Some(p) = rec.next_frame() {
            frames.push([
                p.mouse_x,
                p.mouse_y,
                p.buttons,
                p.key_down,
                p.modifiers,
                p.pointer_x,
                p.pointer_y,
            ]);
        }
        Ok(json!(frames).to_string())
    }

    pub fn commands(&self, name: &str, index: usize) -> String {
        let Some(a) = self.cache.ui_anims.get(name) else {
            return "[]".into();
        };
        let Some(f) = a.frame_at(index) else {
            return "[]".into();
        };
        let mut pos = f.cmd_offset;
        let mut cmds = vec![];
        while let Some(&cmd) = a.commands.get(pos) {
            let Some(&len) = tim2_core::res::anim::COMMAND_WORDS.get(cmd as usize) else {
                break;
            };
            if cmd < 2 || pos + len > a.commands.len() {
                break;
            }
            cmds.push(&a.commands[pos..pos + len]);
            pos += len;
        }
        json!(cmds).to_string()
    }

    pub fn frame(&mut self, name: &str, index: usize) -> Result<Vec<u8>, String> {
        let a = &self.cache;
        let fb = &mut self.fb;
        match name.rsplit('.').next().unwrap_or("") {
            "BMP" | "PAR" => {
                let b = if name.ends_with(".PAR") {
                    a.part_icon(
                        name[4..name.len() - 4]
                            .parse()
                            .map_err(|_| "Invalid part")?,
                    )
                } else {
                    a.bitmaps.get(name).and_then(|b| b.frames.get(index))
                }
                .ok_or("Missing frame")?;
                Ok(pixels(
                    b.width as usize,
                    b.height as usize,
                    b.width as usize,
                    &b.pixels,
                ))
            }
            "SCR" => {
                let s = ScreenImage::from_bytes(self.data(name)?)?;
                Ok(pixels(
                    s.width as usize,
                    s.height as usize,
                    s.width as usize,
                    &s.pixels,
                ))
            }
            "ANM" => {
                let anim = a.ui_anims.get(name).ok_or("No animation")?;
                let f = anim.frame_at(index).ok_or("Missing animation frame")?;
                let (w, h) = (f.w.clamp(1, 640) as usize, f.h.clamp(1, 480) as usize);
                fb.clear(255);
                fb.draw_anim(
                    anim,
                    &a.bitmaps,
                    index,
                    -(f.x as i32),
                    -(f.y as i32),
                    0,
                    false,
                );
                Ok(pixels(w, h, 640, &fb.pixels))
            }
            "ITF" => {
                let itf = a.interfaces.get(name).ok_or("No interface")?;
                fb.clear(255);
                if let Some(anim) = a.ui_anims.get(&itf.anim_name.to_ascii_uppercase()) {
                    for w in &itf.widgets {
                        if w.tag == 0 {
                            continue;
                        }
                        let fi = anim.anim_start(w.tag as i32).max(0) as usize;
                        fb.draw_anim(
                            anim,
                            &a.bitmaps,
                            fi,
                            w.x as i32 + w.anim_x as i32,
                            w.y as i32 + w.anim_y as i32,
                            0,
                            false,
                        );
                    }
                }
                Ok(pixels(640, 480, 640, &fb.pixels))
            }
            "FNT" => {
                let font = FontAsset::from_bytes(a.archive.get(name).ok_or("No font")?)?;
                let cell = font.max_width as usize + 4;
                let line = font.height as usize + 3;
                let width = cell * 16;
                let height = (font.char_count as usize).div_ceil(16) * line;
                let mut sheet = vec![255; width * height];
                for i in 0..font.char_count as usize {
                    let ch = (font.first_char as usize + i) as u8 as char;
                    font.glyph_pixels(ch, |x, y| {
                        let col = i % 16 * cell + x as usize;
                        let row = i / 16 * line + y as usize;
                        if col < width {
                            sheet[row * width + col] = 0;
                        }
                    });
                }
                Ok(pixels(width, height, width, &sheet))
            }
            _ => Err(format!("No raster for {name}")),
        }
    }

    pub fn thumbnail(&mut self, name: &str) -> Result<Vec<u8>, String> {
        let current = std::mem::replace(&mut self.world, SimWorld::new(&self.cache.part_pars));
        let preview = self.scene(name, 0, false);
        self.world = current;
        preview
    }

    pub fn scene(&mut self, name: &str, steps: u32, goals: bool) -> Result<Vec<u8>, String> {
        let a = &self.cache;
        let world = &mut self.world;
        if !name.is_empty() {
            world.load_level(&a.load_level(name)?, &a.part_anims, true);
        }
        if steps > 0 && !world.running {
            world.begin_run();
        }
        for _ in 0..steps.min(10) {
            world.step();
        }
        world.sound_queue.clear();
        let fb = &mut self.fb;
        fb.clear(world.player_color);
        render_world(
            fb,
            world,
            &a.part_anims,
            &a.bitmaps,
            0,
            0,
            None,
            false,
            goals,
        );
        fb.sound_queue.clear();
        Ok(pixels(512, 377, 640, &fb.pixels))
    }
    pub fn physics(&mut self, gravity: i32, air: i32) {
        self.world.gravity = gravity;
        self.world.air_density = air;
        tim2_core::sim::physics::update_part_forces(&mut self.world);
    }
    pub fn states(&self) -> String {
        json!(
            self.world
                .parts
                .iter()
                .map(|p| json!([
                    p.part_type,
                    p.pos.0,
                    p.pos.1,
                    p.size.0,
                    p.size.1,
                    p.frame,
                    p.vel.0,
                    p.vel.1,
                    p.state
                ]))
                .collect::<Vec<_>>()
        )
        .to_string()
    }
}

impl Viewer {
    fn data(&self, name: &str) -> Result<&[u8], String> {
        self.cache
            .archive
            .get(name)
            .ok_or_else(|| format!("Missing {name}"))
    }
}

#[wasm_bindgen]
pub fn unpack(data: &[u8]) -> Result<Vec<u8>, String> {
    tim2_core::res::decompress::decompress_stream(data)
}
