//! Port of cs/sq12phase/Shape.java.
use super::full_cube::FullCube;

/// Number of distinct (top, bottom) shapes; tables have 2x entries (parity).
pub const N_SHAPES: usize = 3678;

pub(crate) const FACE_TURN_METRIC: i32 = 0;
pub(crate) const WCA_TURN_METRIC: i32 = 1;
/// Search.METRIC: only used by the optimal solver.
pub(crate) const METRIC: i32 = WCA_TURN_METRIC;

/// 1 = corner, 0 = edge.
const HALFLAYER: [i32; 13] = [
    0x00, 0x03, 0x06, 0x0c, 0x0f, 0x18, 0x1b, 0x1e, 0x30, 0x33, 0x36, 0x3c, 0x3f,
];

pub struct ShapeTables {
    pub shape_idx: Vec<i32>,
    pub shape_prun: Vec<i32>,
    pub shape_prun_opt: Vec<i32>,
    pub top_move: Vec<i32>,
    pub bottom_move: Vec<i32>,
    pub twist_move: Vec<i32>,
}

/// java.util.Arrays.binarySearch(int[], int).
pub(crate) fn java_binary_search(a: &[i32], key: i32) -> i32 {
    let mut low: i32 = 0;
    let mut high: i32 = a.len() as i32 - 1;
    while low <= high {
        let mid = ((low + high) as u32 >> 1) as i32;
        let mid_val = a[mid as usize];
        if mid_val < key {
            low = mid + 1;
        } else if mid_val > key {
            high = mid - 1;
        } else {
            return mid;
        }
    }
    -(low + 1)
}

pub(crate) fn get_shape2_idx(shape_idx: &[i32], shp: i32) -> i32 {
    java_binary_search(shape_idx, shp & 0xffffff) << 1 | shp >> 24
}

#[derive(Default)]
struct Shape {
    top: i32,
    bottom: i32,
    parity: i32,
}

impl Shape {
    fn get_idx(&self, shape_idx: &[i32]) -> i32 {
        java_binary_search(shape_idx, self.top << 12 | self.bottom) << 1 | self.parity
    }

    fn set_idx(&mut self, shape_idx: &[i32], idx: i32) {
        self.parity = idx & 1;
        self.top = shape_idx[(idx >> 1) as usize];
        self.bottom = self.top & 0xfff;
        self.top >>= 12;
    }

    fn layer_move(layer: &mut i32, parity: &mut i32) -> i32 {
        let mut mv = 0;
        let mut move_parity = 0;
        loop {
            if (*layer & 0x800) == 0 {
                mv += 1;
                *layer <<= 1;
            } else {
                mv += 2;
                *layer = (*layer << 2) ^ 0x3003;
            }
            move_parity = 1 - move_parity;
            if ((*layer & 0x3f).count_ones() & 1) == 0 {
                break;
            }
        }
        if (layer.count_ones() & 2) == 0 {
            *parity ^= move_parity;
        }
        mv
    }

    fn top_move(&mut self) -> i32 {
        Self::layer_move(&mut self.top, &mut self.parity)
    }

    fn bottom_move(&mut self) -> i32 {
        Self::layer_move(&mut self.bottom, &mut self.parity)
    }

    fn twist_move(&mut self) {
        let temp = self.top & 0x3f;
        let p1 = temp.count_ones() as i32;
        let p3 = (self.bottom & 0xfc0).count_ones() as i32;
        self.parity ^= 1 & ((p1 & p3) >> 1);

        self.top = (self.top & 0xfc0) | ((self.bottom >> 6) & 0x3f);
        self.bottom = (self.bottom & 0x3f) | temp << 6;
    }
}

