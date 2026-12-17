//! Port of puzzle/PyraminxSolver.java: 6 edges (perm + orientation), 4 fixed
//! corners (orientation) and 4 tips, solved by IDA* with a randomised move
//! order.
//!
//! The move-order `Random` is created fresh per solve call. Upstream uses an
//! unseeded `new Random()`; deterministic mode uses `new Random(0x7e57)` as in
//! `harness/patches/02-pyraminx-seeded-solver-rng.patch` (PROGRESS.md A8).
use crate::{
    rng::{JavaRandom, JdkRandom},
    scrambles::Error,
};
use std::sync::OnceLock;

pub const N_EDGE_PERM: usize = 720;
pub const N_EDGE_ORIENT: usize = 32;
pub const N_CORNER_ORIENT: usize = 81;
pub const N_ORIENT: usize = N_EDGE_ORIENT * N_CORNER_ORIENT;
pub const N_TIPS: usize = 81;
pub const N_MOVES: usize = 8;
pub const MAX_LENGTH: usize = 20;
/// Seed of the solver's move-order RNG in deterministic mode.
pub const DETERMINISTIC_SOLVER_SEED: i64 = 0x7e57;
pub const MOVE_TO_STRING: [&str; 8] = ["U", "U'", "L", "L'", "R", "R'", "B", "B'"];
const INVERSE_MOVE_TO_STRING: [&str; 8] = ["U'", "U", "L'", "L", "R'", "R", "B'", "B"];
const TIP_TO_STRING: [&str; 8] = ["u", "u'", "l", "l'", "r", "r'", "b", "b'"];
const INVERSE_TIP_TO_STRING: [&str; 8] = ["u'", "u", "l'", "l", "r'", "r", "b'", "b"];
const FACT: [usize; 7] = [1, 1, 2, 6, 24, 120, 720];

/// Edges are `ori << 3 | perm`.
pub fn pack_edge_perm(edges: &[i32; 6]) -> usize {
    let mut idx = 0usize;
    let mut val = 0x543210u32;
    for (i, &edge) in edges.iter().take(5).enumerate() {
        let v = ((edge & 7) as u32) << 2;
        idx = (6 - i) * idx + ((val >> v) & 7) as usize;
        val = val.wrapping_sub(0x111110u32.wrapping_shl(v));
    }
    idx
}
pub fn unpack_edge_perm(mut perm: usize, edges: &mut [i32; 6]) {
    let mut val = 0x543210u32;
    for (i, edge) in edges.iter_mut().take(5).enumerate() {
        let p = FACT[5 - i];
        let v = (perm / p) as u32;
        perm -= v as usize * p;
        let v = v << 2;
        *edge = ((val >> v) & 7) as i32;
        let m = (1u32 << v) - 1;
        val = (val & m) + ((val >> 4) & !m);
    }
    edges[5] = val as i32;
}
pub fn pack_edge_orient(edges: &[i32; 6]) -> usize {
    edges
        .iter()
        .take(5)
        .fold(0, |ori, &e| 2 * ori + (e >> 3) as usize)
}
pub fn unpack_edge_orient(mut ori: usize, edges: &mut [i32; 6]) {
    let mut sum = 0;
    for i in (0..5).rev() {
        edges[i] = ((ori & 1) << 3) as i32;
        sum ^= ori & 1;
        ori >>= 1;
    }
    edges[5] = (sum << 3) as i32;
}
pub fn pack_corner_orient(corners: &[i32; 4]) -> usize {
    corners.iter().fold(0, |ori, &c| 3 * ori + c as usize)
}
pub fn unpack_corner_orient(mut ori: usize, corners: &mut [i32; 4]) {
    for i in (0..4).rev() {
        corners[i] = (ori % 3) as i32;
        ori /= 3;
    }
}
fn cycle_and_orient(edges: &mut [i32; 6], a: usize, b: usize, c: usize, times: usize) {
    for _ in 0..times {
        let temp = edges[c];
        edges[c] = (edges[b] + 8) % 16;
        edges[b] = (edges[a] + 8) % 16;
        edges[a] = temp;
    }
}
fn move_edges(edges: &mut [i32; 6], m: usize) {
    let times = m % 2 + 1;
    let (a, b, c) = match m / 2 {
        0 => (5, 3, 1),
        1 => (2, 1, 0),
        2 => (0, 3, 4),
        3 => (2, 4, 5),
        _ => unreachable!(),
    };
    cycle_and_orient(edges, a, b, c, times);
}
fn move_corners(corners: &mut [i32; 4], m: usize) {
    let face = m / 2;
    corners[face] = (corners[face] + (m % 2) as i32 + 1) % 3;
}

