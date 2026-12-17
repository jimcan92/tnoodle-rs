//! Port of cs/threephase/Center2.java: phase-2 centre coordinates.
use super::util::{swap4, CNK, DW2, LW3, MOVE2STD, RW1, UW2};

pub(crate) const N_CT: usize = 6435;
pub(crate) const N_RL: usize = 70;

pub(crate) struct Center2Tables {
    pub rlmv: [[i32; 28]; N_RL],
    pub ctmv: Vec<[u16; 28]>,
    pub ctprun: Vec<i8>,
}

const PMV: [i32; 36] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 1, 0,
    1, 0, 0, 0,
];

#[derive(Clone, Copy, Default)]
pub(crate) struct Center2 {
    rl: [i32; 8],
    ct: [i32; 16],
    parity: i32,
}

impl Center2 {
    pub fn set(&mut self, c: &[i8; 24], edge_parity: i32) {
        for i in 0..16 {
            self.ct[i] = c[i] as i32 % 3;
        }
        for i in 0..8 {
            self.rl[i] = c[i + 16] as i32;
        }
        self.parity = edge_parity;
    }

    pub fn getrl(&self) -> i32 {
        let mut idx = 0;
        let mut r = 4usize;
        for i in (0..7).rev() {
            if self.rl[i] != self.rl[7] {
                idx += CNK[i][r];
                r = r.wrapping_sub(1);
            }
        }
        idx * 2 + self.parity
    }

    fn setrl(&mut self, idx: i32) {
        self.parity = idx & 1;
        let mut idx = ((idx as u32) >> 1) as i32;
        let mut r = 4usize;
        self.rl[7] = 0;
        for i in (0..7).rev() {
            if idx >= CNK[i][r] {
                idx -= CNK[i][r];
                r -= 1;
                self.rl[i] = 1;
            } else {
                self.rl[i] = 0;
            }
        }
    }

    pub fn getct(&self) -> i32 {
        let mut idx = 0;
        let mut r = 8usize;
        for i in (0..15).rev() {
            if self.ct[i] != self.ct[15] {
                idx += CNK[i][r];
                r = r.wrapping_sub(1);
            }
        }
        idx
    }

    fn setct(&mut self, mut idx: i32) {
        let mut r = 8usize;
        self.ct[15] = 0;
        for i in (0..15).rev() {
            if idx >= CNK[i][r] {
                idx -= CNK[i][r];
                r -= 1;
                self.ct[i] = 1;
            } else {
                self.ct[i] = 0;
            }
        }
    }

    #[allow(dead_code)]
    fn rot(&mut self, r: i32) {
        match r {
            0 => {
                self.do_move(UW2);
                self.do_move(DW2);
            }
            1 => {
                self.do_move(RW1);
                self.do_move(LW3);
            }
            2 => {
                swap4(&mut self.ct, 0, 3, 1, 2, 1);
                swap4(&mut self.ct, 8, 11, 9, 10, 1);
                swap4(&mut self.ct, 4, 7, 5, 6, 1);
                swap4(&mut self.ct, 12, 15, 13, 14, 1);
                swap4(&mut self.rl, 0, 3, 5, 6, 1);
                swap4(&mut self.rl, 1, 2, 4, 7, 1);
            }
            _ => {}
        }
    }

    fn do_move(&mut self, m: i32) {
        self.parity ^= PMV[m as usize];
        let key = m % 3;
        let (ct, rl) = (&mut self.ct, &mut self.rl);
        match m / 3 {
            0 => swap4(ct, 0, 1, 2, 3, key),
            1 => swap4(rl, 0, 1, 2, 3, key),
            2 => swap4(ct, 8, 9, 10, 11, key),
            3 => swap4(ct, 4, 5, 6, 7, key),
            4 => swap4(rl, 4, 5, 6, 7, key),
            5 => swap4(ct, 12, 13, 14, 15, key),
            6 => {
                swap4(ct, 0, 1, 2, 3, key);
                swap4(rl, 0, 5, 4, 1, key);
                swap4(ct, 8, 9, 12, 13, key);
            }
            7 => {
                swap4(rl, 0, 1, 2, 3, key);
                swap4(ct, 1, 15, 5, 9, key);
                swap4(ct, 2, 12, 6, 10, key);
            }
            8 => {
                swap4(ct, 8, 9, 10, 11, key);
                swap4(rl, 0, 3, 6, 5, key);
                swap4(ct, 3, 2, 5, 4, key);
            }
            9 => {
                swap4(ct, 4, 5, 6, 7, key);
                swap4(rl, 3, 2, 7, 6, key);
                swap4(ct, 11, 10, 15, 14, key);
            }
            10 => {
                swap4(rl, 4, 5, 6, 7, key);
                swap4(ct, 0, 8, 4, 14, key);
                swap4(ct, 3, 11, 7, 13, key);
            }
            11 => {
                swap4(ct, 12, 13, 14, 15, key);
                swap4(rl, 1, 4, 7, 2, key);
                swap4(ct, 1, 0, 7, 6, key);
            }
            _ => {}
        }
    }
}

/// Center2.init (rlrot/ctrot are built upstream but never read; skipped).
pub(crate) fn build() -> Center2Tables {
    let mut c = Center2::default();
    let mut rlmv = [[0i32; 28]; N_RL];
    for i in 0..N_RL {
        for m in 0..28 {
            c.setrl(i as i32);
            c.do_move(MOVE2STD[m]);
            rlmv[i][m] = c.getrl();
        }
    }
    let mut ctmv = vec![[0u16; 28]; N_CT];
    for i in 0..N_CT {
        for m in 0..28 {
            c.setct(i as i32);
            c.do_move(MOVE2STD[m]);
            ctmv[i][m] = c.getct() as u16;
        }
    }
    let total = N_CT * 35 * 2;
    let mut ctprun = vec![-1i8; total];
    for i in [0, 18, 28, 46, 54, 56] {
        ctprun[i] = 0;
    }
    let mut depth: i32 = 0;
    let mut done = 6;
    while done != total {
        for i in 0..total {
            if ctprun[i] as i32 != depth {
                continue;
            }
            let ct = i / 70;
            let rl = i % 70;
            for m in 0..23 {
                let ctx = ctmv[ct][m] as usize;
                let rlx = rlmv[rl][m] as usize;
                let idx = ctx * 70 + rlx;
                if ctprun[idx] == -1 {
                    ctprun[idx] = (depth + 1) as i8;
                    done += 1;
                }
            }
        }
        depth += 1;
    }
    Center2Tables { rlmv, ctmv, ctprun }
}
