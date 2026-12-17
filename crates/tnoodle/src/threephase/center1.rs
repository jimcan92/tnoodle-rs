//! Port of cs/threephase/Center1.java: phase-1 centre coordinate (which 8 of
//! the 24 centre stickers belong to one axis), reduced by the 48 symmetries.
use super::util::{swap4, BW3, CNK, DW2, DW3, FW1, LW3, RW1, UW1, UW2};

pub(crate) const N_SYM: usize = 15582;
const N_RAW: usize = 735471;

pub(crate) struct Center1Tables {
    /// ctsmv[sym coord][move] = (sym coord << 6) | sym
    pub ctsmv: Vec<[i32; 36]>,
    pub sym2raw: Vec<i32>,
    pub csprun: Vec<i8>,
    pub symmult: [[i32; 48]; 48],
    pub symmove: [[i32; 36]; 48],
    pub syminv: [i32; 48],
    pub finish: [i32; 48],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Center1 {
    pub ct: [i8; 24],
}

impl Center1 {
    pub fn new() -> Self {
        let mut ct = [0i8; 24];
        for c in ct.iter_mut().take(8) {
            *c = 1;
        }
        Self { ct }
    }

    /// Center1(CenterCube c, int urf)
    pub fn from_center(c: &[i8; 24], urf: i32) -> Self {
        let mut ct = [0i8; 24];
        for i in 0..24 {
            ct[i] = if c[i] as i32 % 3 == urf { 1 } else { 0 };
        }
        Self { ct }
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

    pub fn set(&mut self, mut idx: i32) {
        let mut r = 8usize;
        for i in (0..24).rev() {
            self.ct[i] = 0;
            if idx >= CNK[i][r] {
                idx -= CNK[i][r];
                r -= 1;
                self.ct[i] = 1;
            }
        }
    }

    pub fn get(&self) -> i32 {
        let mut idx = 0;
        let mut r = 8usize;
        for i in (0..24).rev() {
            if self.ct[i] == 1 {
                idx += CNK[i][r];
                r = r.wrapping_sub(1);
            }
        }
        idx
    }

    /// getsym() with raw2sym == null (the state during searching): binary
    /// search in sym2raw over the 48 rotations. Mutates self like Java.
    pub fn getsym(&mut self, sym2raw: &[i32]) -> i32 {
        for j in 0..48 {
            if let Ok(cord) = sym2raw.binary_search(&self.get()) {
                return cord as i32 * 64 + j;
            }
            self.rot_step(j);
        }
        -1
    }

    #[inline]
    fn rot_step(&mut self, j: i32) {
        self.rot(0);
        if j % 2 == 1 {
            self.rot(1);
        }
        if j % 8 == 7 {
            self.rot(2);
        }
        if j % 16 == 15 {
            self.rot(3);
        }
    }

    pub fn rot(&mut self, r: i32) {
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
                let ct = &mut self.ct;
                swap4(ct, 0, 3, 1, 2, 1);
                swap4(ct, 8, 11, 9, 10, 1);
                swap4(ct, 4, 7, 5, 6, 1);
                swap4(ct, 12, 15, 13, 14, 1);
                swap4(ct, 16, 19, 21, 22, 1);
                swap4(ct, 17, 18, 20, 23, 1);
            }
            3 => {
                self.do_move(UW1);
                self.do_move(DW3);
                self.do_move(FW1);
                self.do_move(BW3);
            }
            _ => {}
        }
    }

    pub fn rotate(&mut self, r: i32) {
        for j in 0..r {
            self.rot_step(j);
        }
    }

    /// Center1.getSolvedSym(CenterCube)
    pub fn get_solved_sym(cube: &[i8; 24]) -> i32 {
        let mut c = Self { ct: *cube };
        for j in 0..48 {
            let check = (0..24).all(|i| c.ct[i] as i32 == super::cubes::CENTER_FACELET[i] / 16);
            if check {
                return j;
            }
            c.rot_step(j);
        }
        -1
    }
}

