//! Puzzle implementations from tnoodle-lib's puzzle package.
pub mod cube;
pub mod two_by_two_cube;
pub mod two_by_two_solver;
pub use cube::{CubeMove, CubePuzzle, CubeState, Face};
pub use two_by_two_cube::TwoByTwoCubePuzzle;
pub use two_by_two_solver::{TwoByTwoSolver, TwoByTwoState};
