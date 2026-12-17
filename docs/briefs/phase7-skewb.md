Worker: claude-backend-tnoodle-<n> / codex-backend-tnoodle; role: implementer
Project: tnoodle-rs. Phase 7: Skewb.

Read AGENTS.md, PLAN.md, PROGRESS.md (A8 deterministic mode, A12) first. Earlier phases are committed; Pyraminx
(phase 6) solved the same "unseeded solver RNG" problem — follow its design.

## Goal and acceptance criteria
1. Port `SkewbSolver.java` (tables lazily once via OnceLock, identical to Java; `randomState(r)`, `search` with
   the move-randomising Random, `solveIn`, `generateExactly`) and `SkewbPuzzle.java` (state, successors in
   LinkedHashMap order, equals/hash, `wcaMinScrambleDistance = 7`, `MIN_SCRAMBLE_LENGTH`, generateRandomMoves,
   solveIn, names) from `~/dev/projects/tnoodle-ref/tnoodle-lib/scrambles/src/main/java/org/worldcubeassociation/tnoodle/puzzle/`. Skip SVG drawing (TODO hook).
2. Solver RNG: deterministic mode = fresh `JdkRandom::new(0x7e57)` per solve call
   (`harness/patches/03-skewb-seeded-solver-rng.patch`); normal mode = fresh entropy-seeded JdkRandom per call.
3. Registry key `skewb`; CLI works.
4. Tests: `fixtures/scrambles/skewb.json` EXACT (seeded + batch); `fixtures/upstream/scrambles/skewb.json`:
   same resulting puzzle state as the Java string and same length (MIN_SCRAMBLE_LENGTH).

## Allowed files
`crates/**`, `Cargo.toml`, `Cargo.lock`.

## Forbidden
No commit/push/installs/sudo; nothing outside allowed files (PROGRESS.md, PLAN.md, AGENTS.md, docs/, fixtures/,
harness/ are manager-owned). Every cargo command via `scripts/sb cargo ...`, one at a time.

## Verification
`scripts/sb cargo test --workspace`, `scripts/sb cargo clippy --workspace --tests`, `scripts/sb cargo fmt --all`,
`scripts/sb cargo build --release -p tnoodle-cli` and the new key with `--seed tnoodle-rs-0` (`--deterministic`
where relevant) equals the fixture's first entry.

## Report
Outcome; files changed; new public API (1 line each); N/N per fixture file; deviations from Java; anything not verified.
