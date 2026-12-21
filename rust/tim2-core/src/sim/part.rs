use super::trig::{adjust_edge, vector_angle, Edge};

pub type PartId = usize;

#[derive(Clone, Copy, Debug, Default)]
pub struct Vertex {
    pub x: i32,
    pub y: i32,
    pub angle: i32,
}

#[derive(Clone, Debug, Default)]
pub struct BeltState {
    pub owner: PartId,
    pub first: Option<PartId>,
    pub last: Option<PartId>,
    pub ends: [(i32, i32); 4],
}

#[derive(Clone, Debug, Default)]
pub struct RopeState {
    pub owner: PartId,
    pub first: Option<PartId>,
    pub last: Option<PartId>,
    pub saved_first: Option<PartId>,
    pub saved_last: Option<PartId>,
    pub first_slot: u8,
    pub last_slot: u8,
    pub length: i32,
    pub slack: i32,
    pub ends: [(i32, i32); 2],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MaterialState {
    pub density: i32,
    pub bounce: i32,
    pub friction: i32,
    pub acceleration: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Part {
    pub id: PartId,
    pub part_type: u16,
    pub flags: u16,
    pub flags2: u16,
    pub flags3: u16,
    pub frame: i32,
    pub prev_frame: i32,
    pub old_frame: i32,
    pub state: i32,
    pub fixed_x: i32,
    pub fixed_y: i32,
    pub pos: (i32, i32),
    pub prev_pos: (i32, i32),
    pub old_pos: (i32, i32),
    pub vel: (i32, i32),
    pub mass: i32,
    pub force: i32,
    pub extent: (i32, i32),
    pub size: (i32, i32),
    pub default_size: (i32, i32),
    pub hub: (i32, i32),
    pub contact: (i32, i32),
    pub radius: i32,
    pub belt: Option<BeltState>,
    pub ropes: [Option<RopeState>; 2],
    pub anchors: [(i32, i32); 2],
    pub links: [Option<PartId>; 6],
    pub material: Option<MaterialState>,
    pub socket: u8,
    pub vertices: Vec<Vertex>,
    pub saved_pos: (i32, i32),
    pub saved_frame: i32,
    pub saved_state: i32,
    pub saved_flags2: u16,
    pub span_a: [i32; 3],
    pub span_b: [i32; 3],
    pub timer: i32,
    pub beam_path: Vec<(i32, i32)>,
    pub contact_part: Option<PartId>,
    pub contact_side_a: bool,
    pub contact_side_b: bool,
    pub impact_angle: i32,
    pub edge: i32,
    pub carried_ids: Vec<PartId>,
}

impl Part {
    pub fn center(&self) -> (i32, i32) {
        (
            self.pos.0 + self.default_size.0 / 2,
            self.pos.1 + self.default_size.1 / 2,
        )
    }

    pub fn bounds(&self) -> (i32, i32, i32, i32) {
        let w = self.size.0.max(self.default_size.0).max(4);
        let h = self.size.1.max(self.default_size.1).max(4);
        (self.pos.0, self.pos.1, self.pos.0 + w, self.pos.1 + h)
    }

    pub fn sync_fixed_from_pos(&mut self) {
        self.fixed_x = self.pos.0 << 9;
        self.fixed_y = self.pos.1 << 9;
    }

    /// Ported verbatim from `src/physics.c:vertex_angles`.
    pub fn recompute_vertex_angles(&mut self) {
        let n = self.vertices.len();
        if n == 0 {
            return;
        }
        for i in 0..n {
            let next = (i + 1) % n;
            let mut e = Edge {
                x1: self.vertices[i].x,
                y1: self.vertices[i].y,
                x2: self.vertices[next].x,
                y2: self.vertices[next].y,
            };
            adjust_edge(&mut e);
            let dx = (e.x2 - e.x1) as i64;
            let dy = (e.y2 - e.y1) as i64;
            self.vertices[i].angle =
                (0xC000u16.wrapping_sub(vector_angle(dx, dy) as u16)) as i32;
        }
    }

    pub fn set_rect_vertices(&mut self) {
        let w = self.size.0.max(4) - 1;
        let h = self.size.1.max(4) - 1;
        self.vertices = vec![
            Vertex { x: 0, y: 0, angle: 0 },
            Vertex { x: w, y: 0, angle: 0 },
            Vertex { x: w, y: h, angle: 0 },
            Vertex { x: 0, y: h, angle: 0 },
        ];
        self.recompute_vertex_angles();
    }
}

#[derive(Clone, Debug, Default)]
pub struct Goal {
    pub part_id: Option<PartId>,
    pub part_type: u16,
    pub first: i32,
    pub last: i32,
    pub count: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Hint {
    pub x: i32,
    pub y: i32,
    pub direction: i32,
    pub text: String,
}
