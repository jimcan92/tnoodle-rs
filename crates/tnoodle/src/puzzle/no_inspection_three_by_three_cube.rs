//! Port of puzzle/NoInspectionThreeByThreeCubePuzzle.java and the shared
//! NoInspectionFiveByFiveCubePuzzle.applyOrientation helper.
use super::{CubeMove, CubePuzzle, CubeState, ThreeByThreeCubePuzzle};
use crate::{
    rng::JavaRandom,
    scrambles::{
        AlgorithmBuilder, Error, MergingMode, Puzzle, PuzzleStateAndGenerator, ScrambleOptions,
    },
};

#[derive(Clone, Copy, Debug, Default)]
pub struct NoInspectionThreeByThreeCubePuzzle;

impl NoInspectionThreeByThreeCubePuzzle {
    pub fn new() -> Self {
        Self
    }
}

/// NoInspectionFiveByFiveCubePuzzle.applyOrientation: append the random
/// reorientation, first discarding trailing scramble moves it would cancel
/// with. Upstream only `assert`s `discard_redundant_moves` (assertions are off
/// in production), so the moves are discarded regardless of the flag.
pub fn apply_orientation(
    size: usize,
    random_orientation: &[CubeMove],
    psag: PuzzleStateAndGenerator<CubeState>,
    _discard_redundant_moves: bool,
) -> Result<PuzzleStateAndGenerator<CubeState>, Error> {
    if random_orientation.is_empty() {
        return Ok(psag);
    }
    let name = |m: CubeMove| {
        m.name(size)
            .ok_or_else(|| Error::Invariant("unnamed orientation move".into()))
    };
    let mut ab = AlgorithmBuilder::new(MergingMode::NoMerging, CubeState::solved(size));
    ab.append_algorithm(&psag.generator)?;
    let first_reorient_move = name(random_orientation[0])?;
    while ab.is_redundant(&first_reorient_move)? {
        let im =
            ab.find_best_index_for_move(&first_reorient_move, MergingMode::CanonicalizeMoves)?;
        ab.pop_move(im.index)?;
    }
    for &cm in random_orientation {
        ab.append_move(&name(cm)?)?;
    }
    Ok(ab.get_state_and_generator())
}

impl Puzzle for NoInspectionThreeByThreeCubePuzzle {
    type State = CubeState;
    fn short_name(&self) -> &str {
        "333ni"
    }
    fn long_name(&self) -> &str {
        "3x3x3 no inspection"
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
        let size = 3;
        let random_orientation_moves = CubePuzzle::new(size).random_orientation_moves(size / 2);
        let idx = r.next_int_bound(random_orientation_moves.len() as i32) as usize;
        let random_orientation = &random_orientation_moves[idx];
        // Restricting the whole axis also keeps the opposite face from being
        // the first solution move, so the reorientation is never redundant.
        let first_axis = random_orientation.first().map(|m| m.face.to_string());
        let psag = ThreeByThreeCubePuzzle.generate_random_moves_with(
            r,
            opts,
            first_axis.as_deref(),
            None,
        )?;
        apply_orientation(size, random_orientation, psag, false)
    }
}
