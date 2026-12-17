//! Shared helpers for the JUnit ports, property tests and thread tests:
//! visit every registry puzzle with its concrete (typed) implementation, so
//! generic tests can use `Puzzle::State`, `solve_in` and successors.
#![allow(dead_code)]
use tnoodle::{
    puzzle::*,
    registry::PuzzleRegistry,
    scrambles::{Puzzle, ScrambleOptions},
};

/// Called once per registry puzzle, in `PuzzleRegistry::ALL` order. `make`
/// builds a fresh instance (a fresh JVM for stateful puzzles, see A12).
pub trait Visit {
    fn visit<P: Puzzle + Send + Sync + 'static>(&mut self, key: &'static str, make: fn() -> P);
}

/// Every registry key with its concrete puzzle type.
pub fn for_each_puzzle(v: &mut impl Visit) {
    v.visit("222", TwoByTwoCubePuzzle::new);
    v.visit("333", ThreeByThreeCubePuzzle::new);
    v.visit("444", FourByFourCubePuzzle::new);
    v.visit("444fast", FourByFourRandomTurnsCubePuzzle::new);
    v.visit("555", || CubePuzzle::new(5));
    v.visit("666", || CubePuzzle::new(6));
    v.visit("777", || CubePuzzle::new(7));
    v.visit("333ni", NoInspectionThreeByThreeCubePuzzle::new);
    v.visit("444ni", NoInspectionFourByFourCubePuzzle::new);
    v.visit("555ni", NoInspectionFiveByFiveCubePuzzle::new);
    v.visit("333fm", ThreeByThreeCubeFewestMovesPuzzle::new);
    v.visit("pyram", PyraminxPuzzle::new);
    v.visit("sq1", SquareOnePuzzle::new);
    v.visit("minx", MegaminxPuzzle::new);
    v.visit("clock", ClockPuzzle::new);
    v.visit("skewb", SkewbPuzzle::new);
    v.visit("fto", FaceTurningOctahedronPuzzle::new);
}

/// The keys `for_each_puzzle` visits must be exactly the registry's.
pub fn assert_covers_registry() {
    struct Keys(Vec<&'static str>);
    impl Visit for Keys {
        fn visit<P: Puzzle + Send + Sync + 'static>(&mut self, key: &'static str, _: fn() -> P) {
            self.0.push(key);
        }
    }
    let mut keys = Keys(vec![]);
    for_each_puzzle(&mut keys);
    let registry: Vec<&str> = PuzzleRegistry::ALL.iter().map(|p| p.key()).collect();
    assert_eq!(keys.0, registry);
}

pub const DETERMINISTIC: ScrambleOptions = ScrambleOptions {
    deterministic: true,
};

/// Puzzles whose seeded output also depends on wall-clock time or an
/// unseeded solver RNG unless `deterministic` is set (A8).
pub fn needs_deterministic(key: &str) -> bool {
    matches!(key, "333" | "333ni" | "333fm" | "pyram" | "skewb")
}
