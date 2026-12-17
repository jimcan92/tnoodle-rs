//! Port of puzzle/NoInspectionFiveByFiveCubePuzzle.java.
use super::{no_inspection_three_by_three_cube::apply_orientation, CubePuzzle, CubeState};
use crate::{
    rng::JavaRandom,
    scrambles::{Error, Puzzle, PuzzleStateAndGenerator, ScrambleOptions},
};

/// 5x5x5 blindfolded: a random-turn 5x5x5 scramble followed by a random
/// whole-cube reorientation (trailing scramble turns that the first
/// reorientation move would cancel with are discarded).
#[derive(Clone, Debug)]
pub struct NoInspectionFiveByFiveCubePuzzle {
    inner: CubePuzzle,
}

impl Default for NoInspectionFiveByFiveCubePuzzle {
    fn default() -> Self {
        Self::new()
    }
}

impl NoInspectionFiveByFiveCubePuzzle {
    pub fn new() -> Self {
        Self {
            inner: CubePuzzle::new(5),
        }
    }
}

impl Puzzle for NoInspectionFiveByFiveCubePuzzle {
    type State = CubeState;
    fn short_name(&self) -> &str {
        "555ni"
    }
    fn long_name(&self) -> &str {
        "5x5x5 no inspection"
    }
    fn random_move_count(&self) -> i32 {
        self.inner.random_move_count()
    }
    fn solved_state(&self) -> CubeState {
        CubeState::solved(5)
    }
    crate::puzzle::cube::cube_drawing!();
    fn generate_random_moves(
        &self,
        r: &mut dyn JavaRandom,
        opts: &ScrambleOptions,
    ) -> Result<PuzzleStateAndGenerator<CubeState>, Error> {
        let size = 5;
        let random_orientation_moves = self.inner.random_orientation_moves(size / 2);
        let idx = r.next_int_bound(random_orientation_moves.len() as i32) as usize;
        let random_orientation = &random_orientation_moves[idx];
        let psag = self.inner.generate_random_moves(r, opts)?;
        apply_orientation(size, random_orientation, psag, true)
    }
}
