//! Port of levigibson.fto3phase.FtoCoord: move and pruning tables for each
//! phase, built once (FtoCoord.init()).
use super::cubie::FtoCubie;
use super::search::{G1_MOVESET, G2_MOVESET, G3_MOVESET};
use super::util::{fact, n_cr, pow};
use std::sync::OnceLock;

pub const ALL_EDGES_SIZE: i32 = fact(12) / 2;
pub const ALL_CORNER_PERMUTATION_SIZE: i32 = fact(6) / 2;
pub const ALL_CORNER_ORIENTATION_SIZE: i32 = pow(2, 5);
pub const ALL_TRIANGLE_SIZE: i32 = n_cr(12, 3) * n_cr(9, 3) * n_cr(6, 3);
pub const G1_TRIANGLES_SIZE: i32 = n_cr(12, 3);
pub const G1_EDGES_SIZE: i32 = n_cr(12, 3) * 2;
pub const G2_TRIANGLES_SIZE: i32 = n_cr(9, 3) * n_cr(6, 3);
pub const G2_EDGES_SIZE: i32 = n_cr(9, 3) * n_cr(6, 3) * 2 * 2;
pub const G2_TRIPLE_CORNER_SIZE: i32 = n_cr(6, 3) * pow(2, 3);
pub const G2_TRIPLE_TRIANGLE_SIZE: i32 = n_cr(12, 3);
pub const G2_TRIPLE_SIZE: i32 = G2_TRIPLE_CORNER_SIZE * G2_TRIPLE_TRIANGLE_SIZE;
pub const G3_CORNERS_SIZE: i32 = (fact(6) / 2) * pow(2, 5);
pub const G3_EDGE_SIZE: i32 = pow(3, 4);

/// A Java int[size][width] move table, flattened.
pub struct MoveTable {
    data: Vec<i32>,
    width: usize,
}

impl MoveTable {
    fn build(
        size: i32,
        width: usize,
        moveset: &[i32],
        set: impl Fn(&mut FtoCubie, i32),
        pack: impl Fn(&FtoCubie) -> i32,
    ) -> Self {
        let mut data = vec![0i32; size as usize * width];
        let mut fto = FtoCubie::new();
        for idx in 0..size {
            set(&mut fto, idx);
            let row = &mut data[idx as usize * width..][..width];
            for &mv in moveset {
                row[mv as usize] = pack(&fto.turned(mv));
            }
        }
        Self { data, width }
    }
    #[inline]
    pub fn get(&self, idx: i32, mv: i32) -> i32 {
        self.data[idx as usize * self.width + mv as usize]
    }
    pub fn len(&self) -> usize {
        self.data.len() / self.width
    }
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

/// All FtoCoord tables.
pub struct Tables {
    pub g1_edge_moves: MoveTable,
    pub g1_triangle_moves: MoveTable,
    pub g2_triangle_moves: MoveTable,
    pub g2_edge_moves: MoveTable,
    pub g2_triple_moves: MoveTable,
    pub g3_edge_moves: MoveTable,
    pub g3_corner_moves: MoveTable,
    pub g1_prun: Vec<i8>,
    pub g2_triple_prun: Vec<i8>,
    pub g2_txe_prun: Vec<i8>,
    pub g3_corner_prun: Vec<i8>,
    pub solved_g3_edges: i32,
    pub solved_g3_corners: i32,
}

/// Build (once) and return the fto3phase tables.
pub fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(Tables::build)
}

/// Breadth-first fill of a pruning table from `frontier` (all at depth 0).
fn bfs(prun: &mut [i8], mut frontier: Vec<i32>, moveset: &[i32], turn: impl Fn(i32, i32) -> i32) {
    let mut depth = 0i32;
    let mut next = Vec::new();
    while !frontier.is_empty() {
        for &idx in &frontier {
            for &mv in moveset {
                let next_idx = turn(idx, mv);
                if prun[next_idx as usize] == -1 {
                    prun[next_idx as usize] = (depth + 1) as i8;
                    next.push(next_idx);
                }
            }
        }
        std::mem::swap(&mut frontier, &mut next);
        next.clear();
        depth += 1;
    }
}

