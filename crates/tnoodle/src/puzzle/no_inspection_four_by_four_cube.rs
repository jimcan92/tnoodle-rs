//! Port of puzzle/NoInspectionFourByFourCubePuzzle.java.
use super::{CubeMove, CubePuzzle, CubeState, FourByFourCubePuzzle};
use crate::{
    rng::JavaRandom,
    scrambles::{
        AlgorithmBuilder, Error, MergingMode, Puzzle, PuzzleStateAndGenerator, ScrambleOptions,
    },
};

/// 4x4x4 blindfolded: a random-state 4x4x4 scramble followed by a random
/// whole-cube reorientation. Has its own threephase solver instance.
#[derive(Debug, Default)]
pub struct NoInspectionFourByFourCubePuzzle {
    inner: FourByFourCubePuzzle,
}

impl NoInspectionFourByFourCubePuzzle {
    pub fn new() -> Self {
        Self::default()
    }
}

/// NoInspectionFourByFourCubePuzzle.applyOrientation. Unlike the 5x5/3x3
/// helper, this upstream version ignores `discardRedundantMoves` entirely and
/// simply appends the reorientation with NO_MERGING.
pub fn apply_orientation_no_discard(
    size: usize,
    random_orientation: &[CubeMove],
    psag: PuzzleStateAndGenerator<CubeState>,
) -> Result<PuzzleStateAndGenerator<CubeState>, Error> {
    if random_orientation.is_empty() {
        return Ok(psag);
    }
    let mut ab = AlgorithmBuilder::new(MergingMode::NoMerging, CubeState::solved(size));
    ab.append_algorithm(&psag.generator)?;
    for &cm in random_orientation {
        let name = cm
            .name(size)
            .ok_or_else(|| Error::Invariant("unnamed orientation move".into()))?;
        ab.append_move(&name)?;
    }
    Ok(ab.get_state_and_generator())
}

impl Puzzle for NoInspectionFourByFourCubePuzzle {
    type State = CubeState;
    fn short_name(&self) -> &str {
        "444ni"
    }
    fn long_name(&self) -> &str {
        "4x4x4 no inspection"
    }
    fn random_move_count(&self) -> i32 {
        40
    }
    fn solved_state(&self) -> CubeState {
        CubeState::solved(4)
    }
    crate::puzzle::cube::cube_drawing!();
    fn generate_random_moves(
        &self,
        r: &mut dyn JavaRandom,
        _opts: &ScrambleOptions,
    ) -> Result<PuzzleStateAndGenerator<CubeState>, Error> {
        let size = 4;
        let random_orientation_moves = CubePuzzle::new(size).random_orientation_moves(size - 1);
        let idx = r.next_int_bound(random_orientation_moves.len() as i32) as usize;
        let random_orientation = &random_orientation_moves[idx];
        let psag = self.inner.generate_random_moves_impl(r)?;
        apply_orientation_no_discard(size, random_orientation, psag)
    }
}
