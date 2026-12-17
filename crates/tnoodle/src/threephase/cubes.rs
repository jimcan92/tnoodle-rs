//! Port of cs/threephase/{CenterCube,CornerCube,EdgeCube,FullCube}.java.
use super::center1::{Center1, Center1Tables};
use super::util::{parity, set8_perm, swap4, DW1, MOVE2STR};
use crate::rng::JavaRandom;
use std::sync::OnceLock;

/// 4x4 facelet index: face * 16 + sticker (faces U R F D L B).
const fn f4(face: i32, i: i32) -> i32 {
    face * 16 + i
}
/// 3x3 facelet index (Util U1..B9): face * 9 + n - 1.
const fn f3(face: i32, n: i32) -> i32 {
    face * 9 + n - 1
}
const U: i32 = 0;
const R: i32 = 1;
const F: i32 = 2;
const D: i32 = 3;
const L: i32 = 4;
const B: i32 = 5;
const URFDLB: [char; 6] = ['U', 'R', 'F', 'D', 'L', 'B'];

pub(crate) const CENTER_FACELET: [i32; 24] = [
    f4(U, 5),
    f4(U, 6),
    f4(U, 0xa),
    f4(U, 9),
    f4(D, 5),
    f4(D, 6),
    f4(D, 0xa),
    f4(D, 9),
    f4(F, 5),
    f4(F, 6),
    f4(F, 0xa),
    f4(F, 9),
    f4(B, 5),
    f4(B, 6),
    f4(B, 0xa),
    f4(B, 9),
    f4(R, 5),
    f4(R, 6),
    f4(R, 0xa),
    f4(R, 9),
    f4(L, 5),
    f4(L, 6),
    f4(L, 0xa),
    f4(L, 9),
];

// ---------------------------------------------------------------- CenterCube

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct CenterCube {
    pub ct: [i8; 24],
}

impl CenterCube {
    pub fn new() -> Self {
        let mut ct = [0i8; 24];
        for i in 0..24 {
            ct[i] = (CENTER_FACELET[i] / 16) as i8;
        }
        Self { ct }
    }

    pub fn random(r: &mut dyn JavaRandom) -> Self {
        let mut c = Self::new();
        for i in 0..23 {
            let t = i + r.next_int_bound(24 - i as i32) as usize;
            if c.ct[t] != c.ct[i] {
                c.ct.swap(i, t);
            }
        }
        c
    }

    fn fill333_facelet(&self, facelet: &mut [char; 54]) {
        const CENTER333_MAP: [usize; 6] = [0, 4, 2, 1, 5, 3];
        let (first_idx, inc) = (4, 9);
        for i in 0..6 {
            let idx = CENTER333_MAP[i] << 2;
            let ct = &self.ct;
            assert!(
                ct[idx] == ct[idx + 1] && ct[idx + 1] == ct[idx + 2] && ct[idx + 2] == ct[idx + 3],
                "Unsolved Center"
            );
            facelet[first_idx + i * inc] = URFDLB[ct[idx] as usize];
        }
    }

