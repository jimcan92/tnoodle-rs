//! Port of puzzle/TwoByTwoSolver.java: seven movable corners, BLD fixed.
use crate::{rng::JavaRandom, scrambles::Error};
use std::sync::OnceLock;

pub const N_PERM: usize = 5040;
pub const N_ORIENT: usize = 729;
pub const N_MOVES: usize = 9;
pub const MAX_LENGTH: usize = 20;
pub const MOVE_TO_STRING: [&str; 9] = ["U", "U2", "U'", "R", "R2", "R'", "F", "F2", "F'"];
const INVERSE_MOVE_TO_STRING: [&str; 9] = ["U'", "U2", "U", "R'", "R2", "R", "F'", "F2", "F"];
const FACT: [usize; 7] = [1, 1, 2, 6, 24, 120, 720];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TwoByTwoState {
    pub permutation: usize,
    pub orientation: usize,
}

/// Java packPerm, retaining its 32-bit wrapping nibble arithmetic.
pub fn pack_perm(cubies: &[u8; 7]) -> usize {
    let mut idx = 0;
    let mut val = 0x6543210u32;
    for (i, &cubie) in cubies.iter().take(6).enumerate() {
        let v = (cubie & 7) as u32 * 4;
        idx = (7 - i) * idx + ((val >> v) & 7) as usize;
        val = val.wrapping_sub(0x1111110u32.wrapping_shl(v));
    }
    idx
}
pub fn unpack_perm(mut perm: usize) -> [u8; 7] {
    assert!(perm < N_PERM);
    let mut cubies = [0; 7];
    let mut val = 0x6543210u32;
    for i in 0..6 {
        let p = FACT[6 - i];
        let v = (perm / p) * 4;
        perm %= p;
        cubies[i] = ((val >> v) & 7) as u8;
        let m = (1u32 << v) - 1;
        val = (val & m) + ((val >> 4) & !m);
    }
    cubies[6] = val as u8;
    cubies
}
pub fn pack_orient(cubies: &[u8; 7]) -> usize {
    cubies
        .iter()
        .take(6)
        .fold(0, |ori, c| 3 * ori + (c >> 3) as usize)
}
pub fn unpack_orient(mut ori: usize) -> [u8; 7] {
    assert!(ori < N_ORIENT);
    let mut cubies = [0; 7];
    let mut sum = 0;
    for i in (0..6).rev() {
        cubies[i] = ((ori % 3) << 3) as u8;
        sum += ori % 3;
        ori /= 3;
    }
    cubies[6] = (((42424242 - sum) % 3) << 3) as u8;
    cubies
}
fn move_cubies(c: &mut [u8; 7], m: usize) {
    let [a, b, d, e] = match m / 3 {
        0 => [1, 3, 2, 0],
        1 => [0, 2, 6, 4],
        2 => [1, 0, 4, 5],
        _ => unreachable!(),
    };
    for _ in 0..m % 3 + 1 {
        let temp = c[e];
        if m / 3 == 0 {
            c[e] = c[d];
            c[d] = c[b];
            c[b] = c[a];
            c[a] = temp;
        } else {
            c[e] = (c[d] + 8) % 24;
            c[d] = (c[b] + 16) % 24;
            c[b] = (c[a] + 8) % 24;
            c[a] = (temp + 16) % 24;
        }
    }
}

