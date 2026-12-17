//! Port of cs/min2phase/CubieCube.java. The Java static symmetry/move data
//! (initMove/initSym) lives in [`SymData`]; the raw<->sym coordinate arrays
//! (initSym2Raw/initPermSym2Raw) are built in `coord_cube` as part of the
//! table set.
use super::coord_cube::Tables;
use super::util::{get_comb, get_n_parity, get_n_perm, set_comb, set_n_perm};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CubieCube {
    pub ca: [u8; 8],
    pub ea: [u8; 12],
}

impl Default for CubieCube {
    fn default() -> Self {
        Self {
            ca: [0, 1, 2, 3, 4, 5, 6, 7],
            ea: [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22],
        }
    }
}

pub const SYM_E2C_MAGIC: i32 = 0x00DDDD00;
#[inline(always)]
pub fn esym2csym(idx: i32) -> i32 {
    idx ^ (SYM_E2C_MAGIC >> ((idx & 0xf) << 1) & 3)
}

pub const URF_MOVE: [[u8; 18]; 6] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17],
    [6, 7, 8, 0, 1, 2, 3, 4, 5, 15, 16, 17, 9, 10, 11, 12, 13, 14],
    [3, 4, 5, 6, 7, 8, 0, 1, 2, 12, 13, 14, 15, 16, 17, 9, 10, 11],
    [2, 1, 0, 5, 4, 3, 8, 7, 6, 11, 10, 9, 14, 13, 12, 17, 16, 15],
    [8, 7, 6, 2, 1, 0, 5, 4, 3, 17, 16, 15, 11, 10, 9, 14, 13, 12],
    [5, 4, 3, 8, 7, 6, 2, 1, 0, 14, 13, 12, 17, 16, 15, 11, 10, 9],
];

/// prod = a * b, corners only.
pub fn corn_mult(a: &CubieCube, b: &CubieCube, prod: &mut CubieCube) {
    for corn in 0..8 {
        let bc = b.ca[corn];
        let ac = a.ca[(bc & 7) as usize];
        let ori_a = (ac >> 3) as i32;
        let ori_b = (bc >> 3) as i32;
        prod.ca[corn] = ((ac & 7) as i32 | (ori_a + ori_b) % 3 << 3) as u8;
    }
}

/// prod = a * b, corners only, mirrored orientations considered.
pub fn corn_mult_full(a: &CubieCube, b: &CubieCube, prod: &mut CubieCube) {
    for corn in 0..8 {
        let bc = b.ca[corn];
        let ac = a.ca[(bc & 7) as usize];
        let ori_a = (ac >> 3) as i32;
        let ori_b = (bc >> 3) as i32;
        let mut ori = ori_a + if ori_a < 3 { ori_b } else { 6 - ori_b };
        ori = ori % 3 + if (ori_a < 3) == (ori_b < 3) { 0 } else { 3 };
        prod.ca[corn] = ((ac & 7) as i32 | ori << 3) as u8;
    }
}

/// prod = a * b, edges only.
pub fn edge_mult(a: &CubieCube, b: &CubieCube, prod: &mut CubieCube) {
    for ed in 0..12 {
        let be = b.ea[ed];
        prod.ea[ed] = a.ea[(be >> 1) as usize] ^ (be & 1);
    }
}

/// Full product a * b (CornMult + EdgeMult).
pub fn mult(a: &CubieCube, b: &CubieCube) -> CubieCube {
    let mut p = CubieCube::default();
    corn_mult(a, b, &mut p);
    edge_mult(a, b, &mut p);
    p
}

/// Static data from CubieCube's class initializer (initMove + initSym).
pub struct SymData {
    pub cube_sym: [CubieCube; 16],
    pub move_cube: [CubieCube; 18],
    pub move_cube_sym: [i64; 18],
    pub first_move_sym: [i32; 48],
    pub sym_mult: [[i32; 16]; 16],
    pub sym_mult_inv: [[i32; 16]; 16],
    pub sym_move: [[i32; 18]; 16],
    pub sym8_move: [i32; 8 * 18],
    pub sym_move_ud: [[i32; 18]; 16],
    pub urf1: CubieCube,
    pub urf2: CubieCube,
}