impl Tables {
    fn build() -> Self {
        let g1_edge_moves = MoveTable::build(
            G1_EDGES_SIZE,
            16,
            &G1_MOVESET,
            FtoCubie::g1_set_edges,
            FtoCubie::g1_pack_edges,
        );
        let g1_triangle_moves = MoveTable::build(
            G1_TRIANGLES_SIZE,
            16,
            &G1_MOVESET,
            FtoCubie::g1_set_triangles,
            FtoCubie::g1_pack_triangles,
        );
        let g1_prun = {
            let mut prun = vec![-1i8; (G1_EDGES_SIZE * G1_TRIANGLES_SIZE) as usize];
            let solved = FtoCubie::new();
            let start = solved.g1_pack_edges() * G1_TRIANGLES_SIZE + solved.g1_pack_triangles();
            prun[start as usize] = 0;
            bfs(&mut prun, vec![start], &G1_MOVESET, |idx, mv| {
                let edge = g1_edge_moves.get(idx / G1_TRIANGLES_SIZE, mv);
                let tri = g1_triangle_moves.get(idx % G1_TRIANGLES_SIZE, mv);
                edge * G1_TRIANGLES_SIZE + tri
            });
            prun
        };

        let g2_triangle_moves = MoveTable::build(
            G2_TRIANGLES_SIZE,
            10,
            &G2_MOVESET,
            FtoCubie::g2_set_triangles,
            FtoCubie::g2_pack_triangles,
        );
        let g2_edge_moves = MoveTable::build(
            G2_EDGES_SIZE,
            10,
            &G2_MOVESET,
            FtoCubie::g2_set_edges,
            FtoCubie::g2_pack_edges,
        );
        let g2_triple_moves = MoveTable::build(
            G2_TRIPLE_SIZE,
            10,
            &G2_MOVESET,
            |f, idx| f.g2_set_triples(idx, 0),
            |f| f.g2_pack_triples(0),
        );
        let g2_txe_prun = {
            let mut prun = vec![-1i8; (G2_EDGES_SIZE * G2_TRIANGLES_SIZE) as usize];
            let solved = FtoCubie::new();
            let start = solved.g2_pack_edges() * G2_TRIANGLES_SIZE + solved.g2_pack_triangles();
            prun[start as usize] = 0;
            bfs(&mut prun, vec![start], &G2_MOVESET, |idx, mv| {
                let edge = g2_edge_moves.get(idx / G2_TRIANGLES_SIZE, mv);
                let tri = g2_triangle_moves.get(idx % G2_TRIANGLES_SIZE, mv);
                edge * G2_TRIANGLES_SIZE + tri
            });
            prun
        };
        let g2_triple_prun = {
            let frontier = triple_frontier(&g2_triple_moves);
            let mut prun = vec![-1i8; G2_TRIPLE_SIZE as usize];
            for &idx in &frontier {
                prun[idx as usize] = 0;
            }
            bfs(&mut prun, frontier, &G2_MOVESET, |idx, mv| {
                g2_triple_moves.get(idx, mv)
            });
            prun
        };

        let g3_edge_moves = MoveTable::build(
            G3_EDGE_SIZE,
            10,
            &G3_MOVESET,
            FtoCubie::g3_set_edges,
            FtoCubie::g3_pack_edges,
        );
        let g3_corner_moves = MoveTable::build(
            G3_CORNERS_SIZE,
            10,
            &G3_MOVESET,
            FtoCubie::g3_set_corners,
            FtoCubie::g3_pack_corners,
        );
        let g3_corner_prun = {
            let mut prun = vec![-1i8; G3_CORNERS_SIZE as usize];
            let start = FtoCubie::new().g3_pack_corners();
            prun[start as usize] = 0;
            bfs(&mut prun, vec![start], &G3_MOVESET, |idx, mv| {
                g3_corner_moves.get(idx, mv)
            });
            prun
        };

        let solved = FtoCubie::new();
        Self {
            g1_edge_moves,
            g1_triangle_moves,
            g2_triangle_moves,
            g2_edge_moves,
            g2_triple_moves,
            g3_edge_moves,
            g3_corner_moves,
            g1_prun,
            g2_triple_prun,
            g2_txe_prun,
            g3_corner_prun,
            solved_g3_edges: solved.g3_pack_edges(),
            solved_g3_corners: solved.g3_pack_corners(),
        }
    }

    pub fn g1_prun(&self, edge: i32, tris: i32) -> i32 {
        self.g1_prun[(edge * G1_TRIANGLES_SIZE + tris) as usize] as i32
    }
    pub fn g2_prun_triple(&self, i1: i32, i2: i32, i3: i32, i4: i32) -> i32 {
        let p = &self.g2_triple_prun;
        let mut prun = 0;
        for i in [i1, i2, i3, i4] {
            prun = prun.max(p[i as usize] as i32);
        }
        prun
    }
    pub fn g2_prun_txe(&self, edge: i32, tris: i32) -> i32 {
        self.g2_txe_prun[(edge * G2_TRIANGLES_SIZE + tris) as usize] as i32
    }
    pub fn g3_prun_corners(&self, corners: i32) -> i32 {
        self.g3_corner_prun[corners as usize] as i32
    }
}

/// g2GenerateTripleFrontier: every solved arrangement of one triple color,
/// in Java's order (duplicates included: the start index is never marked).
fn triple_frontier(moves: &MoveTable) -> Vec<i32> {
    let mut prun = vec![-1i8; G2_TRIPLE_SIZE as usize];
    let mut all = Vec::new();
    let mut frontier = vec![FtoCubie::new().g2_pack_triples(0)];
    let mut next = Vec::new();
    while !frontier.is_empty() {
        all.extend_from_slice(&frontier);
        for &idx in &frontier {
            for &mv in &G3_MOVESET {
                let next_idx = moves.get(idx, mv);
                if prun[next_idx as usize] == -1 {
                    prun[next_idx as usize] = 1;
                    next.push(next_idx);
                }
            }
        }
        std::mem::swap(&mut frontier, &mut next);
        next.clear();
    }
    all
}