    pub fn do_move(&mut self, m: i32) {
        let ct = &mut self.ct;
        let key = m % 3;
        match m / 3 {
            0 => swap4(ct, 0, 1, 2, 3, key),
            1 => swap4(ct, 16, 17, 18, 19, key),
            2 => swap4(ct, 8, 9, 10, 11, key),
            3 => swap4(ct, 4, 5, 6, 7, key),
            4 => swap4(ct, 20, 21, 22, 23, key),
            5 => swap4(ct, 12, 13, 14, 15, key),
            6 => {
                swap4(ct, 0, 1, 2, 3, key);
                swap4(ct, 8, 20, 12, 16, key);
                swap4(ct, 9, 21, 13, 17, key);
            }
            7 => {
                swap4(ct, 16, 17, 18, 19, key);
                swap4(ct, 1, 15, 5, 9, key);
                swap4(ct, 2, 12, 6, 10, key);
            }
            8 => {
                swap4(ct, 8, 9, 10, 11, key);
                swap4(ct, 2, 19, 4, 21, key);
                swap4(ct, 3, 16, 5, 22, key);
            }
            9 => {
                swap4(ct, 4, 5, 6, 7, key);
                swap4(ct, 10, 18, 14, 22, key);
                swap4(ct, 11, 19, 15, 23, key);
            }
            10 => {
                swap4(ct, 20, 21, 22, 23, key);
                swap4(ct, 0, 8, 4, 14, key);
                swap4(ct, 3, 11, 7, 13, key);
            }
            11 => {
                swap4(ct, 12, 13, 14, 15, key);
                swap4(ct, 1, 20, 7, 18, key);
                swap4(ct, 0, 23, 6, 17, key);
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------- CornerCube

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct CornerCube {
    cp: [i8; 8],
    co: [i8; 8],
}

impl Default for CornerCube {
    fn default() -> Self {
        Self {
            cp: [0, 1, 2, 3, 4, 5, 6, 7],
            co: [0; 8],
        }
    }
}

const CORNER_FACELET: [[i32; 3]; 8] = [
    [f3(U, 9), f3(R, 1), f3(F, 3)],
    [f3(U, 7), f3(F, 1), f3(L, 3)],
    [f3(U, 1), f3(L, 1), f3(B, 3)],
    [f3(U, 3), f3(B, 1), f3(R, 3)],
    [f3(D, 3), f3(F, 9), f3(R, 7)],
    [f3(D, 1), f3(L, 9), f3(F, 7)],
    [f3(D, 7), f3(B, 9), f3(L, 7)],
    [f3(D, 9), f3(R, 9), f3(B, 7)],
];

fn corner_move_cubes() -> &'static [CornerCube; 18] {
    static MOVE_CUBE: OnceLock<[CornerCube; 18]> = OnceLock::new();
    MOVE_CUBE.get_or_init(|| {
        let mut mc = [CornerCube::default(); 18];
        mc[0] = CornerCube::with(15120, 0);
        mc[3] = CornerCube::with(21021, 1494);
        mc[6] = CornerCube::with(8064, 1236);
        mc[9] = CornerCube::with(9, 0);
        mc[12] = CornerCube::with(1230, 412);
        mc[15] = CornerCube::with(224, 137);
        for a in (0..18).step_by(3) {
            for p in 0..2 {
                mc[a + p + 1] = CornerCube::corn_mult(&mc[a + p], &mc[a]);
            }
        }
        mc
    })
}

impl CornerCube {
    fn with(cperm: i32, twist: i32) -> Self {
        let mut c = Self::default();
        set8_perm(&mut c.cp, cperm);
        c.set_twist(twist);
        c
    }

    pub fn random(r: &mut dyn JavaRandom) -> Self {
        let cperm = r.next_int_bound(40320);
        let twist = r.next_int_bound(2187);
        Self::with(cperm, twist)
    }

    pub fn get_parity(&self) -> i32 {
        parity(&self.cp)
    }

    fn fill333_facelet(&self, facelet: &mut [char; 54]) {
        for corn in 0..8 {
            let j = self.cp[corn] as usize;
            let ori = self.co[corn] as usize;
            for n in 0..3 {
                facelet[CORNER_FACELET[corn][(n + ori) % 3] as usize] =
                    URFDLB[(CORNER_FACELET[j][n] / 9) as usize];
            }
        }
    }

    /// CornMult(a, b, prod)
    fn corn_mult(a: &Self, b: &Self) -> Self {
        let mut prod = Self::default();
        for corn in 0..8 {
            let bc = b.cp[corn] as usize;
            prod.cp[corn] = a.cp[bc];
            let ori_a = a.co[bc];
            let ori_b = b.co[corn];
            let mut ori = ori_a;
            ori += if ori_a < 3 { ori_b } else { 6 - ori_b };
            ori %= 3;
            if (ori_a >= 3) ^ (ori_b >= 3) {
                ori += 3;
            }
            prod.co[corn] = ori;
        }
        prod
    }

    fn set_twist(&mut self, mut idx: i32) {
        let mut twst = 0;
        for i in (0..7).rev() {
            self.co[i] = (idx % 3) as i8;
            twst += self.co[i] as i32;
            idx /= 3;
        }
        self.co[7] = ((15 - twst) % 3) as i8;
    }

    pub fn do_move(&mut self, idx: i32) {
        *self = Self::corn_mult(self, &corner_move_cubes()[idx as usize]);
    }
}

// ---------------------------------------------------------------- EdgeCube

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct EdgeCube {
    pub ep: [i8; 24],
}

const EDGE_COLOR: [[i32; 2]; 12] = [
    [F, U],
    [L, U],
    [B, U],
    [R, U],
    [B, D],
    [L, D],
    [F, D],
    [R, D],
    [F, L],
    [B, L],
    [B, R],
    [F, R],
];
const EDGE_MAP: [i32; 24] = [
    f3(F, 2),
    f3(L, 2),
    f3(B, 2),
    f3(R, 2),
    f3(B, 8),
    f3(L, 8),
    f3(F, 8),
    f3(R, 8),
    f3(F, 4),
    f3(B, 6),
    f3(B, 4),
    f3(F, 6),
    f3(U, 8),
    f3(U, 4),
    f3(U, 2),
    f3(U, 6),
    f3(D, 8),
    f3(D, 4),
    f3(D, 2),
    f3(D, 6),
    f3(L, 6),
    f3(L, 4),
    f3(R, 6),
    f3(R, 4),
];

impl EdgeCube {
    pub fn new() -> Self {
        let mut ep = [0i8; 24];
        for (i, e) in ep.iter_mut().enumerate() {
            *e = i as i8;
        }
        Self { ep }
    }

    pub fn random(r: &mut dyn JavaRandom) -> Self {
        let mut c = Self::new();
        for i in 0..23 {
            let t = i + r.next_int_bound(24 - i as i32) as usize;
            if t != i {
                c.ep.swap(i, t);
            }
        }
        c
    }

    pub fn get_parity(&self) -> i32 {
        parity(&self.ep)
    }

    fn fill333_facelet(&self, facelet: &mut [char; 54]) {
        for i in 0..24 {
            let e = self.ep[i] as usize;
            facelet[EDGE_MAP[i] as usize] = URFDLB[EDGE_COLOR[e % 12][e / 12] as usize];
        }
    }

    pub fn check_edge(&self) -> bool {
        let mut ck: i32 = 0;
        let mut parity = false;
        for i in 0..12 {
            ck |= 1 << self.ep[i];
            parity = parity != (self.ep[i] >= 12);
        }
        ck &= ck >> 12;
        ck == 0 && !parity
    }

    pub fn do_move(&mut self, m: i32) {
        let ep = &mut self.ep;
        let key = m % 3;
        match m / 3 {
            0 => {
                swap4(ep, 0, 1, 2, 3, key);
                swap4(ep, 12, 13, 14, 15, key);
            }
            1 => {
                swap4(ep, 11, 15, 10, 19, key);
                swap4(ep, 23, 3, 22, 7, key);
            }
            2 => {
                swap4(ep, 0, 11, 6, 8, key);
                swap4(ep, 12, 23, 18, 20, key);
            }
            3 => {
                swap4(ep, 4, 5, 6, 7, key);
                swap4(ep, 16, 17, 18, 19, key);
            }
            4 => {
                swap4(ep, 1, 20, 5, 21, key);
                swap4(ep, 13, 8, 17, 9, key);
            }
            5 => {
                swap4(ep, 2, 9, 4, 10, key);
                swap4(ep, 14, 21, 16, 22, key);
            }
            6 => {
                swap4(ep, 0, 1, 2, 3, key);
                swap4(ep, 12, 13, 14, 15, key);
                swap4(ep, 9, 22, 11, 20, key);
            }
            7 => {
                swap4(ep, 11, 15, 10, 19, key);
                swap4(ep, 23, 3, 22, 7, key);
                swap4(ep, 2, 16, 6, 12, key);
            }
            8 => {
                swap4(ep, 0, 11, 6, 8, key);
                swap4(ep, 12, 23, 18, 20, key);
                swap4(ep, 3, 19, 5, 13, key);
            }
            9 => {
                swap4(ep, 4, 5, 6, 7, key);
                swap4(ep, 16, 17, 18, 19, key);
                swap4(ep, 8, 23, 10, 21, key);
            }
            10 => {
                swap4(ep, 1, 20, 5, 21, key);
                swap4(ep, 13, 8, 17, 9, key);
                swap4(ep, 14, 0, 18, 4, key);
            }
            11 => {
                swap4(ep, 2, 9, 4, 10, key);
                swap4(ep, 14, 21, 16, 22, key);
                swap4(ep, 7, 15, 1, 17, key);
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------- FullCube

const MOVE2ROT: [i32; 9] = [35, 1, 34, 2, 4, 6, 22, 5, 19];

/// FullCube: lazily applied move buffer over edge/center/corner cubies.
/// `copy()` in Java copies every field, i.e. plain assignment here.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FullCube {
    edge: EdgeCube,
    center: CenterCube,
    corner: CornerCube,
    pub value: i32,
    pub add1: bool,
    pub length1: i32,
    pub length2: i32,
    #[allow(dead_code)]
    pub length3: i32,
    pub sym: i32,
    move_buffer: [i8; 60],
    move_length: usize,
    edge_avail: usize,
    center_avail: usize,
    corner_avail: usize,
}

impl Default for FullCube {
    fn default() -> Self {
        Self {
            edge: EdgeCube::new(),
            center: CenterCube::new(),
            corner: CornerCube::default(),
            value: 0,
            add1: false,
            length1: 0,
            length2: 0,
            length3: 0,
            sym: 0,
            move_buffer: [0; 60],
            move_length: 0,
            edge_avail: 0,
            center_avail: 0,
            corner_avail: 0,
        }
    }
}

impl FullCube {
    /// FullCube(Random): edge, then center, then corner draws.
    pub fn random(r: &mut dyn JavaRandom) -> Self {
        let edge = EdgeCube::random(r);
        let center = CenterCube::random(r);
        let corner = CornerCube::random(r);
        Self {
            edge,
            center,
            corner,
            ..Self::default()
        }
    }

    pub fn check_edge(&mut self) -> bool {
        self.get_edge().check_edge()
    }

    pub fn do_move(&mut self, m: i32) {
        self.move_buffer[self.move_length] = m as i8;
        self.move_length += 1;
    }

    pub fn get_edge(&mut self) -> &EdgeCube {
        while self.edge_avail < self.move_length {
            self.edge.do_move(self.move_buffer[self.edge_avail] as i32);
            self.edge_avail += 1;
        }
        &self.edge
    }

    pub fn get_center(&mut self) -> &CenterCube {
        while self.center_avail < self.move_length {
            self.center
                .do_move(self.move_buffer[self.center_avail] as i32);
            self.center_avail += 1;
        }
        &self.center
    }

    pub fn get_corner(&mut self) -> &CornerCube {
        while self.corner_avail < self.move_length {
            self.corner
                .do_move(self.move_buffer[self.corner_avail] as i32 % 18);
            self.corner_avail += 1;
        }
        &self.corner
    }

    pub fn to333_facelet(&mut self) -> String {
        let mut ret = ['\0'; 54];
        self.get_edge().fill333_facelet(&mut ret);
        self.get_center().fill333_facelet(&mut ret);
        self.get_corner().fill333_facelet(&mut ret);
        ret.iter().collect()
    }

    /// getMoveString(inverse, rotation)
    pub fn get_move_string(&mut self, t: &Center1Tables, inverse: bool, rotation: bool) -> String {
        let n = self.move_length - if self.add1 { 2 } else { 0 };
        let mut fixed_moves = vec![0i32; n];
        let mut idx = 0;
        for i in 0..self.length1 as usize {
            fixed_moves[idx] = self.move_buffer[i] as i32;
            idx += 1;
        }
        let mut sym = self.sym as usize;
        let start = self.length1 as usize + if self.add1 { 2 } else { 0 };
        for i in start..self.move_length {
            let sm = t.symmove[sym][self.move_buffer[i] as usize];
            if sm >= DW1 {
                fixed_moves[idx] = sm - 9;
                idx += 1;
                let rot = MOVE2ROT[(sm - DW1) as usize];
                sym = t.symmult[sym][rot as usize] as usize;
            } else {
                fixed_moves[idx] = sm;
                idx += 1;
            }
        }
        let solved_sym = Center1::get_solved_sym(&self.get_center().ct);
        let finish_sym = t.symmult[t.syminv[sym] as usize][solved_sym as usize];
        let mut sb = String::new();
        let mut sym = finish_sym as usize;
        if inverse {
            for i in (0..idx).rev() {
                let mut mv = fixed_moves[i];
                mv = mv / 3 * 3 + (2 - mv % 3);
                let sm = t.symmove[sym][mv as usize];
                if sm >= DW1 {
                    sb.push_str(MOVE2STR[(sm - 9) as usize]);
                    sb.push(' ');
                    let rot = MOVE2ROT[(sm - DW1) as usize];
                    sym = t.symmult[sym][rot as usize] as usize;
                } else {
                    sb.push_str(MOVE2STR[sm as usize]);
                    sb.push(' ');
                }
            }
            if rotation {
                sb.push_str(super::center1::ROT2STR[t.syminv[sym] as usize]);
                sb.push(' ');
            }
        } else {
            for &m in &fixed_moves[..idx] {
                sb.push_str(MOVE2STR[m as usize]);
                sb.push(' ');
            }
            if rotation {
                sb.push_str(super::center1::ROT2STR[finish_sym as usize]);
            }
        }
        sb
    }
}
