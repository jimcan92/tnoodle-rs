Worker: claude-backend-tnoodle-<n> / codex-backend-tnoodle; role: implementer
Project: tnoodle-rs. Phase 6: Pyraminx.

Read AGENTS.md, PLAN.md, PROGRESS.md (esp. A8: deterministic mode) first. Phases 1–5 are committed.

## Goal and acceptance criteria
1. Port from `~/dev/projects/tnoodle-ref/tnoodle-lib/scrambles/src/main/java/org/worldcubeassociation/tnoodle/puzzle/`:
   `PyraminxSolver.java` (pack/unpack, move tables built lazily once via OnceLock and identical to Java, pruning
   tables, `randomState(r)`, `search` with its move-randomisation `Random`, `solveIn`, `generateExactly`, tips
   handling) and `PyraminxPuzzle.java` (state model, `getSuccessorsByName` LinkedHashMap order, equals/hash,
   `wcaMinScrambleDistance = 6`, `MIN_SCRAMBLE_LENGTH`, `generateRandomMoves`, `solveIn`, names "pyram"/"Pyraminx").
   Skip SVG drawing (later phase; leave a TODO hook).
2. Solver move-order RNG (upstream: unseeded `new Random()` created per `solve` call):
   - deterministic mode (`ScrambleOptions.deterministic`): `JdkRandom::new(0x7e57)` created fresh per solve call,
     exactly as `harness/patches/02-pyraminx-seeded-solver-rng.patch`.
   - normal mode: a fresh entropy-seeded `JdkRandom` per call (reuse the core's entropy helper).
   Plumb the option through without changing the `Puzzle` trait's existing behaviour for other puzzles (check how
   phase 3 passed `deterministic` into min2phase; `solve_in` for the WCA distance check only needs existence).
3. Registry key `pyram`; CLI works.
4. Tests `tests/puzzle_pyram.rs`: deterministic set `fixtures/scrambles/pyram.json` EXACT (seeded + batch);
   upstream set `fixtures/upstream/scrambles/pyram.json`: the Rust scramble applied to the solved Pyraminx must
   equal the Java scramble applied to the solved Pyraminx (same state, tips included), and both have the same
   length rule (MIN_SCRAMBLE_LENGTH + unsolved tips).

## Allowed files
`crates/**`, `Cargo.toml`, `Cargo.lock`.

## Forbidden
No commit/push/installs/sudo; nothing outside allowed files (PROGRESS.md, PLAN.md, AGENTS.md, docs/, fixtures/,
harness/ are manager-owned). Every cargo command via `scripts/sb cargo ...`, one at a time.

## Verification
`scripts/sb cargo test --workspace`, `scripts/sb cargo clippy --workspace --tests`, `scripts/sb cargo fmt --all`.

## Report
Outcome; files changed; new public API (1 line each); N/N per fixture file; deviations from Java; anything not verified.
