//! Port of cs/min2phase/CoordCube.java plus the raw<->sym coordinate arrays
//! of CubieCube (initSym2Raw / initPermSym2Raw). All tables are built once,
//! lazily, in the same order as Java's `CoordCube.init(true)`.
//!
//! Java `char[][]` move/conjugate tables are flat `Vec<u16>` here (row-major,
//! row width given by the `*_W` constants); pruning tables are Java `int[]`
//! packed 8 x 4 bits, kept as `i32` with Java's wrapping arithmetic.
use super::cubie_cube::{corn_mult, edge_mult, sym_data, CubieCube, SymData, SYM_E2C_MAGIC};
use super::util::{get_comb, get_n_parity, UD2STD};
use std::sync::OnceLock;

pub const N_MOVES: usize = 18;
pub const N_MOVES2: usize = 10;
pub const N_SLICE: usize = 495;
pub const N_TWIST: usize = 2187;
pub const N_TWIST_SYM: usize = 324;
pub const N_FLIP: usize = 2048;
pub const N_FLIP_SYM: usize = 336;
pub const N_PERM: usize = 40320;
pub const N_PERM_SYM: usize = 2768;
pub const N_MPERM: usize = 24;
pub const N_COMB: usize = 140;
pub const P2_PARITY_MOVE: i32 = 0xA5;

/// Row widths of the flat tables.
pub const SLICE_MOVE_W: usize = N_MOVES;
pub const SLICE_CONJ_W: usize = 8;
pub const TWIST_MOVE_W: usize = N_MOVES;
pub const FLIP_MOVE_W: usize = N_MOVES;
pub const PERM_MOVE_W: usize = N_MOVES2;
pub const MPERM_CONJ_W: usize = 16;
pub const COMB_CONJ_W: usize = 16;

pub struct Tables {
    // CubieCube raw<->sym arrays
    pub flip_s2r: Vec<u16>,
    pub twist_s2r: Vec<u16>,
    pub eperm_s2r: Vec<u16>,
    pub perm2combp: Vec<u8>,
    pub perm_inv_edge_sym: Vec<u16>,
    pub mperm_inv: Vec<u8>,
    pub flip_r2s: Vec<u16>,
    pub twist_r2s: Vec<u16>,
    pub eperm_r2s: Vec<u16>,
    pub flip_s2rf: Vec<u16>,
    pub sym_state_twist: Vec<u16>,
    pub sym_state_flip: Vec<u16>,
    pub sym_state_perm: Vec<u16>,
    // phase 1
    pub slice_move: Vec<u16>,
    pub twist_move: Vec<u16>,
    pub flip_move: Vec<u16>,
    pub slice_conj: Vec<u16>,
    pub slice_twist_prun: Vec<i32>,
    pub slice_flip_prun: Vec<i32>,
    pub twist_flip_prun: Vec<i32>,
    // phase 2
    pub cperm_move: Vec<u16>,
    pub eperm_move: Vec<u16>,
    pub mperm_move: Vec<u16>,
    pub mperm_conj: Vec<u16>,
    pub comb_move: Vec<u16>,
    pub comb_conj: Vec<u16>,
    pub mcperm_prun: Vec<i32>,
    pub eperm_comb_prun: Vec<i32>,
}

/// All min2phase tables (Search.init()), built on first use.
pub fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(Tables::build)
}

#[inline(always)]
pub fn set_pruning(table: &mut [i32], index: usize, value: i32) {
    table[index >> 3] ^= value.wrapping_shl(((index & 7) << 2) as u32);
}
#[inline(always)]
pub fn get_pruning(table: &[i32], index: usize) -> i32 {
    table[index >> 3] >> ((index & 7) << 2) & 0xf
}
#[inline(always)]
fn has_zero(val: i32) -> bool {
    (val.wrapping_sub(0x11111111) & !val & 0x88888888u32 as i32) != 0
}

