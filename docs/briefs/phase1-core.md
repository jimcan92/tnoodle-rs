Worker: codex-backend-tnoodle; role: implementer
Project: tnoodle-rs — Rust port of TNoodle (WCA scrambler). Phase 1: shared core.

## Goal and acceptance criteria
Implement the shared core of the port in `crates/tnoodle` so later phases (2x2, 3x3, ...) can plug puzzles in.
The port must be bit-exact with Java; fixtures were produced by the original Java library.

1. `src/rng/` — Java-compatible randomness, no external crates:
   - trait `JavaRandom` with required `fn next(&mut self, bits: u32) -> i32` and provided methods that follow
     the JDK 17 algorithms exactly: `next_int()`, `next_int_bound(bound: i32)` (Random.nextInt(int) incl. the
     power-of-two fast path and the rejection loop), `next_long()`, `next_boolean()`, `next_double()`,
     `next_float()`, `next_bytes(&mut [u8])`. Read `~/dev/projects/tnoodle-ref/jdk-src/java.base/java/util/Random.java`.
     Make the trait object-safe (`&mut dyn JavaRandom` is how puzzles receive it).
   - `JdkRandom` = `java.util.Random(long seed)` (LCG, seed scrambling with 0x5DEECE66D).
   - `Sha1Prng` = `sun.security.provider.SecureRandom` ("SHA1PRNG", SUN) as used by
     `java.security.SecureRandom`: `Sha1Prng::seeded(seed: &[u8])` = new instance + `setSeed(seed)` before first
     use (deterministic). Port `engineSetSeed`, `engineNextBytes`, `updateState` exactly from
     `~/dev/projects/tnoodle-ref/jdk-src/java.base/sun/security/provider/SecureRandom.java`, and
     `java.security.SecureRandom.next(int)` (`java.base/java/security/SecureRandom.java`: builds an int from
     `(numBits+7)/8` bytes big-endian, then shifts). Include a small SHA-1 implementation (with tests against
     known vectors) — no crates.
   - Must pass `fixtures/rng.json` (every op in `sha1prng[*].bytes100`, `sha1prng[*].mixed`,
     `java_random[*].mixed`; `nextLong`/`nextDoubleBits` values are decimal strings of i64, doubles compared by bits).
     Java `seed.getBytes()` = UTF-8 bytes.

2. `src/scrambles/` (or similar) — port of tnoodle-lib's core in
   `~/dev/projects/tnoodle-ref/tnoodle-lib/scrambles/src/main/java/org/worldcubeassociation/tnoodle/scrambles/`:
   - `Puzzle.java`: puzzle + puzzle-state abstractions as Rust traits. Required pieces: short/long name,
     `wca_min_scramble_distance` (default 2), `random_move_count`, `solved_state`, state ops
     (`successors_by_name` as an ORDERED list — Java LinkedHashMap insertion order matters —,
     `scramble_successors`, `canonical_moves_by_state`, `normalized`, `move_cost`, `is_solved`, `apply(move)`,
     `apply_algorithm`, equality/hash), generic bidirectional `solve_in(state, n)` (port faithfully; only
     `Some`/`None` matters for scramble generation, so std HashMap is fine there), default
     `generate_random_moves(r)` using `choose(r, keys)` (reservoir sampling: `r.nextInt(++count) == 0`) over the
     ordered successor list with the `successors.remove(move)` / `isRedundant` loop exactly as Java,
     `generate_wca_scramble(r)` (loop until `solveIn(wcaMinScrambleDistance - 1)` is null),
     `generate_seeded_scramble(seed: &str)` and `generate_seeded_scrambles(seed: &str, count)` (fresh
     `Sha1Prng::seeded(seed.as_bytes())`, then repeated `generate_wca_scramble` on the SAME rng).
     Also unseeded `generate_scramble()` using an OS-entropy-seeded Sha1Prng (std-only entropy is fine, e.g.
     `std::collections::hash_map::RandomState` + time; document it).
   - `AlgorithmBuilder.java` with all `MergingMode`s, `isRedundant`, `appendMove`, `appendAlgorithm`,
     `getStateAndGenerator`, `getTotalCost`, `popMove`, `toString` — exact behaviour.
   - `PuzzleStateAndGenerator`, `InvalidMoveException`, `InvalidScrambleException` -> Rust structs / error enum.
   - A dyn-safe layer so callers can do `registry::get("222")?.generate_seeded_scramble("x")` for any puzzle,
     plus a `PuzzleRegistry`-like enum listing upstream keys (222, 333, 444, 444fast, 555, 666, 777, 333ni,
     444ni, 555ni, 333fm, pyram, sq1, minx, clock, skewb, fto) that for now returns "not yet ported".
   - Deterministic mode (see PROGRESS.md assumption A8): add a scramble-options/context type that puzzles
     receive, carrying `deterministic: bool` (default false = upstream behaviour). Later phases use it to pick a
     virtual clock for min2phase (1 tick per `initPhase2Pre`) and `JdkRandom::new(0x7e57)` for the
     Pyraminx/Skewb solver RNG. Public API: `generate_seeded_scramble_with(seed, &opts)` or similar.
   - Skip SVG/colour-scheme/drawing code (separate later phase) but leave a clear place for it.

