//! sq12phase Square-1 two-phase solver, ported from Shuang Chen's
//! cs.sq12phase (GPLv3) as bundled with tnoodle-lib v0.20.1. Tables, search
//! order and solution formatting are identical to Java, so seeded Square-1
//! scrambles match byte for byte.
//!
//! Not ported: `SearchTest`, the unused `FullCube(String)` constructor, the
//! static unseeded `FullCube.r` / `randomCube()` (the scramble path always
//! passes its own `Random`), `Square.get8Comb`/`Cnk` (never used), and
//! `FullCube.compareTo`/`print`.
//!
//! `Search` keeps no state between calls that affects results (every field it
//! reads is written first in the same call), so unlike threephase (A12) a
//! fresh `Search` per call is equivalent to upstream's one-per-thread searcher.
// Statement-by-statement port: keep Java's index loops for easy diffing.
#![allow(clippy::needless_range_loop, clippy::precedence)]
mod full_cube;
mod search;
mod shape;
mod square;

pub use full_cube::FullCube;
pub use search::{Search, INVERSE_SOLUTION};
pub use shape::{ShapeTables, N_SHAPES};
pub use square::{SquareTables, N_PERMS};
use std::sync::OnceLock;

/// All static sq12phase tables (Search.init(): Shape.init(), Square.init()).
pub struct Tables {
    pub shape: ShapeTables,
    pub square: SquareTables,
}

/// Build (once) and return the sq12phase tables.
pub fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| Tables {
        shape: shape::build(),
        square: square::build(),
    })
}

/// Search.init(): build all tables now.
pub fn init() {
    tables();
}