/// CubieCube.initSym2Raw. coord: 0 flip, 1 twist, 2 eperm.
fn init_sym2raw(
    s: &SymData,
    n_raw: usize,
    sym2raw: &mut [u16],
    raw2sym: &mut [u16],
    sym_state: &mut [u16],
    flip_s2rf: &mut [u16],
    coord: i32,
) -> usize {
    let mut c = CubieCube::default();
    let mut d = CubieCube::default();
    let mut count = 0usize;
    let sym_inc = if coord >= 2 { 1 } else { 2 };
    let is_edge = coord != 1;
    for i in 0..n_raw {
        if raw2sym[i] != 0 {
            continue;
        }
        match coord {
            0 => c.set_flip(i as i32),
            1 => c.set_twist(i as i32),
            _ => c.set_eperm(i as i32),
        }
        let mut sy = 0;
        while sy < 16 {
            if is_edge {
                s.edge_conjugate(&c, sy as i32, &mut d);
            } else {
                s.corn_conjugate(&c, sy as i32, &mut d);
            }
            let idx = match coord {
                0 => d.get_flip(),
                1 => d.get_twist(),
                _ => d.get_eperm(),
            } as usize;
            if coord == 0 {
                flip_s2rf[count << 3 | sy >> 1] = idx as u16;
            }
            if idx == i {
                sym_state[count] |= 1 << (sy / sym_inc);
            }
            let sym_idx = (count << 4 | sy) / sym_inc;
            raw2sym[idx] = sym_idx as u16;
            sy += sym_inc;
        }
        sym2raw[count] = i as u16;
        count += 1;
    }
    count
}

/// Generic description of one initRawSymPrun call.
struct PrunSpec<'a> {
    /// Some((RawMove, RawConj, raw move width, raw conj width, N_RAW)); None for TwistFlipPrun.
    raw: Option<(&'a [u16], &'a [u16], usize, usize, usize)>,
    sym_move: &'a [u16],
    sym_move_w: usize,
    sym_state: &'a [u16],
    flag: i32,
}

/// CoordCube.initRawSymPrun with fullInit = true from an empty table.
fn init_raw_sym_prun(prun_table: &mut [i32], spec: &PrunSpec<'_>, t: &Tables, s: &SymData) {
    let flag = spec.flag;
    let sym_shift = flag & 0xf;
    let sym_e2c_magic = if (flag >> 4) & 1 == 1 {
        SYM_E2C_MAGIC
    } else {
        0
    };
    let is_phase2 = (flag >> 5) & 1 == 1;
    let inv_depth = flag >> 8 & 0xf;
    let max_depth = flag >> 12 & 0xf;
    let search_depth = max_depth;

    let sym_mask = (1 << sym_shift) - 1;
    let is_tfp = spec.raw.is_none();
    let n_raw = match spec.raw {
        None => N_FLIP,
        Some((_, _, _, _, n)) => n,
    };
    let n_sym = spec.sym_move.len() / spec.sym_move_w;
    let n_size = n_raw * n_sym;
    let n_moves: i32 = if is_phase2 { 10 } else { 18 };
    let next_axis_magic: i32 = if n_moves == 10 { 0x42 } else { 0x92492 };

    let mut depth = get_pruning(prun_table, n_size) - 1;
    let mut _done = 0;

    if depth == -1 {
        for v in prun_table.iter_mut().take(n_size / 8 + 1) {
            *v = 0x11111111;
        }
        set_pruning(prun_table, 0, 1);
        depth = 0;
        _done = 1;
    }

    while depth < search_depth {
        let mask = (depth + 1).wrapping_mul(0x11111111) ^ -1;
        for v in prun_table.iter_mut() {
            let mut val = *v ^ mask;
            val &= val >> 1;
            *v = v.wrapping_add(val & (val >> 2) & 0x11111111);
        }

        let inv = depth > inv_depth;
        let select = if inv { depth + 2 } else { depth };
        let sel_arr_mask = select.wrapping_mul(0x11111111);
        let check = if inv { depth } else { depth + 2 };
        depth += 1;
        let xor_val = depth ^ (depth + 1);
        let mut val: i32 = 0;
        let mut i = 0usize;
        while i < n_size {
            'body: {
                if (i & 7) == 0 {
                    val = prun_table[i >> 3];
                    if !has_zero(val ^ sel_arr_mask) {
                        i += 7;
                        break 'body;
                    }
                }
                if (val & 0xf) != select {
                    break 'body;
                }
                let raw = i % n_raw;
                let sym = i / n_raw;
                let mut flip = 0i32;
                let mut fsym = 0i32;
                if is_tfp {
                    flip = t.flip_r2s[raw] as i32;
                    fsym = flip & 7;
                    flip >>= 3;
                }
                let mut m: i32 = 0;
                while m < n_moves {
                    'mv: {
                        let mut symx = spec.sym_move[sym * spec.sym_move_w + m as usize] as i32;
                        let rawx: usize = match spec.raw {
                            None => {
                                t.flip_s2rf[(t.flip_move[flip as usize * FLIP_MOVE_W
                                    + s.sym8_move[(m << 3 | fsym) as usize] as usize]
                                    as i32
                                    ^ fsym
                                    ^ (symx & sym_mask))
                                    as usize] as usize
                            }
                            Some((raw_move, raw_conj, rmw, rcw, _)) => {
                                raw_conj[raw_move[raw * rmw + m as usize] as usize * rcw
                                    + (symx & sym_mask) as usize]
                                    as usize
                            }
                        };
                        symx >>= sym_shift;
                        let idx = symx as usize * n_raw + rawx;
                        let prun = get_pruning(prun_table, idx);
                        if prun != check {
                            if prun < depth - 1 {
                                m += next_axis_magic >> m & 3;
                            }
                            break 'mv;
                        }
                        _done += 1;
                        if inv {
                            set_pruning(prun_table, i, xor_val);
                            // Java `break` out of the move loop
                            m = n_moves;
                            break 'mv;
                        }
                        set_pruning(prun_table, idx, xor_val);
                        let mut j: i32 = 1;
                        let mut sym_state = spec.sym_state[symx as usize] as i32;
                        loop {
                            sym_state >>= 1;
                            if sym_state == 0 {
                                break;
                            }
                            if (sym_state & 1) == 1 {
                                let mut idxx = symx as usize * n_raw;
                                match spec.raw {
                                    None => {
                                        idxx += t.flip_s2rf[(t.flip_r2s[rawx] as i32 ^ j) as usize]
                                            as usize;
                                    }
                                    Some((_, raw_conj, _, rcw, _)) => {
                                        idxx += raw_conj[rawx * rcw
                                            + (j ^ (sym_e2c_magic >> (j << 1) & 3)) as usize]
                                            as usize;
                                    }
                                }
                                if get_pruning(prun_table, idxx) == check {
                                    set_pruning(prun_table, idxx, xor_val);
                                    _done += 1;
                                }
                            }
                            j += 1;
                        }
                    }
                    m += 1;
                }
            }
            i += 1;
            val >>= 4;
        }
    }
}

