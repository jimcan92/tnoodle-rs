//! Puzzle implementations from tnoodle-lib's puzzle package.
use crate::{java::JavaHashMap, scrambles::ColorScheme, svglite::Color};

/// `new HashMap<>(defaultColorScheme)` for a static scheme filled in `entries` order.
pub(crate) fn default_scheme(entries: &[(&str, Color)]) -> ColorScheme {
    let mut scheme = JavaHashMap::new();
    for &(face, color) in entries {
        scheme.put(face, color);
    }
    JavaHashMap::copy_of(&scheme)
}

/// `colorScheme.get("<faces>".charAt(i) + "")` for every i (`None` = Java null).
pub(crate) fn scheme_colors(scheme: &ColorScheme, faces: &str) -> Vec<Option<Color>> {
    faces
        .chars()
        .map(|c| scheme.get(&c.to_string()).copied())
        .collect()
}
pub mod clock;
pub mod cube;
pub mod face_turning_octahedron;
pub mod four_by_four_cube;
pub mod four_by_four_random_turns_cube;
pub mod megaminx;
pub mod no_inspection_five_by_five_cube;
pub mod no_inspection_four_by_four_cube;
pub mod no_inspection_three_by_three_cube;
pub mod pyraminx;
pub mod pyraminx_solver;
pub mod skewb;
pub mod skewb_solver;
pub mod square_one;
pub mod three_by_three_cube;
pub mod three_by_three_cube_fewest_moves;
pub mod two_by_two_cube;
pub mod two_by_two_solver;
pub use clock::{ClockPuzzle, ClockState, CLOCK_TURNS};
pub use cube::{CubeMove, CubePuzzle, CubeState, Face};
pub use face_turning_octahedron::{FaceTurningOctahedronPuzzle, FaceTurningOctahedronState};
pub use four_by_four_cube::FourByFourCubePuzzle;
pub use four_by_four_random_turns_cube::FourByFourRandomTurnsCubePuzzle;
pub use megaminx::{MegaminxFace, MegaminxPuzzle, MegaminxState};
pub use no_inspection_five_by_five_cube::NoInspectionFiveByFiveCubePuzzle;
pub use no_inspection_four_by_four_cube::NoInspectionFourByFourCubePuzzle;
pub use no_inspection_three_by_three_cube::NoInspectionThreeByThreeCubePuzzle;
pub use pyraminx::{PyraminxPuzzle, PyraminxState};
pub use pyraminx_solver::{PyraminxSolver, PyraminxSolverState};
pub use skewb::{SkewbPuzzle, SkewbState};
pub use skewb_solver::{SkewbSolver, SkewbSolverState};
pub use square_one::{SquareOnePuzzle, SquareOneState};
pub use three_by_three_cube::ThreeByThreeCubePuzzle;
pub use three_by_three_cube_fewest_moves::ThreeByThreeCubeFewestMovesPuzzle;
pub use two_by_two_cube::TwoByTwoCubePuzzle;
pub use two_by_two_solver::{TwoByTwoSolver, TwoByTwoState};
