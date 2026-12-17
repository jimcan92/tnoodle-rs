//! Port of puzzle/TwoByTwoCubePuzzle.java.
use super::{CubeState, TwoByTwoSolver};
use crate::{
    rng::JavaRandom,
    scrambles::{
        AlgorithmBuilder, Error, MergingMode, Puzzle, PuzzleStateAndGenerator, ScrambleOptions,
    },
};

#[derive(Clone, Copy, Debug, Default)]
pub struct TwoByTwoCubePuzzle;
impl TwoByTwoCubePuzzle {
    pub fn new() -> Self {
        Self
    }
}
impl Puzzle for TwoByTwoCubePuzzle {
    type State = CubeState;
    fn short_name(&self) -> &str {
        "222"
    }
    fn long_name(&self) -> &str {
        "2x2x2"
    }
    fn wca_min_scramble_distance(&self) -> i32 {
        4
    }
    fn random_move_count(&self) -> i32 {
        25
    }
    fn solved_state(&self) -> CubeState {
        CubeState::solved(2)
    }
    crate::puzzle::cube::cube_drawing!();
    fn generate_random_moves(
        &self,
        r: &mut dyn JavaRandom,
        _opts: &ScrambleOptions,
    ) -> Result<PuzzleStateAndGenerator<CubeState>, Error> {
        let solver = TwoByTwoSolver;
        let state = solver.random_state(r);
        let scramble = solver
            .generate_exactly(state, 11)?
            .ok_or_else(|| Error::Invariant("2x2 state has no length-11 generator".into()))?;
        let mut ab = AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, self.solved_state());
        ab.append_algorithm(&scramble)?;
        Ok(ab.get_state_and_generator())
    }
    fn solve_in(&self, state: &CubeState, n: i32) -> Result<Option<String>, Error> {
        if state.size() != 2 {
            return Err(Error::Invariant("2x2 solver requires a size-2 cube".into()));
        }
        TwoByTwoSolver.solve_in(state.to_two_by_two_state(), n)
    }
}