impl Tables {
    fn build() -> Self {
        let s = sym_data();
        let mut t = Tables {
            flip_s2r: vec![0; N_FLIP_SYM],
            twist_s2r: vec![0; N_TWIST_SYM],
            eperm_s2r: vec![0; N_PERM_SYM],
            perm2combp: vec![0; N_PERM_SYM],
            perm_inv_edge_sym: vec![0; N_PERM_SYM],
            mperm_inv: vec![0; N_MPERM],
            flip_r2s: vec![0; N_FLIP],
            twist_r2s: vec![0; N_TWIST],
            eperm_r2s: vec![0; N_PERM],
            flip_s2rf: vec![0; N_FLIP_SYM * 8],
            sym_state_twist: vec![0; N_TWIST_SYM],
            sym_state_flip: vec![0; N_FLIP_SYM],
            sym_state_perm: vec![0; N_PERM_SYM],
            slice_move: vec![0; N_SLICE * SLICE_MOVE_W],
            twist_move: vec![0; N_TWIST_SYM * TWIST_MOVE_W],
            flip_move: vec![0; N_FLIP_SYM * FLIP_MOVE_W],
            slice_conj: vec![0; N_SLICE * SLICE_CONJ_W],
            slice_twist_prun: vec![0; N_SLICE * N_TWIST_SYM / 8 + 1],
            slice_flip_prun: vec![0; N_SLICE * N_FLIP_SYM / 8 + 1],
            twist_flip_prun: vec![0; N_FLIP * N_TWIST_SYM / 8 + 1],
            cperm_move: vec![0; N_PERM_SYM * PERM_MOVE_W],
            eperm_move: vec![0; N_PERM_SYM * PERM_MOVE_W],
            mperm_move: vec![0; N_MPERM * PERM_MOVE_W],
            mperm_conj: vec![0; N_MPERM * MPERM_CONJ_W],
            comb_move: vec![0; N_COMB * PERM_MOVE_W],
            comb_conj: vec![0; N_COMB * COMB_CONJ_W],
            mcperm_prun: vec![0; N_MPERM * N_PERM_SYM / 8 + 1],
            eperm_comb_prun: vec![0; N_COMB * N_PERM_SYM / 8 + 1],
        };

        // CubieCube.initPermSym2Raw
        let mut unused = [0u16; 0];
        init_sym2raw(
            s,
            N_PERM,
            &mut t.eperm_s2r,
            &mut t.eperm_r2s,
            &mut t.sym_state_perm,
            &mut unused,
            2,
        );
        let mut cc = CubieCube::default();
        for i in 0..N_PERM_SYM {
            cc.set_eperm(t.eperm_s2r[i] as i32);
            t.perm2combp[i] =
                (get_comb(&cc.ea, 0, true) + get_n_parity(t.eperm_s2r[i] as i32, 8) * 70) as u8;
            cc.inv_cubie_cube();
            t.perm_inv_edge_sym[i] = cc.get_eperm_sym(&t) as u16;
        }
        for i in 0..N_MPERM {
            cc.set_mperm(i as i32);
            cc.inv_cubie_cube();
            t.mperm_inv[i] = cc.get_mperm() as u8;
        }

        let mut c = CubieCube::default();
        let mut d = CubieCube::default();
        // initCPermMove
        let mut v = vec![0u16; N_PERM_SYM * PERM_MOVE_W];
        for i in 0..N_PERM_SYM {
            c.set_cperm(t.eperm_s2r[i] as i32);
            for j in 0..N_MOVES2 {
                corn_mult(&c, &s.move_cube[UD2STD[j] as usize], &mut d);
                v[i * PERM_MOVE_W + j] = d.get_cperm_sym(&t) as u16;
            }
        }
        t.cperm_move = v;
        // initEPermMove
        let mut c = CubieCube::default();
        let mut d = CubieCube::default();
        let mut v = vec![0u16; N_PERM_SYM * PERM_MOVE_W];
        for i in 0..N_PERM_SYM {
            c.set_eperm(t.eperm_s2r[i] as i32);
            for j in 0..N_MOVES2 {
                edge_mult(&c, &s.move_cube[UD2STD[j] as usize], &mut d);
                v[i * PERM_MOVE_W + j] = d.get_eperm_sym(&t) as u16;
            }
        }
        t.eperm_move = v;
        // initMPermMoveConj
        let mut c = CubieCube::default();
        let mut d = CubieCube::default();
        for i in 0..N_MPERM {
            c.set_mperm(i as i32);
            for j in 0..N_MOVES2 {
                edge_mult(&c, &s.move_cube[UD2STD[j] as usize], &mut d);
                t.mperm_move[i * PERM_MOVE_W + j] = d.get_mperm() as u16;
            }
            for j in 0..16 {
                s.edge_conjugate(&c, s.sym_mult_inv[0][j], &mut d);
                t.mperm_conj[i * MPERM_CONJ_W + j] = d.get_mperm() as u16;
            }
        }
        // initCombPMoveConj
        let mut c = CubieCube::default();
        let mut d = CubieCube::default();
        for i in 0..N_COMB {
            c.set_ccomb((i % 70) as i32);
            let hi = (i / 70) as i32;
            for j in 0..N_MOVES2 {
                corn_mult(&c, &s.move_cube[UD2STD[j] as usize], &mut d);
                t.comb_move[i * PERM_MOVE_W + j] =
                    (d.get_ccomb() + 70 * ((P2_PARITY_MOVE >> j & 1) ^ hi)) as u16;
            }
            for j in 0..16 {
                s.corn_conjugate(&c, s.sym_mult_inv[0][j], &mut d);
                t.comb_conj[i * COMB_CONJ_W + j] = (d.get_ccomb() + 70 * hi) as u16;
            }
        }

        // CubieCube.initFlipSym2Raw / initTwistSym2Raw
        init_sym2raw(
            s,
            N_FLIP,
            &mut t.flip_s2r,
            &mut t.flip_r2s,
            &mut t.sym_state_flip,
            &mut t.flip_s2rf,
            0,
        );
        init_sym2raw(
            s,
            N_TWIST,
            &mut t.twist_s2r,
            &mut t.twist_r2s,
            &mut t.sym_state_twist,
            &mut unused,
            1,
        );
        // initFlipMove
        let mut c = CubieCube::default();
        let mut d = CubieCube::default();
        for i in 0..N_FLIP_SYM {
            c.set_flip(t.flip_s2r[i] as i32);
            for j in 0..N_MOVES {
                edge_mult(&c, &s.move_cube[j], &mut d);
                t.flip_move[i * FLIP_MOVE_W + j] = t.flip_r2s[d.get_flip() as usize];
            }
        }
        // initTwistMove
        let mut c = CubieCube::default();
        let mut d = CubieCube::default();
        for i in 0..N_TWIST_SYM {
            c.set_twist(t.twist_s2r[i] as i32);
            for j in 0..N_MOVES {
                corn_mult(&c, &s.move_cube[j], &mut d);
                t.twist_move[i * TWIST_MOVE_W + j] = t.twist_r2s[d.get_twist() as usize];
            }
        }
        // initUDSliceMoveConj
        let mut c = CubieCube::default();
        let mut d = CubieCube::default();
        for i in 0..N_SLICE {
            c.set_ud_slice(i as i32);
            for j in (0..N_MOVES).step_by(3) {
                edge_mult(&c, &s.move_cube[j], &mut d);
                t.slice_move[i * SLICE_MOVE_W + j] = d.get_ud_slice() as u16;
            }
            for j in (0..16).step_by(2) {
                s.edge_conjugate(&c, s.sym_mult_inv[0][j], &mut d);
                t.slice_conj[i * SLICE_CONJ_W + (j >> 1)] = d.get_ud_slice() as u16;
            }
        }
        for i in 0..N_SLICE {
            for j in (0..N_MOVES).step_by(3) {
                let mut udslice = t.slice_move[i * SLICE_MOVE_W + j] as usize;
                for k in 1..3 {
                    udslice = t.slice_move[udslice * SLICE_MOVE_W + j] as usize;
                    t.slice_move[i * SLICE_MOVE_W + j + k] = udslice as u16;
                }
            }
        }

        // Pruning tables, in Java's order.
        let mut p = std::mem::take(&mut t.mcperm_prun);
        init_raw_sym_prun(
            &mut p,
            &PrunSpec {
                raw: Some((
                    &t.mperm_move,
                    &t.mperm_conj,
                    PERM_MOVE_W,
                    MPERM_CONJ_W,
                    N_MPERM,
                )),
                sym_move: &t.cperm_move,
                sym_move_w: PERM_MOVE_W,
                sym_state: &t.sym_state_perm,
                flag: 0x8ea34,
            },
            &t,
            s,
        );
        t.mcperm_prun = p;
        let mut p = std::mem::take(&mut t.eperm_comb_prun);
        init_raw_sym_prun(
            &mut p,
            &PrunSpec {
                raw: Some((&t.comb_move, &t.comb_conj, PERM_MOVE_W, COMB_CONJ_W, N_COMB)),
                sym_move: &t.eperm_move,
                sym_move_w: PERM_MOVE_W,
                sym_state: &t.sym_state_perm,
                flag: 0x7d824,
            },
            &t,
            s,
        );
        t.eperm_comb_prun = p;
        let mut p = std::mem::take(&mut t.slice_twist_prun);
        init_raw_sym_prun(
            &mut p,
            &PrunSpec {
                raw: Some((
                    &t.slice_move,
                    &t.slice_conj,
                    SLICE_MOVE_W,
                    SLICE_CONJ_W,
                    N_SLICE,
                )),
                sym_move: &t.twist_move,
                sym_move_w: TWIST_MOVE_W,
                sym_state: &t.sym_state_twist,
                flag: 0x69603,
            },
            &t,
            s,
        );
        t.slice_twist_prun = p;
        let mut p = std::mem::take(&mut t.slice_flip_prun);
        init_raw_sym_prun(
            &mut p,
            &PrunSpec {
                raw: Some((
                    &t.slice_move,
                    &t.slice_conj,
                    SLICE_MOVE_W,
                    SLICE_CONJ_W,
                    N_SLICE,
                )),
                sym_move: &t.flip_move,
                sym_move_w: FLIP_MOVE_W,
                sym_state: &t.sym_state_flip,
                flag: 0x69603,
            },
            &t,
            s,
        );
        t.slice_flip_prun = p;
        let mut p = std::mem::take(&mut t.twist_flip_prun);
        init_raw_sym_prun(
            &mut p,
            &PrunSpec {
                raw: None,
                sym_move: &t.twist_move,
                sym_move_w: TWIST_MOVE_W,
                sym_state: &t.sym_state_twist,
                flag: 0x19603,
            },
            &t,
            s,
        );
        t.twist_flip_prun = p;
        t
    }
}

