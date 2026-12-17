//! Port of puzzle/SkewbSolver.java: center permutation x free-corner
//! permutation, plus corner twist, solved by IDA* in Jaap's notation with a
//! randomised move order, then converted to WCA fixed corner notation (FCN).
//!
//! The move-order `Random` is created fresh per solve call. Upstream uses an
//! unseeded `new Random()`; deterministic mode uses `new Random(0x7e57)` as in
//! `harness/patches/03-skewb-seeded-solver-rng.patch` (PROGRESS.md A8).
use crate::{
    rng::{JavaRandom, JdkRandom},
    scrambles::Error,
};
use std::sync::OnceLock;

pub const N_MOVES: usize = 4;
/// `fact[x] = x!/2`.
const FACT: [i32; 7] = [1, 1, 1, 3, 12, 60, 360];
/// 3^7; the orientation of the last corner is implicit.
pub const TWIST_ORIENTATIONS: usize = 2187;
pub const FREE_CORNER_PERM: usize = FACT[4] as usize;
pub const CENTER_PERM: usize = FACT[6] as usize;
pub const SKEWB_PERMUTATIONS: usize = FREE_CORNER_PERM * CENTER_PERM;
pub const MAX_SOLUTION_LENGTH: usize = 12;
/// Seed of the solver's move-order RNG in deterministic mode.
pub const DETERMINISTIC_SOLVER_SEED: i64 = 0x7e57;

const CORNER_PERM_MV: [[u8; 4]; 12] = [
    [6, 5, 10, 1],
    [9, 7, 4, 2],
    [3, 11, 8, 0],
    [10, 1, 6, 5],
    [0, 8, 11, 3],
    [7, 9, 2, 4],
    [4, 2, 9, 7],
    [11, 3, 0, 8],
    [1, 10, 5, 6],
    [8, 0, 3, 11],
    [2, 4, 7, 9],
    [5, 6, 1, 10],
];
const ORI: [i32; 12] = [0, 1, 2, 0, 2, 1, 1, 2, 0, 2, 1, 0];

fn getpermmv(idx: usize, mv: usize) -> usize {
    let mut centerindex = (idx / FREE_CORNER_PERM) as i32;
    let cornerindex = idx % FREE_CORNER_PERM;
    let mut val: i32 = 0x543210;
    let mut parity = 0;
    let mut centerperm = [0i32; 6];
    for i in 0..5 {
        let p = FACT[5 - i];
        let mut v = centerindex / p;
        centerindex -= v * p;
        parity ^= v;
        v <<= 2;
        centerperm[i] = (val >> v) & 0xf;
        let m = (1i32 << v) - 1;
        val = (val & m) + ((val >> 4) & !m);
    }
    if parity & 1 == 0 {
        centerperm[5] = val;
    } else {
        centerperm[5] = centerperm[4];
        centerperm[4] = val;
    }
    let cycle = |c: &mut [i32; 6], a: usize, b: usize, d: usize| {
        let t = c[a];
        c[a] = c[b];
        c[b] = c[d];
        c[d] = t;
    };
    match mv {
        0 => cycle(&mut centerperm, 0, 1, 3),
        1 => cycle(&mut centerperm, 0, 4, 2),
        2 => cycle(&mut centerperm, 1, 2, 5),
        3 => cycle(&mut centerperm, 3, 5, 4),
        _ => {}
    }
    pack_center_perm(&centerperm) * FREE_CORNER_PERM + CORNER_PERM_MV[cornerindex][mv] as usize
}

fn gettwstmv(mut idx: usize, mv: usize) -> usize {
    let mut fixedtwst = [0i32; 4];
    let mut twst = [0i32; 4];
    for f in fixedtwst.iter_mut() {
        *f = (idx % 3) as i32;
        idx /= 3;
    }
    for t in twst.iter_mut().take(3) {
        *t = (idx % 3) as i32;
        idx /= 3;
    }
    twst[3] = (6 - twst[0] - twst[1] - twst[2]) % 3;
    fixedtwst[mv] = (fixedtwst[mv] + 1) % 3;
    let (a, b, c) = match mv {
        0 => (0, 2, 1),
        1 => (0, 1, 3),
        2 => (0, 3, 2),
        3 => (1, 2, 3),
        _ => unreachable!(),
    };
    // t = twst[a]; twst[a] = twst[b] + 2; twst[b] = twst[c] + 2; twst[c] = t + 2;
    let t = twst[a];
    twst[a] = twst[b] + 2;
    twst[b] = twst[c] + 2;
    twst[c] = t + 2;
    pack_corner_orient(&twst, &fixedtwst)
}

