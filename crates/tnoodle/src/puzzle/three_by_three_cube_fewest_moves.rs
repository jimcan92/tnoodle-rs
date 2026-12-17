//! Port of puzzle/ThreeByThreeCubeFewestMovesPuzzle.java ("Tom2" padding:
//! R' U' F + inverse two-phase solution + R' U' F, with axis restrictions so
//! nothing cancels).
use super::{CubeState, ThreeByThreeCubePuzzle};
use crate::{
    rng::JavaRandom,
    scrambles::{
        split_algorithm, AlgorithmBuilder, Error, MergingMode, Puzzle, PuzzleStateAndGenerator,
        ScrambleOptions,
    },
};

#[derive(Clone, Copy, Debug, Default)]
pub struct ThreeByThreeCubeFewestMovesPuzzle;

impl ThreeByThreeCubeFewestMovesPuzzle {
    pub fn new() -> Self {
        Self
    }
}

impl Puzzle for ThreeByThreeCubeFewestMovesPuzzle {
    type State = CubeState;
    fn short_name(&self) -> &str {
        "333fm"
    }
    fn long_name(&self) -> &str {
        "3x3x3 Fewest Moves"
    }
    fn random_move_count(&self) -> i32 {
        25
    }
    fn solved_state(&self) -> CubeState {
        CubeState::solved(3)
    }
    crate::puzzle::cube::cube_drawing!();
    fn solve_in(&self, state: &CubeState, n: i32) -> Result<Option<String>, Error> {
        ThreeByThreeCubePuzzle.solve_in(state, n)
    }
    fn generate_random_moves(
        &self,
        r: &mut dyn JavaRandom,
        opts: &ScrambleOptions,
    ) -> Result<PuzzleStateAndGenerator<CubeState>, Error> {
        let scramble_prefix = split_algorithm("R' U' F");
        let scramble_suffix = split_algorithm("R' U' F");
        // sol_n' must not cancel with the last prefix move, sol_0' not with
        // the first suffix move.
        let last_axis = &scramble_prefix[scramble_prefix.len() - 1][..1];
        let first_axis = &scramble_suffix[0][..1];
        let psag = ThreeByThreeCubePuzzle.generate_random_moves_with(
            r,
            opts,
            Some(first_axis),
            Some(last_axis),
        )?;
        let mut ab = AlgorithmBuilder::new(MergingMode::NoMerging, CubeState::solved(3));
        ab.append_algorithms(&scramble_prefix)?;
        ab.append_algorithm(&psag.generator)?;
        ab.append_algorithms(&scramble_suffix)?;
        Ok(ab.get_state_and_generator())
    }
}
