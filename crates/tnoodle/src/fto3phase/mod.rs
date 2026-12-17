//! fto3phase face-turning octahedron solver, ported from Levi Gibson's
//! levigibson.fto3phase as bundled with tnoodle-lib v0.20.1. Tables, search
//! order and solution formatting are identical to Java, so seeded FTO
//! scrambles match byte for byte.
//!
//! `Search` keeps no state between calls (every phase starts from fresh
//! locals), so unlike threephase (A12) no per-instance solver is needed.
//!
//! Not ported: FtoCubie.hashCode (Rust `Hash` is used instead) and the
//! test-only getters' array cloning (getters return copies of fixed arrays).
// Statement-by-statement port: keep Java's index loops for easy diffing.
#![allow(clippy::needless_range_loop)]
mod coord;
mod cubie;
mod search;
mod util;

pub use coord::{tables, MoveTable, Tables};
pub use coord::{
    ALL_CORNER_ORIENTATION_SIZE, ALL_CORNER_PERMUTATION_SIZE, ALL_EDGES_SIZE, ALL_TRIANGLE_SIZE,
    G1_EDGES_SIZE, G1_TRIANGLES_SIZE, G2_EDGES_SIZE, G2_TRIANGLES_SIZE, G2_TRIPLE_SIZE,
    G3_CORNERS_SIZE, G3_EDGE_SIZE,
};
pub use cubie::FtoCubie;
pub use cubie::{B, BL, BLP, BP, BR, BRP, D, DP, F, FP, L, LP, R, RP, U, UP};
pub use search::{validate_solution, Search, G1_MOVESET, G2_MOVESET, G3_MOVESET};
pub use util::{from_alg, move_array_to_inverted_string};