pub fn sym_data() -> &'static SymData {
    static DATA: OnceLock<SymData> = OnceLock::new();
    DATA.get_or_init(SymData::build)
}

impl SymData {
    fn build() -> Self {
        let mut s = SymData {
            cube_sym: [CubieCube::default(); 16],
            move_cube: [CubieCube::default(); 18],
            move_cube_sym: [0; 18],
            first_move_sym: [0; 48],
            sym_mult: [[0; 16]; 16],
            sym_mult_inv: [[0; 16]; 16],
            sym_move: [[0; 18]; 16],
            sym8_move: [0; 8 * 18],
            sym_move_ud: [[0; 18]; 16],
            urf1: CubieCube::new(2531, 1373, 67026819, 1367),
            urf2: CubieCube::new(2089, 1906, 322752913, 2040),
        };
        // initMove
        s.move_cube[0] = CubieCube::new(15120, 0, 119750400, 0);
        s.move_cube[3] = CubieCube::new(21021, 1494, 323403417, 0);
        s.move_cube[6] = CubieCube::new(8064, 1236, 29441808, 550);
        s.move_cube[9] = CubieCube::new(9, 0, 5880, 0);
        s.move_cube[12] = CubieCube::new(1230, 412, 2949660, 0);
        s.move_cube[15] = CubieCube::new(224, 137, 328552, 137);
        for a in (0..18).step_by(3) {
            for p in 0..2 {
                s.move_cube[a + p + 1] = mult(&s.move_cube[a + p], &s.move_cube[a]);
            }
        }
        // initSym
        let mut c = CubieCube::default();
        let mut d = CubieCube::default();
        let f2 = CubieCube::new(28783, 0, 259268407, 0);
        let u4 = CubieCube::new(15138, 0, 119765538, 7);
        let mut lr2 = CubieCube::new(5167, 0, 83473207, 0);
        for v in lr2.ca.iter_mut() {
            *v |= 3 << 3;
        }
        for i in 0..16 {
            s.cube_sym[i] = c;
            corn_mult_full(&c, &u4, &mut d);
            edge_mult(&c, &u4, &mut d);
            std::mem::swap(&mut c, &mut d);
            if i % 4 == 3 {
                corn_mult_full(&c, &lr2, &mut d);
                edge_mult(&c, &lr2, &mut d);
                std::mem::swap(&mut c, &mut d);
            }
            if i % 8 == 7 {
                corn_mult_full(&c, &f2, &mut d);
                edge_mult(&c, &f2, &mut d);
                std::mem::swap(&mut c, &mut d);
            }
        }
        for i in 0..16 {
            for j in 0..16 {
                corn_mult_full(&s.cube_sym[i], &s.cube_sym[j], &mut c);
                for k in 0..16 {
                    if s.cube_sym[k].ca == c.ca {
                        s.sym_mult[i][j] = k as i32;
                        s.sym_mult_inv[k][j] = i as i32;
                        break;
                    }
                }
            }
        }
        for j in 0..18 {
            for sy in 0..16 {
                s.corn_conjugate(&s.move_cube[j], s.sym_mult_inv[0][sy], &mut c);
                for m in 0..18 {
                    if s.move_cube[m].ca == c.ca {
                        s.sym_move[sy][j] = m as i32;
                        s.sym_move_ud[sy][super::util::STD2UD[j] as usize] = super::util::STD2UD[m];
                        break;
                    }
                }
                if sy % 2 == 0 {
                    s.sym8_move[j << 3 | sy >> 1] = s.sym_move[sy][j];
                }
            }
        }
        for i in 0..18 {
            s.move_cube_sym[i] = s.move_cube[i].self_symmetry(&s);
            let mut j = i;
            for sy in 0..48 {
                if s.sym_move[sy % 16][j] < i as i32 {
                    s.first_move_sym[sy] |= 1 << i;
                }
                if sy % 16 == 15 {
                    j = URF_MOVE[2][j] as usize;
                }
            }
        }
        s
    }

