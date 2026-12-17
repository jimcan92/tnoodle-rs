//! threephase 4x4x4 reduction solver, ported from Shuang Chen's cs.threephase
//! (GPLv3) as bundled with tnoodle-lib v0.20.1. Tables, search order and the
//! final min2phase call (probe-limited, deterministic) are identical to Java,
//! so seeded 4x4x4 scrambles match byte for byte.
//!
//! `Tools.java` (table file I/O, unseeded `Tools.r`) is not used by the
//! scramble path and is not ported.
// Statement-by-statement port: keep Java's index loops for easy diffing.
#![allow(clippy::needless_range_loop, clippy::precedence)]
mod center1;
mod center2;
mod center3;
mod cubes;
mod edge3;
mod search;
mod util;

pub use search::Search;
use std::sync::OnceLock;

/// All static threephase tables (Search.init()).
pub struct Tables {
    center1: center1::Center1Tables,
    center2: center2::Center2Tables,
    center3: center3::Center3Tables,
    edge3: edge3::Edge3Tables,
    moves: util::MoveTables,
}

/// Build (once) and return the threephase tables. Also initialises min2phase.
pub fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        crate::min2phase::init();
        Tables {
            center1: center1::build(),
            center2: center2::build(),
            center3: center3::build(),
            edge3: edge3::build(),
            moves: util::move_tables(),
        }
    })
}

/// Search.init(): build all tables now.
pub fn init() {
    tables();
}
