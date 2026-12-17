//! Port of levigibson.fto3phase.Search: three-phase IDA* solver.
use super::coord::{tables, Tables};
use super::cubie::{FtoCubie, B, BL, BLP, BP, BR, BRP, D, DP, F, FP, L, LP, R, RP, U, UP};
use super::util::{from_alg, move_array_to_inverted_string};
use std::sync::OnceLock;

pub const G1_MOVESET: [i32; 16] = [R, RP, L, LP, B, BP, U, UP, D, DP, F, FP, BR, BRP, BL, BLP];
pub const G2_MOVESET: [i32; 10] = [R, RP, L, LP, B, BP, U, UP, D, DP];
pub const G3_MOVESET: [i32; 8] = [R, RP, L, LP, B, BP, D, DP];

const MIN_G1_CANDIDATES: usize = 500;

/// Search keeps no state between calls, so one value can be shared freely.
#[derive(Clone, Copy, Debug, Default)]
pub struct Search;

impl Search {
    pub fn new() -> Self {
        Self
    }

    /// solution(randomState): a scramble that takes a solved FTO to `random_state`.
    /// `None` only if the internal validation fails (Java throws).
    pub fn solution(&self, random_state: &FtoCubie) -> Option<String> {
        let t = tables();
        let g1_candidates = g1_iterate(t, random_state);
        let g1_and_g2 = g2_iterate(t, random_state, &g1_candidates);
        let g2_fto = random_state.apply_moves(&g1_and_g2);
        let g3 = g3_iterate(t, &g2_fto);
        let mut full = g1_and_g2;
        full.extend_from_slice(&g3);
        let s = move_array_to_inverted_string(&full);
        validate_solution(&s, random_state).then_some(s)
    }
}

pub fn validate_solution(moves: &str, random_state: &FtoCubie) -> bool {
    from_alg(moves).is_some_and(|test| test == *random_state)
}

fn invalid_moves() -> &'static [i32; 8] {
    static INVALID: OnceLock<[i32; 8]> = OnceLock::new();
    INVALID.get_or_init(|| {
        let mut invalid = [0i32; 8];
        for a1 in 0..8 {
            invalid[a1 as usize] = 1 << a1;
            for a2 in 0..a1 {
                let mut f1 = FtoCubie::new();
                f1.turn(a1 * 2);
                f1.turn(a2 * 2);
                let mut f2 = FtoCubie::new();
                f2.turn(a2 * 2);
                f2.turn(a1 * 2);
                if f1 == f2 {
                    invalid[a1 as usize] |= 1 << a2;
                }
            }
        }
        invalid
    })
}

#[inline]
fn is_valid_move(invalid: &[i32; 8], last_move: i32, mv: i32) -> bool {
    ((invalid[(last_move / 2) as usize] >> (mv / 2)) & 1) != 1
}

fn g1_iterate(t: &Tables, cubie: &FtoCubie) -> Vec<Vec<i32>> {
    let mut candidates = Vec::new();
    let mut moves = Vec::new();
    let edge = cubie.g1_pack_edges();
    let tri = cubie.g1_pack_triangles();
    let invalid = invalid_moves();
    for depth in 0..i32::MAX {
        g1_search(t, invalid, depth, edge, tri, &mut candidates, &mut moves);
        if candidates.len() >= MIN_G1_CANDIDATES {
            break;
        }
    }
    candidates
}

fn g1_search(
    t: &Tables,
    invalid: &[i32; 8],
    depth: i32,
    edge: i32,
    tri: i32,
    candidates: &mut Vec<Vec<i32>>,
    moves: &mut Vec<i32>,
) {
    let prun = t.g1_prun(edge, tri);
    if depth < prun {
        return;
    }
    if prun == 0 && depth == 0 {
        candidates.push(moves.clone());
        return;
    }
    if depth <= 0 {
        return;
    }
    for mv in G1_MOVESET {
        if let Some(&last) = moves.last() {
            if !is_valid_move(invalid, last, mv) {
                continue;
            }
        }
        moves.push(mv);
        g1_search(
            t,
            invalid,
            depth - 1,
            t.g1_edge_moves.get(edge, mv),
            t.g1_triangle_moves.get(tri, mv),
            candidates,
            moves,
        );
        moves.pop();
    }
}