/// Phase-1 search node (CoordCube instance fields).
#[derive(Clone, Copy, Debug, Default)]
pub struct CoordCube {
    pub twist: i32,
    pub tsym: i32,
    pub flip: i32,
    pub fsym: i32,
    pub slice: i32,
    pub prun: i32,
    pub twistc: i32,
    pub flipc: i32,
}

impl CoordCube {
    pub fn set_with_prun(&mut self, t: &Tables, s: &SymData, cc: &CubieCube, depth: i32) -> bool {
        self.twist = cc.get_twist_sym(t);
        self.flip = cc.get_flip_sym(t);
        self.tsym = self.twist & 7;
        self.twist >>= 3;

        self.prun = get_pruning(
            &t.twist_flip_prun,
            (self.twist << 11 | t.flip_s2rf[(self.flip ^ self.tsym) as usize] as i32) as usize,
        );
        if self.prun > depth {
            return false;
        }

        self.fsym = self.flip & 7;
        self.flip >>= 3;

        self.slice = cc.get_ud_slice();
        self.prun = self.prun.max(
            get_pruning(
                &t.slice_twist_prun,
                self.twist as usize * N_SLICE
                    + t.slice_conj[self.slice as usize * SLICE_CONJ_W + self.tsym as usize]
                        as usize,
            )
            .max(get_pruning(
                &t.slice_flip_prun,
                self.flip as usize * N_SLICE
                    + t.slice_conj[self.slice as usize * SLICE_CONJ_W + self.fsym as usize]
                        as usize,
            )),
        );
        if self.prun > depth {
            return false;
        }

        let mut pc = CubieCube::default();
        s.corn_conjugate(cc, 1, &mut pc);
        s.edge_conjugate(cc, 1, &mut pc);
        self.twistc = pc.get_twist_sym(t);
        self.flipc = pc.get_flip_sym(t);
        self.prun = self.prun.max(get_pruning(
            &t.twist_flip_prun,
            ((self.twistc >> 3) << 11
                | t.flip_s2rf[(self.flipc ^ (self.twistc & 7)) as usize] as i32)
                as usize,
        ));
        self.prun <= depth
    }