/// Immutable Java initMoves/initPrun tables, built once on first solver use.
pub struct Tables {
    pub move_perm: Vec<[u16; N_MOVES]>,
    pub move_orient: Vec<[u16; N_MOVES]>,
    pub prun_perm: Vec<i8>,
    pub prun_orient: Vec<i8>,
}
pub fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let moves = |count, unpack: fn(usize) -> [u8; 7], pack: fn(&[u8; 7]) -> usize| {
            (0..count)
                .map(|coordinate| {
                    let original = unpack(coordinate);
                    std::array::from_fn(|m| {
                        let mut c = original;
                        move_cubies(&mut c, m);
                        pack(&c) as u16
                    })
                })
                .collect::<Vec<_>>()
        };
        let move_perm = moves(N_PERM, unpack_perm, pack_perm);
        let move_orient = moves(N_ORIENT, unpack_orient, pack_orient);
        let prun_perm = pruning(&move_perm);
        let prun_orient = pruning(&move_orient);
        Tables {
            move_perm,
            move_orient,
            prun_perm,
            prun_orient,
        }
    })
}
fn pruning(moves: &[[u16; N_MOVES]]) -> Vec<i8> {
    let mut prun = vec![-1; moves.len()];
    prun[0] = 0;
    let mut done = 1;
    let mut length = 0;
    while done < moves.len() {
        for state in 0..moves.len() {
            if prun[state] != length {
                continue;
            }
            for &next in &moves[state] {
                if prun[next as usize] == -1 {
                    prun[next as usize] = length + 1;
                    done += 1;
                }
            }
        }
        length += 1;
    }
    prun
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TwoByTwoSolver;
impl TwoByTwoSolver {
    pub fn new() -> Self {
        Self
    }
    pub fn random_state(&self, r: &mut dyn JavaRandom) -> TwoByTwoState {
        TwoByTwoState {
            permutation: r.next_int_bound(N_PERM as i32) as usize,
            orientation: r.next_int_bound(N_ORIENT as i32) as usize,
        }
    }
    pub fn solve_in(&self, state: TwoByTwoState, length: i32) -> Result<Option<String>, Error> {
        self.solve(state, length, false, false)
    }
    pub fn generate_exactly(
        &self,
        state: TwoByTwoState,
        length: i32,
    ) -> Result<Option<String>, Error> {
        self.solve(state, length, true, true)
    }
    fn solve(
        &self,
        state: TwoByTwoState,
        desired: i32,
        exact: bool,
        inverse: bool,
    ) -> Result<Option<String>, Error> {
        if state.permutation >= N_PERM || state.orientation >= N_ORIENT {
            return Err(Error::Invariant("invalid 2x2 coordinate".into()));
        }
        if desired < 0 {
            return Ok(None);
        }
        // Java's computeCost indexes solution[length], so MAX_LENGTH itself
        // is out of bounds in the original. Reject it before searching.
        if exact && desired as usize >= MAX_LENGTH {
            return Err(Error::Invariant(
                "2x2 search length must be less than 20".into(),
            ));
        }
        // All valid coordinates have solutions within 11 moves. A larger
        // upper bound must still accept short solutions, just as Java does.
        let desired = desired.min(MAX_LENGTH as i32 - 1);
        let mut search = Search {
            tables: tables(),
            solution: [0; MAX_LENGTH],
            best: [0; MAX_LENGTH],
            best_cost: 42424242,
        };
        for length in (if exact { desired as usize } else { 0 })..=desired as usize {
            search.best_cost = 42424242;
            if search.search(state.permutation, state.orientation, 0, length, 42) {
                let result = if inverse {
                    search.best[..length]
                        .iter()
                        .rev()
                        .map(|&m| INVERSE_MOVE_TO_STRING[m])
                        .collect::<Vec<_>>()
                } else {
                    search.best[..length]
                        .iter()
                        .map(|&m| MOVE_TO_STRING[m])
                        .collect()
                };
                return Ok(Some(result.join(" ")));
            }
        }
        Ok(None)
    }
}
struct Search {
    tables: &'static Tables,
    solution: [usize; MAX_LENGTH],
    best: [usize; MAX_LENGTH],
    best_cost: i32,
}
impl Search {
    fn search(
        &mut self,
        perm: usize,
        orient: usize,
        depth: usize,
        length: usize,
        last: usize,
    ) -> bool {
        if length == 0 {
            if perm != 0 || orient != 0 {
                return false;
            }
            // Deliberately include the unused zero at depth, as Java does.
            let cost = compute_cost(&self.solution, depth as i32, 0, 0);
            if cost < self.best_cost {
                self.best[..depth].copy_from_slice(&self.solution[..depth]);
                self.best_cost = cost;
            }
            return true;
        }
        if self.tables.prun_perm[perm] as usize > length
            || self.tables.prun_orient[orient] as usize > length
        {
            return false;
        }
        let mut found = false;
        for m in 0..N_MOVES {
            if m / 3 == last / 3 {
                continue;
            }
            self.solution[depth] = m;
            // Do not short-circuit: Java visits every solution to minimize cost.
            found |= self.search(
                self.tables.move_perm[perm][m] as usize,
                self.tables.move_orient[orient][m] as usize,
                depth + 1,
                length - 1,
                m,
            );
        }
        found
    }
}
fn compute_cost(solution: &[usize], index: i32, cost: i32, grip: i32) -> i32 {
    if index < 0 {
        return cost;
    }
    let next = |extra, g| compute_cost(solution, index - 1, cost + extra, g);
    match solution[index as usize] {
        0 => next(7, grip),
        1 => next(10, grip),
        2 => match grip {
            0 => next(8, 0),
            -1 => next(28, 0).min(next(20, grip)),
            _ => next(28, 0),
        },
        3 => {
            if grip > -1 {
                next(6, grip - 1)
            } else {
                next(26, -1)
            }
        }
        4 => {
            if grip != 0 {
                next(10, -grip)
            } else {
                next(30, -1).min(next(30, 1))
            }
        }
        5 => {
            if grip < 1 {
                next(6, grip + 1)
            } else {
                next(26, 1)
            }
        }
        6 => {
            if grip != 0 {
                next(19, grip)
            } else {
                next(39, -1).min(next(39, 1))
            }
        }
        7 => {
            if grip == -1 {
                next(30, -1)
            } else {
                next(50, -1)
            }
        }
        8 => {
            if grip == -1 {
                next(10, -1)
            } else {
                next(30, -1)
            }
        }
        _ => unreachable!(),
    }
}
