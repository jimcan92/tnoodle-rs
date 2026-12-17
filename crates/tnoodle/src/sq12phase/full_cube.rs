//! Port of cs/sq12phase/FullCube.java.
use super::{
    shape::{get_shape2_idx, N_SHAPES},
    square::{get8_perm, Square},
};
use crate::rng::JavaRandom;

/// Square-1 piece state: four 24-bit half layers of 4-bit pieces plus the
/// middle layer (0 = solved).
#[derive(Clone, Debug)]
pub struct FullCube {
    pub(crate) ul: i32,
    pub(crate) ur: i32,
    pub(crate) dl: i32,
    pub(crate) dr: i32,
    pub(crate) ml: i32,
    /// Java instance scratch array of getParity (kept for fidelity).
    arr: [i32; 16],
    /// Java instance scratch array of getSquare.
    prm: [i8; 8],
}

impl Default for FullCube {
    fn default() -> Self {
        Self::new()
    }
}

impl FullCube {
    pub fn new() -> Self {
        Self {
            ul: 0x011233,
            ur: 0x455677,
            dl: 0x998bba,
            dr: 0xddcffe,
            ml: 0,
            arr: [0; 16],
            prm: [0; 8],
        }
    }

    pub fn is_solved(&self) -> bool {
        self.ul == 0x011233
            && self.ur == 0x455677
            && self.dl == 0x998bba
            && self.dr == 0xddcffe
            && self.ml == 0
    }

    /// FullCube.randomCube(Random).
    pub fn random_cube(r: &mut dyn JavaRandom) -> Self {
        let shape_idx = &super::tables().shape.shape_idx;
        let shape = shape_idx[r.next_int_bound(N_SHAPES as i32) as usize];
        let mut f = FullCube::new();
        let mut corner: i32 = 0x01234567 << 1 | 0x11111111;
        let mut edge: i32 = 0x01234567 << 1;
        let mut n_corner = 8;
        let mut n_edge = 8;
        let mut i = 0;
        while i < 24 {
            if ((shape >> i) & 1) == 0 {
                //edge
                let rnd = r.next_int_bound(n_edge) << 2;
                f.set_piece(23 - i, (edge >> rnd) & 0xf);
                let m = (1 << rnd) - 1;
                edge = (edge & m) + ((edge >> 4) & !m);
                n_edge -= 1;
            } else {
                //corner
                let rnd = r.next_int_bound(n_corner) << 2;
                f.set_piece(23 - i, (corner >> rnd) & 0xf);
                f.set_piece(22 - i, (corner >> rnd) & 0xf);
                let m = (1 << rnd) - 1;
                corner = (corner & m) + ((corner >> 4) & !m);
                n_corner -= 1;
                i += 1;
            }
            i += 1;
        }
        f.ml = r.next_int_bound(2);
        f
    }

    /// copy(FullCube): copies the five state fields only.
    pub(crate) fn copy_from(&mut self, c: &FullCube) {
        self.ul = c.ul;
        self.ur = c.ur;
        self.dl = c.dl;
        self.dr = c.dr;
        self.ml = c.ml;
    }

    /// 0 = twist, [1, 11] = top move, [-1, -11] = bottom move.
    pub fn do_move(&mut self, mv: i32) {
        let mut mv = mv << 2;
        if mv > 24 {
            mv = 48 - mv;
            let temp = self.ul;
            self.ul = (self.ul >> mv | self.ur << (24 - mv)) & 0xffffff;
            self.ur = (self.ur >> mv | temp << (24 - mv)) & 0xffffff;
        } else if mv > 0 {
            let temp = self.ul;
            self.ul = (self.ul << mv | self.ur >> (24 - mv)) & 0xffffff;
            self.ur = (self.ur << mv | temp >> (24 - mv)) & 0xffffff;
        } else if mv == 0 {
            std::mem::swap(&mut self.ur, &mut self.dl);
            self.ml = 1 - self.ml;
        } else if mv >= -24 {
            mv = -mv;
            let temp = self.dl;
            self.dl = (self.dl << mv | self.dr >> (24 - mv)) & 0xffffff;
            self.dr = (self.dr << mv | temp >> (24 - mv)) & 0xffffff;
        } else {
            mv += 48;
            let temp = self.dl;
            self.dl = (self.dl >> mv | self.dr << (24 - mv)) & 0xffffff;
            self.dr = (self.dr >> mv | temp << (24 - mv)) & 0xffffff;
        }
    }

