Worker: claude-backend-tnoodle-<n> / codex-backend-tnoodle; role: implementer
Project: tnoodle-rs. Phase 12: multi-blind (333mbf).

Read AGENTS.md, PLAN.md, PROGRESS.md first. Phases 1–11 are committed.

## Background
Upstream has no multi-blind puzzle class. The TNoodle server
(~/dev/projects/tnoodle-ref/tnoodle/server/src/main/kotlin/.../model/PuzzleData.kt `generateEfficientScrambles` and
.../wcif/WCIFScrambleMatcher.kt `wrapRawScrambles`) does: take a stream of `333ni` scrambles from one RNG, drop
duplicates (`distinct()`), take `attempts * cubes`, split into consecutive chunks of `cubes` per attempt, and join
each chunk with "\n" (WCIF_NEWLINE_CHAR). Extra scrambles default to 0 for 333mbf.
`harness/src/Fixtures.java` (`mbld`) reproduces that with a seeded SHA1PRNG; read it.

## Goal and acceptance criteria
1. Library API (e.g. `src/multi_bld.rs`):
   - `generate_multi_bld(attempts, cubes_per_attempt, rng: &mut dyn JavaRandom, opts) -> Result<Vec<String>, Error>`
     (each String = one attempt, cubes joined with "\n"), plus `generate_seeded_multi_bld(seed: &str, attempts, cubes, opts)`
     (fresh `Sha1Prng::seeded(seed)`), plus an unseeded convenience function.
   - Uses ONE 333ni puzzle instance and its `generate_wca_scramble` on the same RNG for the whole stream, skipping
     duplicates exactly like `LinkedHashSet` / `distinct()`.
   - Validate input: attempts >= 1, cubes >= 1, total cubes per attempt <= 180 (server MAX_MULTI_CUBES = 3600/20).
2. CLI: `tnoodle-cli 333mbf --cubes N [--attempts A] [--seed S] [--deterministic]` prints attempts separated by a
   blank line (cubes one per line); `--list` mentions 333mbf. Keep existing CLI behaviour unchanged.
3. Tests `tests/multi_bld.rs`: `fixtures/mbld.json` (deterministic mode) EXACT for every case;
   `fixtures/upstream/mbld.json` (normal mode, 333ni is time-dependent upstream): same number of attempts/cubes and
   every cube scramble reaches the same state as the Java one (reuse the 333 state comparison from phase 3 tests).
   Plus validation tests.

## Allowed files
`crates/**`, `Cargo.toml`, `Cargo.lock`.

## Forbidden
No commit/push/installs/sudo; nothing outside allowed files (PROGRESS.md, PLAN.md, AGENTS.md, docs/, fixtures/,
harness/, scripts/ are manager-owned). Every cargo command via `scripts/sb cargo ...`, one at a time.

## Verification
`scripts/sb cargo test --workspace`, `scripts/sb cargo clippy --workspace --tests`, `scripts/sb cargo fmt --all`,
`scripts/verify.sh`, and `target/release/tnoodle-cli 333mbf --cubes 5 --attempts 3 --seed tnoodle-rs-mbld-1 --deterministic`
equals fixtures/mbld.json case 1.

## Report
Outcome; files changed; new public API (1 line each); N/N per case; deviations; anything not verified.
