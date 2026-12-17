//! Port of puzzle/FourByFourRandomTurnsCubePuzzle.java (`444fast`): the
//! generic 40-move random-turn CubePuzzle(4) under its own names.
use super::{CubePuzzle, CubeState};
use crate::{
    rng::JavaRandom,
    scrambles::{Error, Puzzle, PuzzleStateAndGenerator, ScrambleOptions},
};

#[derive(Clone, Debug)]
pub struct FourByFourRandomTurnsCubePuzzle {
    cube: CubePuzzle,
}

impl Default for FourByFourRandomTurnsCubePuzzle {
    fn default() -> Self {
        Self::new()
    }
}

impl FourByFourRandomTurnsCubePuzzle {
    pub fn new() -> Self {
        Self {
            cube: CubePuzzle::new(4),
        }
    }
}

impl Puzzle for FourByFourRandomTurnsCubePuzzle {
    type State = CubeState;
    fn short_name(&self) -> &str {
        "444fast"
    }
    fn long_name(&self) -> &str {
        "4x4x4 (fast, unofficial)"
    }
    fn wca_min_scramble_distance(&self) -> i32 {
        self.cube.wca_min_scramble_distance()
    }
    fn random_move_count(&self) -> i32 {
        self.cube.random_move_count()
    }
    fn solved_state(&self) -> CubeState {
        self.cube.solved_state()
    }
    crate::puzzle::cube::cube_drawing!();
    fn solve_in(&self, state: &CubeState, n: i32) -> Result<Option<String>, Error> {
        self.cube.solve_in(state, n)
    }
    fn generate_random_moves(
        &self,
        r: &mut dyn JavaRandom,
        opts: &ScrambleOptions,
    ) -> Result<PuzzleStateAndGenerator<CubeState>, Error> {
        self.cube.generate_random_moves(r, opts)
    }
}
