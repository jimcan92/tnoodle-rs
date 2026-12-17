//! Puzzle implementations from tnoodle-lib's puzzle package.
pub mod cube;
pub mod four_by_four_cube;
pub mod four_by_four_random_turns_cube;
pub mod no_inspection_four_by_four_cube;
pub mod no_inspection_three_by_three_cube;
pub mod three_by_three_cube;
pub mod three_by_three_cube_fewest_moves;
pub mod two_by_two_cube;
pub mod two_by_two_solver;
pub use cube::{CubeMove, CubePuzzle, CubeState, Face};
pub use four_by_four_cube::FourByFourCubePuzzle;
pub use four_by_four_random_turns_cube::FourByFourRandomTurnsCubePuzzle;
pub use no_inspection_four_by_four_cube::NoInspectionFourByFourCubePuzzle;
pub use no_inspection_three_by_three_cube::NoInspectionThreeByThreeCubePuzzle;
pub use three_by_three_cube::ThreeByThreeCubePuzzle;
pub use three_by_three_cube_fewest_moves::ThreeByThreeCubeFewestMovesPuzzle;
pub use two_by_two_cube::TwoByTwoCubePuzzle;
pub use two_by_two_solver::{TwoByTwoSolver, TwoByTwoState};