/// Immutable Java initMoves/initPrun tables, built once on first solver use.
pub struct Tables {
    pub move_edge_perm: Vec<[u16; N_MOVES]>,
    pub move_edge_orient: Vec<[u16; N_MOVES]>,
    pub move_corner_orient: Vec<[u16; N_MOVES]>,
    pub prun_perm: Vec<i8>,
    pub prun_orient: Vec<i8>,
}
pub fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut edges1 = [0i32; 6];
        let move_edge_perm: Vec<[u16; N_MOVES]> = (0..N_EDGE_PERM)
            .map(|perm| {
                unpack_edge_perm(perm, &mut edges1);
                std::array::from_fn(|m| {
                    let mut edges2 = edges1;
                    move_edges(&mut edges2, m);
                    pack_edge_perm(&edges2) as u16
                })
            })
            .collect();
        let move_edge_orient: Vec<[u16; N_MOVES]> = (0..N_EDGE_ORIENT)
            .map(|orient| {
                unpack_edge_orient(orient, &mut edges1);
                std::array::from_fn(|m| {
                    let mut edges2 = edges1;
                    move_edges(&mut edges2, m);
                    pack_edge_orient(&edges2) as u16
                })
            })
            .collect();
        let mut corners1 = [0i32; 4];
        let move_corner_orient: Vec<[u16; N_MOVES]> = (0..N_CORNER_ORIENT)
            .map(|orient| {
                unpack_corner_orient(orient, &mut corners1);
                std::array::from_fn(|m| {
                    let mut corners2 = corners1;
                    move_corners(&mut corners2, m);
                    pack_corner_orient(&corners2) as u16
                })
            })
            .collect();

        // Only half of the permutations are reachable (parity).
        let mut prun_perm = vec![-1i8; N_EDGE_PERM];
        prun_perm[0] = 0;
        let mut done = 1;
        let mut length = 0;
        while done < N_EDGE_PERM / 2 {
            for perm in 0..N_EDGE_PERM {
                if prun_perm[perm] == length {
                    for &next in &move_edge_perm[perm] {
                        if prun_perm[next as usize] == -1 {
                            prun_perm[next as usize] = length + 1;
                            done += 1;
                        }
                    }
                }
            }
            length += 1;
        }

        let mut prun_orient = vec![-1i8; N_ORIENT];
        prun_orient[0] = 0;
        let mut done = 1;
        let mut length = 0;
        while done < N_ORIENT {
            for orient in 0..N_ORIENT {
                if prun_orient[orient] == length {
                    for m in 0..N_MOVES {
                        let edge = move_edge_orient[orient % N_EDGE_ORIENT][m] as usize;
                        let corner = move_corner_orient[orient / N_EDGE_ORIENT][m] as usize;
                        let next = corner * N_EDGE_ORIENT + edge;
                        if prun_orient[next] == -1 {
                            prun_orient[next] = length + 1;
                            done += 1;
                        }
                    }
                }
            }
            length += 1;
        }
        Tables {
            move_edge_perm,
            move_edge_orient,
            move_corner_orient,
            prun_perm,
            prun_orient,
        }
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PyraminxSolverState {
    pub edge_perm: usize,
    pub edge_orient: usize,
    pub corner_orient: usize,
    pub tips: usize,
}
impl PyraminxSolverState {
    pub fn unsolved_tips(&self) -> i32 {
        let mut n = 0;
        let mut tips = self.tips;
        while tips != 0 {
            if !tips.is_multiple_of(3) {
                n += 1;
            }
            tips /= 3;
        }
        n
    }
}