pub(crate) fn build() -> Center1Tables {
    // initSym
    let mut symmult = [[0i32; 48]; 48];
    let mut symmove = [[0i32; 36]; 48];
    let mut syminv = [0i32; 48];
    let mut finish = [0i32; 48];
    let mut c = Center1::new();
    for i in 0..24 {
        c.ct[i] = i as i8;
    }
    let mut d = c;
    let e = c;
    let mut f;
    for i in 0..48 {
        for j in 0..48 {
            for k in 0..48 {
                if c == d {
                    symmult[i as usize][j as usize] = k;
                    if k == 0 {
                        syminv[i as usize] = j;
                    }
                }
                d.rot_step(k);
            }
            c.rot_step(j);
        }
        c.rot_step(i);
    }
    for i in 0..48usize {
        c = e;
        c.rotate(syminv[i]);
        for j in 0..36 {
            d = c;
            d.do_move(j);
            d.rotate(i as i32);
            for k in 0..36 {
                f = e;
                f.do_move(k);
                if f == d {
                    symmove[i][j as usize] = k;
                    break;
                }
            }
        }
    }
    c.set(0);
    for i in 0..48 {
        finish[syminv[i as usize] as usize] = c.get();
        c.rot_step(i);
    }

    // initSym2Raw (with raw2sym allocated)
    let mut raw2sym = vec![0i32; N_RAW];
    let mut sym2raw = vec![0i32; N_SYM];
    let mut occ = vec![0i32; N_RAW / 32 + 1];
    let mut count = 0usize;
    let mut c = Center1::new();
    for i in 0..N_RAW {
        if (occ[i >> 5] & (1 << (i & 0x1f))) == 0 {
            c.set(i as i32);
            for j in 0..48 {
                let idx = c.get() as usize;
                occ[idx >> 5] |= 1 << (idx & 0x1f);
                raw2sym[idx] = (count as i32) << 6 | syminv[j as usize];
                c.rot_step(j);
            }
            sym2raw[count] = i as i32;
            count += 1;
        }
    }
    debug_assert_eq!(count, N_SYM);

    // createMoveTable (getsym via raw2sym)
    let mut ctsmv = vec![[0i32; 36]; N_SYM];
    let mut dd = Center1::new();
    for i in 0..N_SYM {
        dd.set(sym2raw[i]);
        for m in 0..36 {
            let mut cc = dd;
            cc.do_move(m);
            ctsmv[i][m as usize] = raw2sym[cc.get() as usize];
        }
    }
    drop(raw2sym);

    // createPrun
    let mut csprun = vec![-1i8; N_SYM];
    csprun[0] = 0;
    let mut depth: i32 = 0;
    let mut done = 1;
    while done != N_SYM {
        let inv = depth > 4;
        let select = if inv { -1 } else { depth };
        let check = if inv { depth } else { -1 };
        depth += 1;
        for i in 0..N_SYM {
            if csprun[i] as i32 != select {
                continue;
            }
            for m in 0..27 {
                let idx = (ctsmv[i][m] >> 6) as usize;
                if csprun[idx] as i32 != check {
                    continue;
                }
                done += 1;
                if inv {
                    csprun[i] = depth as i8;
                    break;
                } else {
                    csprun[idx] = depth as i8;
                }
            }
        }
    }

    Center1Tables {
        ctsmv,
        sym2raw,
        csprun,
        symmult,
        symmove,
        syminv,
        finish,
    }
}

/// Center1.rot2str (only used with rotation = true).
pub(crate) const ROT2STR: [&str; 48] = [
    "", "y2", "x", "x y2", "x2", "z2", "x'", "x' y2", "", "", "", "", "", "", "", "", "y z",
    "y' z'", "y2 z", "z'", "y' z", "y z'", "z", "z y2", "", "", "", "", "", "", "", "", "y' x'",
    "y x", "y'", "y", "y' x", "y x'", "y z2", "y' z2", "", "", "", "", "", "", "", "",
];