3. Tests in `crates/tnoodle/tests/`: `rng_fixtures.rs` (all of rng.json) and unit tests for AlgorithmBuilder and
   generic solve_in/random moves using a small toy puzzle defined in the test (e.g. a 1-axis "counter" puzzle or a
   tiny permutation puzzle). Add a shared test helper module that loads `fixtures/scrambles/<name>.json` and
   `fixtures/upstream/scrambles/<name>.json` (fields: registry, shortName, longName, seeded[{seed,scramble}],
   batch{seed,scrambles}, svg[...]) so later phases only add one test per puzzle. serde/serde_json are
   allowed as dev-dependencies only (already in Cargo.toml).

Design constraints: idiomatic, readable Rust; keep the structure recognisable next to the Java (same names in
snake_case, doc comments pointing at the Java file/method). No `unsafe`. Lazily-built immutable tables via
`std::sync::OnceLock` later. Library must stay wasm32-compatible (no threads/fs/time in lib code except behind
the non-deterministic path; `std::time::Instant` is NOT available on wasm32-unknown-unknown — keep clock
access behind a small trait so it can be swapped).

## Working directory and repository root
the repository root (git repo, branch main).

## Context files to read
- `PLAN.md`, `PROGRESS.md` (esp. assumptions A3, A8) in the repo.
- Java reference (read-only): `~/dev/projects/tnoodle-ref/tnoodle-lib/` (scrambles/src/main/java/.../scrambles/*.java,
  and tests in scrambles/src/test/java). JDK sources: `~/dev/projects/tnoodle-ref/jdk-src/java.base/...`.
- `fixtures/rng.json`, one example `fixtures/scrambles/222.json`.

## Allowed files (repo-relative)
`crates/tnoodle/**`, `Cargo.toml`, `Cargo.lock`.

## Forbidden
No commit/push; no installs (no `cargo install`, no new non-dev dependencies; `rustup` changes forbidden);
no sudo; no touching files outside the allowed list (PROGRESS.md/PLAN.md are mine); no deletes outside
crates/tnoodle; do not touch `~/dev/projects/tnoodle-ref`, other projects or services.
RAM is tight on this server: run EVERY cargo command through the queue wrapper, e.g.
`scripts/sb cargo test -p tnoodle` / `scripts/sb cargo clippy -p tnoodle --tests` (it limits memory and uses
-j 2). Never run cargo directly, never run several cargo commands in parallel. If the queue says
"all 3 slots busy; waiting...", wait.

## Verification commands
- `scripts/sb cargo test -p tnoodle` — all green.
- `scripts/sb cargo clippy -p tnoodle --tests` — no warnings in new code (best effort).
- `scripts/sb cargo fmt --all` (formatting only).

## Required final report
- Worker and outcome
- Files changed, and the public API you created (types/traits/functions, 1 line each) — later phases build on it
- Checks run with pass/fail counts
- Findings (any Java behaviour that was surprising), deviations from Java, blocked/denied actions, anything not verified