    /// doMovePrun: returns the pruning value.
    pub fn do_move_prun(&mut self, t: &Tables, s: &SymData, cc: &CoordCube, m: i32) -> i32 {
        self.slice = t.slice_move[cc.slice as usize * SLICE_MOVE_W + m as usize] as i32;

        self.flip = t.flip_move
            [cc.flip as usize * FLIP_MOVE_W + s.sym8_move[(m << 3 | cc.fsym) as usize] as usize]
            as i32;
        self.fsym = (self.flip & 7) ^ cc.fsym;
        self.flip >>= 3;

        self.twist = t.twist_move
            [cc.twist as usize * TWIST_MOVE_W + s.sym8_move[(m << 3 | cc.tsym) as usize] as usize]
            as i32;
        self.tsym = (self.twist & 7) ^ cc.tsym;
        self.twist >>= 3;

        self.prun = get_pruning(
            &t.slice_twist_prun,
            self.twist as usize * N_SLICE
                + t.slice_conj[self.slice as usize * SLICE_CONJ_W + self.tsym as usize] as usize,
        )
        .max(get_pruning(
            &t.slice_flip_prun,
            self.flip as usize * N_SLICE
                + t.slice_conj[self.slice as usize * SLICE_CONJ_W + self.fsym as usize] as usize,
        ))
        .max(get_pruning(
            &t.twist_flip_prun,
            (self.twist << 11
                | t.flip_s2rf[(self.flip << 3 | (self.fsym ^ self.tsym)) as usize] as i32)
                as usize,
        ));
        self.prun
    }

    pub fn do_move_prun_conj(&mut self, t: &Tables, s: &SymData, cc: &CoordCube, m: i32) -> i32 {
        let m = s.sym_move[3][m as usize];
        self.flipc = t.flip_move[(cc.flipc >> 3) as usize * FLIP_MOVE_W
            + s.sym8_move[(m << 3 | cc.flipc & 7) as usize] as usize] as i32
            ^ (cc.flipc & 7);
        self.twistc = t.twist_move[(cc.twistc >> 3) as usize * TWIST_MOVE_W
            + s.sym8_move[(m << 3 | cc.twistc & 7) as usize] as usize] as i32
            ^ (cc.twistc & 7);
        get_pruning(
            &t.twist_flip_prun,
            ((self.twistc >> 3) << 11
                | t.flip_s2rf[(self.flipc ^ (self.twistc & 7)) as usize] as i32)
                as usize,
        )
    }
}
