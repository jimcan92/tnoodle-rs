//! min2phase two-phase 3x3x3 solver, ported from Shuang Chen's cs.min2phase
//! (GPLv3) as bundled with tnoodle-lib v0.20.1. Tables and search order are
//! identical to Java so seeded scrambles match byte for byte.
// Statement-by-statement port: keep Java's index loops and operator layout so
// the code can be diffed against the original.
#![allow(
    clippy::needless_range_loop,
    clippy::precedence,
    clippy::type_complexity
)]
pub mod coord_cube;
pub mod cubie_cube;
pub mod search;
pub mod tools;
pub mod util;

pub use coord_cube::{tables, Tables};
pub use search::{
    init, solution, solution_wca, solution_with_clock, verify, APPEND_LENGTH, INVERSE_SOLUTION,
    USE_SEPARATOR,
};