    fn piece_at(&self, idx: i32) -> i8 {
        let ret = if idx < 6 {
            self.ul >> ((5 - idx) << 2)
        } else if idx < 12 {
            self.ur >> ((11 - idx) << 2)
        } else if idx < 18 {
            self.dl >> ((17 - idx) << 2)
        } else {
            self.dr >> ((23 - idx) << 2)
        };
        (ret & 0x0f) as i8
    }

    /// setPiece; idx 24 sets the middle layer.
    pub fn set_piece(&mut self, idx: i32, value: i32) {
        if idx < 6 {
            self.ul &= !(0xf << ((5 - idx) << 2));
            self.ul |= value << ((5 - idx) << 2);
        } else if idx < 12 {
            self.ur &= !(0xf << ((11 - idx) << 2));
            self.ur |= value << ((11 - idx) << 2);
        } else if idx < 18 {
            self.dl &= !(0xf << ((17 - idx) << 2));
            self.dl |= value << ((17 - idx) << 2);
        } else if idx < 24 {
            self.dr &= !(0xf << ((23 - idx) << 2));
            self.dr |= value << ((23 - idx) << 2);
        } else {
            self.ml = value;
        }
    }

    fn get_parity(&mut self) -> i32 {
        let mut cnt = 0;
        self.arr[0] = self.piece_at(0) as i32;
        for i in 1..24 {
            if self.piece_at(i) as i32 != self.arr[cnt] {
                cnt += 1;
                self.arr[cnt] = self.piece_at(i) as i32;
            }
        }
        let mut p = 0;
        for a in 0..16 {
            for b in a + 1..16 {
                if self.arr[a] > self.arr[b] {
                    p ^= 1;
                }
            }
        }
        p
    }

    pub(crate) fn get_shape_idx(&mut self, shape_idx: &[i32]) -> i32 {
        let half = |x: i32| {
            let mut x = x & 0x111111;
            x |= x >> 3;
            x |= x >> 6;
            (x & 0xf) | ((x >> 12) & 0x30)
        };
        let urx = half(self.ur);
        let ulx = half(self.ul);
        let drx = half(self.dr);
        let dlx = half(self.dl);
        get_shape2_idx(
            shape_idx,
            self.get_parity() << 24 | ulx << 18 | urx << 12 | dlx << 6 | drx,
        )
    }

    pub(crate) fn get_square(&mut self, sq: &mut Square) {
        for a in 0..8 {
            self.prm[a] = self.piece_at(a as i32 * 3 + 1) >> 1;
        }
        //convert to number
        sq.cornperm = get8_perm(&self.prm) as i32;

        //Strip top layer edges
        sq.top_edge_first = self.piece_at(0) == self.piece_at(1);
        let mut a = if sq.top_edge_first { 2 } else { 0 };
        let mut b = 0;
        while b < 4 {
            self.prm[b] = self.piece_at(a) >> 1;
            a += 3;
            b += 1;
        }

        sq.bot_edge_first = self.piece_at(12) == self.piece_at(13);
        a = if sq.bot_edge_first { 14 } else { 12 };

        while b < 8 {
            self.prm[b] = self.piece_at(a) >> 1;
            a += 3;
            b += 1;
        }
        sq.edgeperm = get8_perm(&self.prm) as i32;
        sq.ml = self.ml;
    }
}