    /// b = S_idx^-1 * a * S_idx, corners only.
    pub fn corn_conjugate(&self, a: &CubieCube, idx: i32, b: &mut CubieCube) {
        let sinv = &self.cube_sym[self.sym_mult_inv[0][idx as usize] as usize];
        let s = &self.cube_sym[idx as usize];
        for corn in 0..8 {
            let x = a.ca[(s.ca[corn] & 7) as usize];
            let y = sinv.ca[(x & 7) as usize];
            let ori_a = (y >> 3) as i32;
            let ori_b = (x >> 3) as i32;
            let ori = if ori_a < 3 { ori_b } else { (3 - ori_b) % 3 };
            b.ca[corn] = ((y & 7) as i32 | ori << 3) as u8;
        }
    }

    /// b = S_idx^-1 * a * S_idx, edges only.
    pub fn edge_conjugate(&self, a: &CubieCube, idx: i32, b: &mut CubieCube) {
        let sinv = &self.cube_sym[self.sym_mult_inv[0][idx as usize] as usize];
        let s = &self.cube_sym[idx as usize];
        for ed in 0..12 {
            let x = a.ea[(s.ea[ed] >> 1) as usize];
            b.ea[ed] = sinv.ea[(x >> 1) as usize] ^ (x & 1) ^ (s.ea[ed] & 1);
        }
    }

    pub fn get_skip_moves(&self, mut ssym: i64) -> i32 {
        let mut ret = 0;
        let mut i = 1;
        loop {
            ssym >>= 1;
            if ssym == 0 {
                break;
            }
            if ssym & 1 == 1 {
                ret |= self.first_move_sym[i];
            }
            i += 1;
        }
        ret
    }
}

impl CubieCube {
    pub fn new(cperm: i32, twist: i32, eperm: i32, flip: i32) -> Self {
        let mut c = Self::default();
        c.set_cperm(cperm);
        c.set_twist(twist);
        set_n_perm(&mut c.ea, eperm, 12, true);
        c.set_flip(flip);
        c
    }

    pub fn inv_cubie_cube(&mut self) {
        let mut temps = CubieCube::default();
        for edge in 0..12u8 {
            let e = self.ea[edge as usize];
            temps.ea[(e >> 1) as usize] = edge << 1 | e & 1;
        }
        for corn in 0..8u8 {
            let c = self.ca[corn as usize];
            temps.ca[(c & 7) as usize] = corn | (0x20u8 >> (c >> 3)) & 0x18;
        }
        *self = temps;
    }

    /// this = S_urf^-1 * this * S_urf.
    pub fn urf_conjugate(&mut self, s: &SymData) {
        let mut temps = CubieCube::default();
        corn_mult(&s.urf2, self, &mut temps);
        corn_mult(&temps, &s.urf1, self);
        edge_mult(&s.urf2, self, &mut temps);
        edge_mult(&temps, &s.urf1, self);
    }

