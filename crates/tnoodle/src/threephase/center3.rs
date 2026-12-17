//! Port of cs/threephase/Center3.java: phase-3 centre coordinate.
use super::util::{swap4, CNK};

pub(crate) const N_CT3: usize = 35 * 35 * 12 * 2;

pub(crate) struct Center3Tables {
    pub ctmove: Vec<[u16; 20]>,
    pub prun: Vec<i8>,
}

const PMOVE: [i32; 20] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1];
const RL2STD: [i32; 12] = [0, 9, 14, 23, 27, 28, 41, 42, 46, 55, 60, 69];
const STD2RL: [i32; 70] = {
    let mut s = [0i32; 70];
    let mut i = 0;
    while i < 12 {
        s[RL2STD[i] as usize] = i as i32;
        i += 1;
    }
    s
};

#[derive(Clone, Copy, Default)]
pub(crate) struct Center3 {
    ud: [i32; 8],
    rl: [i32; 8],
    fb: [i32; 8],
    parity: i32,
}

impl Center3 {
    pub fn set(&mut self, c: &[i8; 24], e_xc_parity: i32) {
        let ct = |i: usize| c[i] as i32;
        let parity =
            if (ct(0) % 3 > ct(8) % 3) ^ (ct(8) % 3 > ct(16) % 3) ^ (ct(0) % 3 > ct(16) % 3) {
                0
            } else {
                1
            };
        for i in 0..8 {
            self.ud[i] = (ct(i) / 3) ^ 1;
            self.fb[i] = (ct(i + 8) / 3) ^ 1;
            self.rl[i] = (ct(i + 16) / 3) ^ 1 ^ parity;
        }
        self.parity = parity ^ e_xc_parity;
    }

    pub fn getct(&self) -> i32 {
        let mut idx = 0;
        let mut r = 4usize;
        for i in (0..7).rev() {
            if self.ud[i] != self.ud[7] {
                idx += CNK[i][r];
                r = r.wrapping_sub(1);
            }
        }
        idx *= 35;
        r = 4;
        for i in (0..7).rev() {
            if self.fb[i] != self.fb[7] {
                idx += CNK[i][r];
                r = r.wrapping_sub(1);
            }
        }
        idx *= 12;
        let check = self.fb[7] ^ self.ud[7];
        let mut idxrl = 0;
        r = 4;
        for i in (0..8).rev() {
            if self.rl[i] != check {
                idxrl += CNK[i][r];
                r = r.wrapping_sub(1);
            }
        }
        self.parity + 2 * (idx + STD2RL[idxrl as usize])
    }

    fn setct(&mut self, idx: i32) {
        self.parity = idx & 1;
        let mut idx = ((idx as u32) >> 1) as i32;
        let mut idxrl = RL2STD[(idx % 12) as usize];
        idx /= 12;
        let mut r = 4usize;
        for i in (0..8).rev() {
            self.rl[i] = 0;
            if idxrl >= CNK[i][r] {
                idxrl -= CNK[i][r];
                r -= 1;
                self.rl[i] = 1;
            }
        }
        let mut idxfb = idx % 35;
        idx /= 35;
        r = 4;
        self.fb[7] = 0;
        for i in (0..7).rev() {
            if idxfb >= CNK[i][r] {
                idxfb -= CNK[i][r];
                r -= 1;
                self.fb[i] = 1;
            } else {
                self.fb[i] = 0;
            }
        }
        r = 4;
        self.ud[7] = 0;
        for i in (0..7).rev() {
            if idx >= CNK[i][r] {
                idx -= CNK[i][r];
                r -= 1;
                self.ud[i] = 1;
            } else {
                self.ud[i] = 0;
            }
        }
    }

    fn do_move(&mut self, i: i32) {
        self.parity ^= PMOVE[i as usize];
        let (ud, rl, fb) = (&mut self.ud, &mut self.rl, &mut self.fb);
        match i {
            0..=2 => swap4(ud, 0, 1, 2, 3, i % 3),
            3 => swap4(rl, 0, 1, 2, 3, 1),
            4..=6 => swap4(fb, 0, 1, 2, 3, (i - 1) % 3),
            7..=9 => swap4(ud, 4, 5, 6, 7, (i - 1) % 3),
            10 => swap4(rl, 4, 5, 6, 7, 1),
            11..=13 => swap4(fb, 4, 5, 6, 7, (i + 1) % 3),
            14 => {
                swap4(ud, 0, 1, 2, 3, 1);
                swap4(rl, 0, 5, 4, 1, 1);
                swap4(fb, 0, 5, 4, 1, 1);
            }
            15 => {
                swap4(rl, 0, 1, 2, 3, 1);
                swap4(fb, 1, 4, 7, 2, 1);
                swap4(ud, 1, 6, 5, 2, 1);
            }
            16 => {
                swap4(fb, 0, 1, 2, 3, 1);
                swap4(ud, 3, 2, 5, 4, 1);
                swap4(rl, 0, 3, 6, 5, 1);
            }
            17 => {
                swap4(ud, 4, 5, 6, 7, 1);
                swap4(rl, 3, 2, 7, 6, 1);
                swap4(fb, 3, 2, 7, 6, 1);
            }
            18 => {
                swap4(rl, 4, 5, 6, 7, 1);
                swap4(fb, 0, 3, 6, 5, 1);
                swap4(ud, 0, 3, 4, 7, 1);
            }
            19 => {
                swap4(fb, 4, 5, 6, 7, 1);
                swap4(ud, 0, 7, 6, 1, 1);
                swap4(rl, 1, 4, 7, 2, 1);
            }
            _ => {}
        }
    }
}

/// Center3.init
pub(crate) fn build() -> Center3Tables {
    let mut c = Center3::default();
    let mut ctmove = vec![[0u16; 20]; N_CT3];
    for i in 0..N_CT3 {
        for m in 0..20 {
            c.setct(i as i32);
            c.do_move(m);
            ctmove[i][m as usize] = c.getct() as u16;
        }
    }
    let mut prun = vec![-1i8; N_CT3];
    prun[0] = 0;
    let mut depth: i32 = 0;
    let mut done = 1;
    while done != 29400 {
        for i in 0..29400 {
            if prun[i] as i32 != depth {
                continue;
            }
            for m in 0..17 {
                let x = ctmove[i][m] as usize;
                if prun[x] == -1 {
                    prun[x] = (depth + 1) as i8;
                    done += 1;
                }
            }
        }
        depth += 1;
    }
    Center3Tables { ctmove, prun }
}