/// packCenterPerm: index of an even permutation of 6 centers (0..360).
pub fn pack_center_perm(centers: &[i32; 6]) -> usize {
    let mut idx: i32 = 0;
    let mut val: i32 = 0x543210;
    for (i, &c) in centers.iter().take(4).enumerate() {
        let v = (c << 2) as u32;
        idx = (6 - i as i32) * idx + ((val >> v) & 0xf);
        val = val.wrapping_sub(0x111110i32.wrapping_shl(v));
    }
    idx as usize
}

/// packCornerPerm: index of an even permutation of 4 free corners (0..12).
pub fn pack_corner_perm(free_corners: &[i32; 4]) -> usize {
    let mut idx: i32 = 0;
    let mut val: i32 = 0x3210;
    for (i, &c) in free_corners.iter().take(2).enumerate() {
        let v = (c << 2) as u32;
        idx = (4 - i as i32) * idx + ((val >> v) & 0xf);
        val = val.wrapping_sub(0x1110i32.wrapping_shl(v));
    }
    idx as usize
}

/// packCornerOrient: 3 free-corner twists (the 4th is implicit) and 4
/// fixed-corner twists (0..2187).
pub fn pack_corner_orient(free_corners: &[i32; 4], fixed_corners: &[i32; 4]) -> usize {
    let mut idx: i32 = 0;
    for i in (0..3).rev() {
        idx = idx * 3 + free_corners[i] % 3;
    }
    for i in (0..4).rev() {
        idx = idx * 3 + fixed_corners[i];
    }
    idx as usize
}

