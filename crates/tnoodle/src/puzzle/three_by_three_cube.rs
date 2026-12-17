//! Port of puzzle/ThreeByThreeCubePuzzle.java. 3x3x3 one-handed (333oh) has
//! no registry key upstream and uses this same scrambler.
//!
//! Not ported: the `TNOODLE_333_MIN_DISTANCE` environment override of
//! `wcaMinScrambleDistance` (the default 2 is always used).
use super::CubeState;
use crate::{
    min2phase::{self, INVERSE_SOLUTION},
    rng::JavaRandom,
    scrambles::{
        AlgorithmBuilder, Error, MergingMode, Puzzle, PuzzleStateAndGenerator, ScrambleOptions,
    },
};

pub const THREE_BY_THREE_MAX_SCRAMBLE_LENGTH: i32 = 21;
/// milliseconds (virtual ticks in deterministic mode)
pub const THREE_BY_THREE_TIMEMIN: i64 = 200;
/// milliseconds (virtual ticks in deterministic mode)
pub const THREE_BY_THREE_TIMEOUT: i64 = 60 * 1000;

#[derive(Clone, Copy, Debug, Default)]
pub struct ThreeByThreeCubePuzzle;

impl ThreeByThreeCubePuzzle {
    pub fn new() -> Self {
        Self
    }

    /// solveIn(ps, n, firstAxisRestriction, lastAxisRestriction).
    /// "Error 7" (no solution within n) and every other min2phase error give
    /// `None`, as upstream does with assertions disabled.
    pub fn solve_in_with(
        &self,
        state: &CubeState,
        n: i32,
        first_axis: Option<&str>,
        last_axis: Option<&str>,
        deterministic: bool,
    ) -> Result<Option<String>, Error> {
        if state.size() != 3 {
            return Err(Error::Invariant("3x3 solver requires a size-3 cube".into()));
        }
        if *state == CubeState::solved(3) {
            return Ok(Some(String::new()));
        }
        let solution = min2phase::solution_wca(
            &state.to_face_cube(),
            n,
            THREE_BY_THREE_TIMEOUT,
            0,
            0,
            first_axis,
            last_axis,
            deterministic,
        )?;
        let solution = solution.trim();
        if solution.starts_with("Error") {
            return Ok(None);
        }
        Ok(Some(solution.to_string()))
    }

    /// generateRandomMoves(r, firstAxisRestriction, lastAxisRestriction).
    pub fn generate_random_moves_with(
        &self,
        r: &mut dyn JavaRandom,
        opts: &ScrambleOptions,
        first_axis: Option<&str>,
        last_axis: Option<&str>,
    ) -> Result<PuzzleStateAndGenerator<CubeState>, Error> {
        let random_state = min2phase::tools::random_cube(r);
        let scramble = min2phase::solution_wca(
            &random_state,
            THREE_BY_THREE_MAX_SCRAMBLE_LENGTH,
            THREE_BY_THREE_TIMEOUT,
            THREE_BY_THREE_TIMEMIN,
            INVERSE_SOLUTION,
            first_axis,
            last_axis,
            opts.deterministic,
        )?;
        let scramble = scramble.trim();
        if scramble.starts_with("Error") {
            return Err(Error::Invariant(format!(
                "min2phase {scramble} for {random_state}"
            )));
        }
        let mut ab = AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, CubeState::solved(3));
        ab.append_algorithm(scramble)?;
        Ok(ab.get_state_and_generator())
    }
}

impl Puzzle for ThreeByThreeCubePuzzle {
    type State = CubeState;
    fn short_name(&self) -> &str {
        "333"
    }
    fn long_name(&self) -> &str {
        "3x3x3"
    }
    fn random_move_count(&self) -> i32 {
        25
    }
    fn solved_state(&self) -> CubeState {
        CubeState::solved(3)
    }
    crate::puzzle::cube::cube_drawing!();
    fn solve_in(&self, state: &CubeState, n: i32) -> Result<Option<String>, Error> {
        self.solve_in_with(state, n, None, None, false)
    }
    fn generate_random_moves(
        &self,
        r: &mut dyn JavaRandom,
        opts: &ScrambleOptions,
    ) -> Result<PuzzleStateAndGenerator<CubeState>, Error> {
        self.generate_random_moves_with(r, opts, None, None)
    }
}
