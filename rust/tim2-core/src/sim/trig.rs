use super::trig_table::{ATAN_TABLE, COS_TABLE};

#[inline]
pub fn trig_x(angle: i32) -> i32 {
    let mut a = ((angle.wrapping_add(0xC000)) as u16) >> 4;
    if (a & 0x800) != 0 {
        a = (0x1000u16).wrapping_sub(a);
    }
    COS_TABLE[(a as usize).min(2048)]
}

#[inline]
pub fn trig_y(angle: i32) -> i32 {
    let mut a = (angle as u16) >> 4;
    if (a & 0x800) != 0 {
        a = (0x1000u16).wrapping_sub(a);
    }
    COS_TABLE[(a as usize).min(2048)]
}

#[inline]
pub fn atan_lookup(index: i32) -> i32 {
    ATAN_TABLE[(index.clamp(0, 511)) as usize]
}

/// Ported from `src/trig.c:angle16`. Returns angle in 0..65536 units.
pub fn angle16(x: i32, y: i32) -> i32 {
    let sx = if x < 0 { -1 } else { 1 };
    let ax = x.abs();
    let sy = if y < 0 { -1 } else { 1 };
    let ay = y.abs();

    let mut ang = if ax == 0 {
        if ay == 0 {
            return 0;
        }
        1024
    } else if ay == 0 {
        0
    } else if ax == ay {
        512
    } else if ax > ay {
        atan_lookup(((ay as i64) << 9) as i32 / ax)
    } else {
        1024 - atan_lookup(((ax as i64) << 9) as i32 / ay)
    };

    if sx < 0 {
        ang = 2048 - ang;
    }
    if sy < 0 {
        ang = 4096 - ang;
    }
    (ang << 4) & 0xFFFF
}

/// Ported from `src/geometry.c:rotate_vector`.
pub fn rotate_vector(x: &mut i32, y: &mut i32, angle: i32) {
    let c = trig_y(angle) as i64;
    let s = trig_x(angle) as i64;
    let ox = *x as i64;
    let oy = *y as i64;
    let rx = ox * c - oy * s;
    let ry = ox * s + oy * c;
    *x = (rx >> 14) as i32;
    *y = (ry >> 14) as i32;
}

/// Ported from `src/geometry.c:vector_angle`.
pub fn vector_angle(mut x: i64, mut y: i64) -> i32 {
    let neg_x = x < 0;
    if neg_x {
        x = -x;
    }
    let neg_y = y < 0;
    if neg_y {
        y = -y;
    }
    let mut angle = if x == 0 {
        1024
    } else if y == 0 {
        0
    } else if x == y {
        512
    } else if x < y {
        1024 - atan_lookup(((x << 9) / y) as i32)
    } else {
        atan_lookup(((y << 9) / x) as i32)
    };
    if neg_x {
        angle = 2048 - angle;
    }
    if neg_y {
        angle = 4096 - angle;
    }
    angle -= 1024;
    (angle << 4) & 0xFFFF
}

#[inline]
pub fn between(val: i32, a: i32, b: i32) -> bool {
    if a > b {
        (val.wrapping_sub(b) as u32) <= (a.wrapping_sub(b) as u32)
    } else {
        (val.wrapping_sub(a) as u32) <= (b.wrapping_sub(a) as u32)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Edge {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
}

/// Ported from `src/geometry.c:intersect_edges`.
pub fn intersect_edges(a: &Edge, b: &Edge) -> Option<(i32, i32)> {
    let ay = (a.y1 - a.y2) as i64;
    let ax = (a.x1 - a.x2) as i64;
    let ac = a.x2 as i64 * ay - a.y2 as i64 * ax;
    let by = (b.y2 - b.y1) as i64;
    let bx = (b.x2 - b.x1) as i64;
    let bc = b.x1 as i64 * by - b.y1 as i64 * bx;
    let det = by * ax - ay * bx;
    let (x, y) = if det != 0 {
        let nx = bc * ax - ac * bx;
        let ny = ay * bc - by * ac;
        ((nx / det) as i32, (ny / det) as i32)
    } else if a.x1 as i64 * by + a.y1 as i64 * bx != 0 {
        (0, 0)
    } else {
        (a.x2, a.y2)
    };
    if between(x, a.x1, a.x2)
        && between(x, b.x1, b.x2)
        && between(y, a.y1, a.y2)
        && between(y, b.y1, b.y2)
    {
        Some((x, y))
    } else {
        None
    }
}

/// Ported from `src/geometry.c:adjust_edge`.
#[inline]
pub fn adjust_edge(e: &mut Edge) {
    let dx = e.x2 - e.x1;
    if dx > 0 {
        e.x2 += 1;
    } else if dx < 0 {
        e.x2 -= 1;
    }
    let dy = e.y2 - e.y1;
    if dy > 0 {
        e.y2 += 1;
    } else if dy < 0 {
        e.y2 -= 1;
    }
}