/// Immutable Java init() tables, built once on first solver use.
pub struct Tables {
    pub permmv: Vec<[u16; N_MOVES]>,
    pub twstmv: Vec<[u16; N_MOVES]>,
    pub permprun: Vec<i8>,
    pub twstprun: Vec<i8>,
}
// Mirrors Java's index loops; `m` indexes rows chosen by `q`.
#[allow(clippy::needless_range_loop)]
fn bfs(mv: &[[u16; N_MOVES]]) -> Vec<i8> {
    let mut prun = vec![-1i8; mv.len()];
    prun[0] = 0;
    for l in 0..6i8 {
        for p in 0..mv.len() {
            if prun[p] == l {
                for m in 0..N_MOVES {
                    let mut q = p;
                    for _ in 0..2 {
                        q = mv[q][m] as usize;
                        if prun[q] == -1 {
                            prun[q] = l + 1;
                        }
                    }
                }
            }
        }
    }
    prun
}
pub fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let permmv: Vec<[u16; N_MOVES]> = (0..SKEWB_PERMUTATIONS)
            .map(|i| std::array::from_fn(|j| getpermmv(i, j) as u16))
            .collect();
        let twstmv: Vec<[u16; N_MOVES]> = (0..TWIST_ORIENTATIONS)
            .map(|i| std::array::from_fn(|j| gettwstmv(i, j) as u16))
            .collect();
        let permprun = bfs(&permmv);
        let twstprun = bfs(&twstmv);
        Tables {
            permmv,
            twstmv,
            permprun,
            twstprun,
        }
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SkewbSolverState {
    pub perm: usize,
    pub twst: usize,
}
impl SkewbSolverState {
    pub fn is_solvable(&self) -> bool {
        let twst = self.twst;
        ORI[self.perm % 12] == ((twst + twst / 3 + twst / 9 + twst / 27) % 3) as i32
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
pub struct SkewbSolver;
impl SkewbSolver {
    pub fn new() -> Self {
        Self
    }
    pub fn random_state(&self, r: &mut dyn JavaRandom) -> SkewbSolverState {
        let perm = r.next_int_bound(SKEWB_PERMUTATIONS as i32) as usize;
        loop {
            let state = SkewbSolverState {
                perm,
                twst: r.next_int_bound(TWIST_ORIENTATIONS as i32) as usize,
            };
            if state.is_solvable() {
                return state;
            }
        }
    }
    /// A shortest solution of at most `length` moves, in FCN.
    pub fn solve_in(
        &self,
        state: SkewbSolverState,
        length: i32,
        deterministic: bool,
    ) -> Result<Option<String>, Error> {
        self.solve(state, length, false, false, deterministic)
    }
    /// A generator (inverted solution) of exactly `length` moves, in FCN.
    pub fn generate_exactly(
        &self,
        state: SkewbSolverState,
        length: i32,
        deterministic: bool,
    ) -> Result<Option<String>, Error> {
        self.solve(state, length, true, true, deterministic)
    }
    fn solve(
        &self,
        state: SkewbSolverState,
        desired: i32,
        exact: bool,
        inverse: bool,
        deterministic: bool,
    ) -> Result<Option<String>, Error> {
        if state.perm >= SKEWB_PERMUTATIONS || state.twst >= TWIST_ORIENTATIONS {
            return Err(Error::Invariant("invalid skewb coordinate".into()));
        }
        // Java's solution array has 12 entries; an exact search past it would
        // throw. Every state solves within 11 moves, so a larger upper bound
        // for a non-exact search changes nothing.
        if exact && desired > MAX_SOLUTION_LENGTH as i32 {
            return Err(Error::Invariant(
                "skewb search length must be at most 12".into(),
            ));
        }
        let mut r = move_order_random(deterministic);
        let mut search = Search {
            tables: tables(),
            sol: [0; MAX_SOLUTION_LENGTH],
            r: &mut r,
        };
        let mut solution_length = -1;
        let mut length = if exact { desired } else { 0 };
        while length <= desired {
            solution_length = search.search(0, state.perm, state.twst, length, -1);
            if solution_length != -1 {
                break;
            }
            length += 1;
        }
        if solution_length == -1 {
            return Ok(None);
        }
        if solution_length == 0 {
            return Ok(Some(String::new()));
        }
        let fcn = get_solution(&search.sol, solution_length as usize);
        if !inverse {
            return Ok(Some(fcn));
        }
        // Skewb moves are only ever 120 or -120 degrees.
        let scramble: Vec<String> = fcn
            .split(' ')
            .rev()
            .map(|m| match m.strip_suffix('\'') {
                Some(base) => base.to_string(),
                None => format!("{m}'"),
            })
            .collect();
        Ok(Some(scramble.join(" ")))
    }
}

/// getSolution: Jaap's notation rotated by z2, with F replaced by B via
/// [F' B] (which cycles the names of the other three moves).
fn get_solution(sol: &[i32; MAX_SOLUTION_LENGTH], solution_length: usize) -> String {
    let mut move2str = ["L", "R", "B", "U"];
    let mut parts = Vec::with_capacity(solution_length);
    for &s in &sol[..solution_length] {
        let axis = (s >> 1) as usize;
        let pow = s & 1;
        if axis == 2 {
            for _ in 0..=pow {
                let temp = move2str[0];
                move2str[0] = move2str[1];
                move2str[1] = move2str[3];
                move2str[3] = temp;
            }
        }
        parts.push(if pow == 1 {
            format!("{}'", move2str[axis])
        } else {
            move2str[axis].to_string()
        });
    }
    parts.join(" ")
}

struct Search<'a> {
    tables: &'static Tables,
    sol: [i32; MAX_SOLUTION_LENGTH],
    r: &'a mut JdkRandom,
}
impl Search<'_> {
    fn search(&mut self, depth: i32, perm: usize, twst: usize, maxl: i32, lm: i32) -> i32 {
        if maxl == 0 {
            return if perm == 0 && twst == 0 { depth } else { -1 };
        }
        let t = self.tables;
        if t.permprun[perm] as i32 > maxl || t.twstprun[twst] as i32 > maxl {
            return -1;
        }
        let random_offset = self.r.next_int_bound(N_MOVES as i32);
        for m in 0..N_MOVES as i32 {
            let random_move = (m + random_offset) % N_MOVES as i32;
            if random_move != lm {
                let mut p = perm;
                let mut s = twst;
                for a in 0..2 {
                    p = t.permmv[p][random_move as usize] as usize;
                    s = t.twstmv[s][random_move as usize] as usize;
                    let result = self.search(depth + 1, p, s, maxl - 1, random_move);
                    if result != -1 {
                        self.sol[depth as usize] = random_move * 2 + a;
                        return result;
                    }
                }
            }
        }
        -1
    }
}
