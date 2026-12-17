//! Port of `scrambleanalysis/ScrambleProvider.java`: read or generate 3x3x3
//! scrambles and apply them to solved cubes.
use crate::{
    puzzle::{CubeState, ThreeByThreeCubePuzzle},
    scrambles::{DynPuzzle, Error, PuzzleState, ScrambleOptions},
};
use std::{io, path::Path};

/// `ScrambleProvider.getScrambles(fileName)`: the non-empty, trimmed lines of
/// a file (Java `String.trim`: strips chars <= U+0020 at both ends).
pub fn get_scrambles(file_name: impl AsRef<Path>) -> io::Result<Vec<String>> {
    let text = std::fs::read_to_string(file_name)?;
    Ok(text
        .lines()
        .map(|line| line.trim_matches(|c: char| c <= '\u{20}'))
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect())
}

/// `ScrambleProvider.generateWcaScrambles(cube, N)`: `n` unseeded WCA
/// scrambles (`cube.generateScramble()`, fresh entropy). Java also prints a
/// progress line every 1000 scrambles; this does not print.
pub fn generate_wca_scrambles(cube: &dyn DynPuzzle, n: usize) -> Result<Vec<String>, Error> {
    (0..n).map(|_| cube.generate_scramble()).collect()
}

/// `ScrambleProvider.generateWcaScrambles(N)`: the overload using the default
/// 3x3x3 puzzle.
pub fn generate_default_wca_scrambles(n: usize) -> Result<Vec<String>, Error> {
    generate_wca_scrambles(&ThreeByThreeCubePuzzle, n)
}

/// Rust addition: `n` reproducible scrambles from one SHA1PRNG seeded with
/// `seed` (as `generateSeededScrambles`), with explicit options (e.g.
/// `deterministic: true`, which makes 3x3x3 generation ~30x faster).
pub fn generate_seeded_wca_scrambles(
    cube: &dyn DynPuzzle,
    seed: &str,
    n: usize,
    opts: &ScrambleOptions,
) -> Result<Vec<String>, Error> {
    cube.generate_seeded_scrambles_with(seed, n, opts)
}

/// `ScrambleProvider.convertToCubeStates`: each scramble applied to a solved
/// 3x3x3.
pub fn convert_to_cube_states(scrambles: &[impl AsRef<str>]) -> Result<Vec<CubeState>, Error> {
    let solved = CubeState::solved(3);
    scrambles
        .iter()
        .map(|s| solved.apply_algorithm(s.as_ref()))
        .collect()
}
