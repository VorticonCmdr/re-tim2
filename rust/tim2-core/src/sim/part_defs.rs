use super::part_defs_table::{PART_TYPE_MAP, STATIC_PART_DESCS, StaticPartDesc};
use crate::res::part_par::{ParAsset, ParVertex};
use std::collections::HashMap;

pub const PART_TYPE_COUNT: usize = 281;

#[inline]
pub fn mapped_type(part_type: u16) -> usize {
    let idx = (part_type as usize).min(PART_TYPE_COUNT - 1);
    PART_TYPE_MAP[idx] as usize
}

#[inline]
pub fn part_desc(part_type: u16) -> &'static StaticPartDesc {
    &STATIC_PART_DESCS[mapped_type(part_type)]
}

/// Runtime part descriptor populated from `STATIC_PART_DESCS` + `PART{n}.PAR`.
#[derive(Clone, Debug)]
pub struct RuntimePartType {
    pub desc: StaticPartDesc,
    pub density: i32,
    pub mass: i32,
    pub bounce: i32,
    pub friction: i32,
    pub acceleration: i32,
    pub terminal_velocity: i32,
    pub min_size: (i32, i32),
    pub max_size: (i32, i32),
    pub extent: (i32, i32),
    pub par_options: u16,
    pub orig_frame_count: usize,
    pub vertex_count: usize,
    pub shared_outlines: Vec<Vec<ParVertex>>,
}

impl RuntimePartType {
    pub fn from_static(desc: StaticPartDesc) -> Self {
        Self {
            desc,
            density: 100,
            mass: 1000,
            bounce: 128,
            friction: 64,
            acceleration: 0,
            terminal_velocity: 0x2600,
            min_size: (16, 16),
            max_size: (256, 256),
            extent: (desc.size.0 as i32, desc.size.1 as i32),
            par_options: 0,
            orig_frame_count: 0,
            vertex_count: desc.vertex_count.max(0) as usize,
            shared_outlines: Vec::new(),
        }
    }

    pub fn apply_par(&mut self, par: &ParAsset) {
        self.density = par.density as i32;
        self.mass = par.mass as i32;
        if self.mass == 0 {
            self.mass = 1000;
        }
        self.bounce = par.bounce as i32;
        self.friction = par.friction as i32;
        self.terminal_velocity = par.terminal_velocity as i32;
        self.min_size = (par.min_size.0 as i32, par.min_size.1 as i32);
        self.max_size = (par.max_size.0 as i32, par.max_size.1 as i32);
        if par.extent.0 > 0 || par.extent.1 > 0 {
            self.extent = (par.extent.0 as i32, par.extent.1 as i32);
        }
        self.par_options = par.options;
        self.orig_frame_count = par.orig_frame_count;
        if par.vertex_count > 0 {
            self.vertex_count = par.vertex_count;
            self.shared_outlines = par.outlines.clone();
        }
    }
}

pub fn build_runtime_part_types(pars: &HashMap<u16, ParAsset>) -> Vec<RuntimePartType> {
    let mut table: Vec<RuntimePartType> = STATIC_PART_DESCS
        .iter()
        .copied()
        .map(RuntimePartType::from_static)
        .collect();
    for (&ty, par) in pars {
        if (ty as usize) < table.len() {
            table[ty as usize].apply_par(par);
        }
    }
    // Share vertices matching `init_wall` / `init_laser` in original C.
    for target in [99usize, 100, 101, 102, 126] {
        if table[target].shared_outlines.is_empty() && !table[2].shared_outlines.is_empty() {
            table[target].shared_outlines = table[2].shared_outlines.clone();
            table[target].vertex_count = table[2].vertex_count;
            table[target].par_options = table[2].par_options;
            table[target].orig_frame_count = table[2].orig_frame_count;
        }
    }
    for target in [92usize, 93] {
        if table[target].shared_outlines.is_empty() && !table[91].shared_outlines.is_empty() {
            table[target].shared_outlines = table[91].shared_outlines.clone();
            table[target].vertex_count = table[91].vertex_count;
            table[target].par_options = table[91].par_options;
            table[target].orig_frame_count = table[91].orig_frame_count;
        }
    }
    table
}