/// The move-order RNG of one solve call: `new Random(0x7e57)` in
/// deterministic mode, otherwise freshly entropy-seeded like `new Random()`.
fn move_order_random(deterministic: bool) -> JdkRandom {
    #[cfg(not(target_arch = "wasm32"))]
    if !deterministic {
        return JdkRandom::new(crate::rng::Sha1Prng::from_entropy().next_long());
    }
    // TODO(phase 13): host-supplied entropy on wasm32; until then normal mode
    // falls back to the deterministic seed there.
    let _ = deterministic;
    JdkRandom::new(DETERMINISTIC_SOLVER_SEED)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PyraminxSolver;
impl PyraminxSolver {
    pub fn new() -> Self {
        Self
    }
    pub fn random_state(&self, r: &mut dyn JavaRandom) -> PyraminxSolverState {
        let t = tables();
        let edge_perm = loop {
            let p = r.next_int_bound(N_EDGE_PERM as i32) as usize;
            if t.prun_perm[p] != -1 {
                break p;
            }
        };
        let edge_orient = r.next_int_bound(N_EDGE_ORIENT as i32) as usize;
        let corner_orient = r.next_int_bound(N_CORNER_ORIENT as i32) as usize;
        let tips = r.next_int_bound(N_TIPS as i32) as usize;
        PyraminxSolverState {
            edge_perm,
            edge_orient,
            corner_orient,
            tips,
        }
    }
    /// A solution of at most `length` turns (tips counted if `including_tips`).
    pub fn solve_in(
        &self,
        state: PyraminxSolverState,
        length: i32,
        including_tips: bool,
        deterministic: bool,
    ) -> Result<Option<String>, Error> {
        self.solve(state, length, false, false, including_tips, deterministic)
    }
    /// A generator of exactly `length` turns (tips counted if `including_tips`).
    pub fn generate_exactly(
        &self,
        state: PyraminxSolverState,
        length: i32,
        including_tips: bool,
        deterministic: bool,
    ) -> Result<Option<String>, Error> {
        self.solve(state, length, true, true, including_tips, deterministic)
    }
    fn solve(
        &self,
        state: PyraminxSolverState,
        desired: i32,
        exact: bool,
        inverse: bool,
        including_tips: bool,
        deterministic: bool,
    ) -> Result<Option<String>, Error> {
        if state.edge_perm >= N_EDGE_PERM
            || state.edge_orient >= N_EDGE_ORIENT
            || state.corner_orient >= N_CORNER_ORIENT
            || state.tips >= N_TIPS
        {
            return Err(Error::Invariant("invalid pyraminx coordinate".into()));
        }
        let mut r = move_order_random(deterministic);
        let mut desired = desired;
        if including_tips {
            desired -= state.unsolved_tips();
        }
        // Java's solution array has MAX_LENGTH entries; an exact search past
        // it would throw. Every valid state solves within 11 turns, so a
        // larger upper bound for a non-exact search changes nothing.
        if exact && desired > MAX_LENGTH as i32 {
            return Err(Error::Invariant(
                "pyraminx search length must be at most 20".into(),
            ));
        }
        let desired = desired.min(MAX_LENGTH as i32);
        let mut search = Search {
            tables: tables(),
            solution: [0; MAX_LENGTH],
            r: &mut r,
        };
        let mut length = if exact { desired } else { 0 };
        let mut found = false;
        while length <= desired {
            if search.search(
                state.edge_perm,
                state.edge_orient,
                state.corner_orient,
                0,
                length,
                42,
            ) {
                found = true;
                break;
            }
            length += 1;
        }
        if !found {
            return Ok(None);
        }
        let length = length as usize;
        let mut parts: Vec<&str> = if inverse {
            search.solution[..length]
                .iter()
                .rev()
                .map(|&m| INVERSE_MOVE_TO_STRING[m])
                .collect()
        } else {
            search.solution[..length]
                .iter()
                .map(|&m| MOVE_TO_STRING[m])
                .collect()
        };
        let mut tips = [0i32; 4];
        unpack_corner_orient(state.tips, &mut tips);
        for (tip, &dir) in tips.iter().enumerate() {
            if dir > 0 {
                let i = tip * 2 + dir as usize - 1;
                parts.push(if inverse {
                    TIP_TO_STRING[i]
                } else {
                    INVERSE_TIP_TO_STRING[i]
                });
            }
        }
        Ok(Some(parts.join(" ")))
    }
}
struct Search<'a> {
    tables: &'static Tables,
    solution: [usize; MAX_LENGTH],
    r: &'a mut JdkRandom,
}
impl Search<'_> {
    fn search(
        &mut self,
        edge_perm: usize,
        edge_orient: usize,
        corner_orient: usize,
        depth: usize,
        length: i32,
        last: usize,
    ) -> bool {
        if length == 0 {
            return edge_perm == 0 && edge_orient == 0 && corner_orient == 0;
        }
        let t = self.tables;
        if t.prun_perm[edge_perm] as i32 > length
            || t.prun_orient[corner_orient * N_EDGE_ORIENT + edge_orient] as i32 > length
        {
            return false;
        }
        let offset = self.r.next_int_bound(N_MOVES as i32) as usize;
        for i in 0..N_MOVES {
            let m = (i + offset) % N_MOVES;
            if m / 2 == last / 2 {
                continue;
            }
            if self.search(
                t.move_edge_perm[edge_perm][m] as usize,
                t.move_edge_orient[edge_orient][m] as usize,
                t.move_corner_orient[corner_orient][m] as usize,
                depth + 1,
                length - 1,
                m,
            ) {
                self.solution[depth] = m;
                return true;
            }
        }
        false
    }
}