    pub fn get_flip(&self) -> i32 {
        let mut idx = 0;
        for i in 0..11 {
            idx = idx << 1 | (self.ea[i] & 1) as i32;
        }
        idx
    }
    pub fn set_flip(&mut self, mut idx: i32) {
        let mut parity = 0;
        for i in (0..11).rev() {
            let val = idx & 1;
            parity ^= val;
            self.ea[i] = (self.ea[i] & 0xfe) | val as u8;
            idx >>= 1;
        }
        self.ea[11] = (self.ea[11] & 0xfe) | parity as u8;
    }
    pub fn get_flip_sym(&self, t: &Tables) -> i32 {
        t.flip_r2s[self.get_flip() as usize] as i32
    }
    pub fn get_twist(&self) -> i32 {
        let mut idx = 0;
        for i in 0..7 {
            idx += (idx << 1) + (self.ca[i] >> 3) as i32;
        }
        idx
    }
    pub fn set_twist(&mut self, mut idx: i32) {
        let mut twst = 15;
        for i in (0..7).rev() {
            let val = idx % 3;
            twst -= val;
            self.ca[i] = (self.ca[i] & 7) | (val << 3) as u8;
            idx /= 3;
        }
        self.ca[7] = (self.ca[7] & 7) | ((twst % 3) << 3) as u8;
    }
    pub fn get_twist_sym(&self, t: &Tables) -> i32 {
        t.twist_r2s[self.get_twist() as usize] as i32
    }
    pub fn get_ud_slice(&self) -> i32 {
        494 - get_comb(&self.ea, 8, true)
    }
    pub fn set_ud_slice(&mut self, idx: i32) {
        set_comb(&mut self.ea, 494 - idx, 8, true);
    }
    pub fn get_cperm(&self) -> i32 {
        get_n_perm(&self.ca, 8, false)
    }
    pub fn set_cperm(&mut self, idx: i32) {
        set_n_perm(&mut self.ca, idx, 8, false);
    }
    pub fn get_cperm_sym(&self, t: &Tables) -> i32 {
        esym2csym(t.eperm_r2s[self.get_cperm() as usize] as i32)
    }
    pub fn get_eperm(&self) -> i32 {
        get_n_perm(&self.ea, 8, true)
    }
    pub fn set_eperm(&mut self, idx: i32) {
        set_n_perm(&mut self.ea, idx, 8, true);
    }
    pub fn get_eperm_sym(&self, t: &Tables) -> i32 {
        t.eperm_r2s[self.get_eperm() as usize] as i32
    }
    pub fn get_mperm(&self) -> i32 {
        get_n_perm(&self.ea, 12, true) % 24
    }
    pub fn set_mperm(&mut self, idx: i32) {
        set_n_perm(&mut self.ea, idx, 12, true);
    }
    pub fn get_ccomb(&self) -> i32 {
        get_comb(&self.ca, 0, false)
    }
    pub fn set_ccomb(&mut self, idx: i32) {
        set_comb(&mut self.ca, idx, 0, false);
    }

    /// CubieCube.verify: 0 if solvable, else -2..-6 (see Search.solution).
    pub fn verify(&self) -> i32 {
        let mut sum = 0;
        let mut edge_mask = 0;
        for e in 0..12 {
            edge_mask |= 1 << (self.ea[e] >> 1);
            sum ^= self.ea[e] & 1;
        }
        if edge_mask != 0xfff {
            return -2;
        }
        if sum != 0 {
            return -3;
        }
        let mut corn_mask = 0;
        let mut sum = 0;
        for c in 0..8 {
            corn_mask |= 1 << (self.ca[c] & 7);
            sum += (self.ca[c] >> 3) as i32;
        }
        if corn_mask != 0xff {
            return -4;
        }
        if sum % 3 != 0 {
            return -5;
        }
        if (self.get_edge_parity_bit() ^ self.get_corner_parity_bit()) != 0 {
            return -6;
        }
        0
    }
    pub fn get_edge_parity_bit(&self) -> i32 {
        get_n_parity(get_n_perm(&self.ea, 12, true), 12)
    }
    pub fn get_corner_parity_bit(&self) -> i32 {
        get_n_parity(self.get_cperm(), 8)
    }

    pub fn self_symmetry(&self, s: &SymData) -> i64 {
        let mut c = *self;
        let mut d = CubieCube::default();
        let mut sym = 0i64;
        for i in 0..96 {
            s.corn_conjugate(&c, s.sym_mult_inv[0][i % 16], &mut d);
            if d.ca == self.ca {
                s.edge_conjugate(&c, s.sym_mult_inv[0][i % 16], &mut d);
                if d.ea == self.ea {
                    sym |= 1i64 << i.min(48);
                }
            }
            if i % 16 == 15 {
                c.urf_conjugate(s);
            }
            if i % 48 == 47 {
                c.inv_cubie_cube();
            }
        }
        sym
    }
}
