//! Port of puzzle/FourByFourCubePuzzle.java (threephase random-state 4x4x4).
use super::CubeState;
use crate::{
    rng::JavaRandom,
    scrambles::{
        AlgorithmBuilder, Error, MergingMode, Puzzle, PuzzleStateAndGenerator, ScrambleOptions,
    },
    threephase,
};
use std::sync::Mutex;

/// 4x4x4 random-state scrambler. Like upstream (one `threephase.Search` per
/// puzzle instance and thread), each instance owns one solver whose internal
/// state carries over between scrambles; a fresh instance reproduces a fresh
/// JVM. Calls on one instance are serialised.
#[derive(Debug, Default)]
pub struct FourByFourCubePuzzle {
    searcher: Mutex<Option<threephase::Search>>,
}

impl FourByFourCubePuzzle {
    pub fn new() -> Self {
        Self::default()
    }

    /// threePhaseSearcher.get().randomState(r)
    pub(crate) fn random_state_scramble(&self, r: &mut dyn JavaRandom) -> String {
        let mut guard = self
            .searcher
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard
            .get_or_insert_with(threephase::Search::new)
            .random_state(r)
    }

    pub(crate) fn generate_random_moves_impl(
        &self,
        r: &mut dyn JavaRandom,
    ) -> Result<PuzzleStateAndGenerator<CubeState>, Error> {
        let scramble = self.random_state_scramble(r);
        let mut ab = AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, CubeState::solved(4));
        ab.append_algorithm(&scramble)
            .map_err(|source| Error::InvalidScramble {
                algorithm: scramble.clone(),
                source: Box::new(source),
            })?;
        Ok(ab.get_state_and_generator())
    }
}

impl Puzzle for FourByFourCubePuzzle {
    type State = CubeState;
    fn short_name(&self) -> &str {
        "444"
    }
    fn long_name(&self) -> &str {
        "4x4x4"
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
        self.generate_random_moves_impl(r)
    }
}
