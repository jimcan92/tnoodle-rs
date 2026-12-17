//! 3x3x3 multiple blindfolded (333mbf).
//!
//! tnoodle-lib has no multi-blind puzzle class. This follows the TNoodle
//! server (PuzzleData.generateEfficientScrambles + WCIFScrambleMatcher
//! wrapRawScrambles): one RNG feeds a stream of 333ni scrambles, duplicates
//! are dropped (`distinct()`), `attempts * cubes` are taken, split into
//! consecutive chunks of `cubes` and each chunk is joined with "\n".
use crate::{
    puzzle::NoInspectionThreeByThreeCubePuzzle,
    rng::{JavaRandom, Sha1Prng},
    scrambles::{Error, Puzzle, ScrambleOptions},
};
use std::collections::HashSet;

/// Server MAX_MULTI_CUBES (3600 s / 20 s per cube).
pub const MAX_MULTI_CUBES: usize = 180;
/// Maximum attempts per call, bounding CPU and memory use.
pub const MAX_MULTI_ATTEMPTS: usize = 100;
/// Separator between the cubes of one attempt (WCIF_NEWLINE_CHAR).
pub const CUBE_SEPARATOR: &str = "\n";

fn validate(attempts: usize, cubes_per_attempt: usize) -> Result<(), Error> {
    if attempts == 0 {
        return Err(Error::Invariant(
            "multi-blind needs at least 1 attempt".into(),
        ));
    }
    if attempts > MAX_MULTI_ATTEMPTS {
        return Err(Error::Invariant(format!(
            "multi-blind allows at most {MAX_MULTI_ATTEMPTS} attempts"
        )));
    }
    if cubes_per_attempt == 0 {
        return Err(Error::Invariant("multi-blind needs at least 1 cube".into()));
    }
    if cubes_per_attempt > MAX_MULTI_CUBES {
        return Err(Error::Invariant(format!(
            "multi-blind allows at most {MAX_MULTI_CUBES} cubes per attempt, got {cubes_per_attempt}"
        )));
    }
    Ok(())
}

/// Generate `attempts` multi-blind attempts of `cubes_per_attempt` 333ni
/// scrambles each, all drawn from `r`. Each returned string is one attempt,
/// its cubes joined with "\n".
pub fn generate_multi_bld(
    attempts: usize,
    cubes_per_attempt: usize,
    r: &mut dyn JavaRandom,
    opts: &ScrambleOptions,
) -> Result<Vec<String>, Error> {
    validate(attempts, cubes_per_attempt)?;
    let total = attempts
        .checked_mul(cubes_per_attempt)
        .ok_or_else(|| Error::Invariant("too many multi-blind cubes".into()))?;
    let puzzle = NoInspectionThreeByThreeCubePuzzle::new();
    let mut seen = HashSet::with_capacity(total.min(1024));
    let mut all = Vec::with_capacity(total.min(1024));
    while all.len() < total {
        let s = puzzle.generate_wca_scramble(r, opts)?;
        if seen.insert(s.clone()) {
            all.push(s);
        }
    }
    Ok(all
        .chunks(cubes_per_attempt)
        .map(|c| c.join(CUBE_SEPARATOR))
        .collect())
}

/// Seeded variant: a fresh SHA1PRNG seeded with `seed`, like
/// Puzzle.generateSeededScrambles.
pub fn generate_seeded_multi_bld(
    seed: &str,
    attempts: usize,
    cubes_per_attempt: usize,
    opts: &ScrambleOptions,
) -> Result<Vec<String>, Error> {
    generate_multi_bld(
        attempts,
        cubes_per_attempt,
        &mut Sha1Prng::seeded(seed.as_bytes()),
        opts,
    )
}

/// Unseeded variant using entropy from [`crate::host`] (std on native; on
/// wasm32 the installed hook, else `EntropyUnavailable`).
pub fn generate_multi_bld_unseeded(
    attempts: usize,
    cubes_per_attempt: usize,
) -> Result<Vec<String>, Error> {
    validate(attempts, cubes_per_attempt)?;
    generate_multi_bld(
        attempts,
        cubes_per_attempt,
        &mut Sha1Prng::try_from_entropy()?,
        &ScrambleOptions::default(),
    )
}