fn init_pruning(
    prun: &mut [i32],
    mut done: i32,
    metric: i32,
    top_move: &[i32],
    bottom_move: &[i32],
    twist_move: &[i32],
) {
    let mut done0 = 0;
    let mut depth = -1;
    while done != done0 {
        done0 = done;
        depth += 1;
        for i in 0..N_SHAPES * 2 {
            if prun[i] != depth {
                continue;
            }
            // try twist
            {
                let idx = twist_move[i] as usize;
                if prun[idx] == -1 {
                    done += 1;
                    prun[idx] = depth + 1;
                }
            }

            if metric == FACE_TURN_METRIC {
                // try top move
                let (mut m, mut idx) = (0, i as i32);
                while m != 12 {
                    idx = top_move[idx as usize];
                    let inc = idx & 0xf;
                    idx >>= 4;
                    if prun[idx as usize] == -1 {
                        done += 1;
                        prun[idx as usize] = depth + 1;
                    }
                    m += inc;
                }
                // try bottom
                let (mut m, mut idx) = (0, i as i32);
                while m != 12 {
                    idx = bottom_move[idx as usize];
                    let inc = idx & 0xf;
                    idx >>= 4;
                    if prun[idx as usize] == -1 {
                        done += 1;
                        prun[idx as usize] = depth + 1;
                    }
                    m += inc;
                }
            } else if metric == WCA_TURN_METRIC {
                // try top/bottom move
                let (mut m, mut idx) = (0, i as i32);
                while m != 12 {
                    idx = top_move[idx as usize];
                    let inc = idx & 0xf;
                    idx >>= 4;
                    let (mut m2, mut idx2) = (0, idx);
                    while m2 != 12 {
                        idx2 = bottom_move[idx2 as usize];
                        let inc2 = idx2 & 0xf;
                        idx2 >>= 4;
                        if prun[idx2 as usize] == -1 {
                            done += 1;
                            prun[idx2 as usize] = depth + 1;
                        }
                        m2 += inc2;
                    }
                    m += inc;
                }
            }
        }
    }
}

/// Shape.init().
pub(crate) fn build() -> ShapeTables {
    let mut shape_idx = vec![0i32; N_SHAPES];
    let mut count = 0;
    for i in 0..13 * 13 * 13 * 13 {
        let dr = HALFLAYER[i % 13];
        let dl = HALFLAYER[i / 13 % 13];
        let ur = HALFLAYER[i / 13 / 13 % 13];
        let ul = HALFLAYER[i / 13 / 13 / 13];
        let value = ul << 18 | ur << 12 | dl << 6 | dr;
        if value.count_ones() == 16 {
            shape_idx[count] = value;
            count += 1;
        }
    }
    assert_eq!(count, N_SHAPES);
    let mut top_move = vec![0i32; N_SHAPES * 2];
    let mut bottom_move = vec![0i32; N_SHAPES * 2];
    let mut twist_move = vec![0i32; N_SHAPES * 2];
    let mut s = Shape::default();
    for i in 0..N_SHAPES * 2 {
        let ii = i as i32;
        s.set_idx(&shape_idx, ii);
        top_move[i] = s.top_move();
        top_move[i] |= s.get_idx(&shape_idx) << 4;
        s.set_idx(&shape_idx, ii);
        bottom_move[i] = s.bottom_move();
        bottom_move[i] |= s.get_idx(&shape_idx) << 4;
        s.set_idx(&shape_idx, ii);
        s.twist_move();
        twist_move[i] = s.get_idx(&shape_idx);
    }
    let mut shape_prun = vec![-1i32; N_SHAPES * 2];
    let mut shape_prun_opt = vec![-1i32; N_SHAPES * 2];

    for shp in [0x0db66db, 0x1db6db6, 0x16db6db, 0x06dbdb6] {
        shape_prun[get_shape2_idx(&shape_idx, shp) as usize] = 0;
    }
    shape_prun_opt[FullCube::new().get_shape_idx(&shape_idx) as usize] = 0;
    init_pruning(
        &mut shape_prun,
        4,
        FACE_TURN_METRIC,
        &top_move,
        &bottom_move,
        &twist_move,
    );
    init_pruning(
        &mut shape_prun_opt,
        1,
        METRIC,
        &top_move,
        &bottom_move,
        &twist_move,
    );
    ShapeTables {
        shape_idx,
        shape_prun,
        shape_prun_opt,
        top_move,
        bottom_move,
        twist_move,
    }
}