fn g2_iterate(t: &Tables, cubie: &FtoCubie, candidates: &[Vec<i32>]) -> Vec<i32> {
    let states: Vec<[i32; 6]> = candidates
        .iter()
        .map(|c| {
            let f = cubie.apply_moves(c);
            [
                f.g2_pack_edges(),
                f.g2_pack_triangles(),
                f.g2_pack_triples(0),
                f.g2_pack_triples(1),
                f.g2_pack_triples(2),
                f.g2_pack_triples(3),
            ]
        })
        .collect();
    let invalid = invalid_moves();
    let mut moves = Vec::new();
    for depth in 0..i32::MAX {
        for (c, s) in states.iter().enumerate() {
            let search_depth = depth - candidates[c].len() as i32;
            if search_depth < 0 {
                continue;
            }
            // Java seeds g2Search with an empty move deque and maxl = 0, so
            // the first G2 move is never checked against the last G1 move.
            if g2_search(t, invalid, search_depth, *s, &mut moves) {
                let mut sol = candidates[c].clone();
                sol.extend_from_slice(&moves);
                return sol;
            }
        }
    }
    panic!("Could not find Phase 2 solution");
}

/// Leaves the solution in `moves` when it returns true.
fn g2_search(
    t: &Tables,
    invalid: &[i32; 8],
    depth: i32,
    s: [i32; 6],
    moves: &mut Vec<i32>,
) -> bool {
    let [edge, tri, tp0, tp1, tp2, tp3] = s;
    let triple_prun = t.g2_prun_triple(tp0, tp1, tp2, tp3);
    if depth < triple_prun {
        return false;
    }
    let txe_prun = t.g2_prun_txe(edge, tri);
    if depth < txe_prun {
        return false;
    }
    if triple_prun == 0 && txe_prun == 0 {
        return true;
    }
    if depth == 0 {
        return false;
    }
    for mv in G2_MOVESET {
        if let Some(&last) = moves.last() {
            if !is_valid_move(invalid, last, mv) {
                continue;
            }
        }
        moves.push(mv);
        let next = [
            t.g2_edge_moves.get(edge, mv),
            t.g2_triangle_moves.get(tri, mv),
            t.g2_triple_moves.get(tp0, mv),
            t.g2_triple_moves.get(tp1, mv),
            t.g2_triple_moves.get(tp2, mv),
            t.g2_triple_moves.get(tp3, mv),
        ];
        if g2_search(t, invalid, depth - 1, next, moves) {
            return true;
        }
        moves.pop();
    }
    false
}

fn g3_iterate(t: &Tables, cubie: &FtoCubie) -> Vec<i32> {
    let edges = cubie.g3_pack_edges();
    let corners = cubie.g3_pack_corners();
    let invalid = invalid_moves();
    let mut moves = Vec::new();
    for depth in 0..i32::MAX {
        if g3_search(t, invalid, depth, edges, corners, &mut moves) {
            return moves;
        }
    }
    panic!("Could not find Phase 3 solution");
}

fn g3_search(
    t: &Tables,
    invalid: &[i32; 8],
    depth: i32,
    edges: i32,
    corners: i32,
    moves: &mut Vec<i32>,
) -> bool {
    if depth < t.g3_prun_corners(corners) {
        return false;
    }
    if corners == t.solved_g3_corners && edges == t.solved_g3_edges {
        return true;
    }
    if depth == 0 {
        return false;
    }
    for mv in G3_MOVESET {
        if let Some(&last) = moves.last() {
            if !is_valid_move(invalid, last, mv) {
                continue;
            }
        }
        moves.push(mv);
        if g3_search(
            t,
            invalid,
            depth - 1,
            t.g3_edge_moves.get(edges, mv),
            t.g3_corner_moves.get(corners, mv),
            moves,
        ) {
            return true;
        }
        moves.pop();
    }
    false
}
