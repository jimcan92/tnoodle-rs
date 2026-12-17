Worker: codex-backend-tnoodle; role: implementer (follow-up to your Phase 1–2 work)
Project: tnoodle-rs. Phase 3: 3x3 and its variants (OH, BLD = 333ni, FMC = 333fm) + a small CLI crate.

Repo rules: read `AGENTS.md`, `PLAN.md`, `PROGRESS.md` (esp. A8 deterministic mode). Phases 1–2 are committed.

## Goal and acceptance criteria
Port from `~/dev/projects/tnoodle-ref/tnoodle-lib/`:
1. `min2phase/src/main/java/cs/min2phase/` — `Util`, `CubieCube`, `CoordCube`, `Search`, `SearchWCA`, `Tools`
   (only what scramble generation needs: `randomCube(Random)`/state helpers, facelet conversion, verify).
   Tables must be identical to Java and built lazily once (`OnceLock`); keep the init cost reasonable
   (report the table-build time with opt-level 2 and release).
   `SearchWCA` timing: the wall-clock checks (`System.currentTimeMillis() - startTime >= (solution == null ?
   probeMax : probeMin)` in `initPhase2Pre`) go through the core `Clock` abstraction:
   - deterministic mode (`ScrambleOptions.deterministic = true`): virtual clock exactly like
     `harness/patches/01-min2phase-virtual-clock.patch` (reset at `solution()`, `++ticks` per `initPhase2Pre`
     check, compare `ticks - 0 >= limit`).
   - normal mode: real milliseconds since `solution()` start (std `Instant` on native; keep it swappable for
     wasm in phase 13 — e.g. a `cfg(target_arch = "wasm32")` fallback that is clearly marked TODO).
2. `scrambles/.../puzzle/ThreeByThreeCubePuzzle.java` (constants: max length 21, timeout 60 s, timemin 200 ms,
   axis restrictions, `solveIn` via min2phase, "Error 7" => None; `TNOODLE_333_MIN_DISTANCE` env override may be
   skipped — document), `NoInspectionThreeByThreeCubePuzzle.java` (random orientation via
   `getRandomOrientationMoves`, `applyOrientation`), `ThreeByThreeCubeFewestMovesPuzzle.java` (R' U' F padding,
   axis restrictions, retry logic exactly as Java).
3. Registry keys `333`, `333ni`, `333fm` (OH has no separate key upstream: document that 333oh = 333).
4. Tests `tests/puzzle_333.rs` (and/or per key):
   - deterministic mode vs `fixtures/scrambles/{333,333ni,333fm}.json`: every seeded + batch entry EXACT.
   - normal mode vs `fixtures/upstream/scrambles/{333,333ni,333fm}.json`: for the first ~10 seeds each (keep
     runtime sane: normal mode spends ≥200 ms per scramble), the Rust scramble must reach exactly the same cube
     state as the Java scramble (apply both to solved `CubeState` and compare with orientation taken into
     account as Java's `equals` does), be ≤ 21 moves for 333 (FMC: starts with "R' U' F" and ends with
     "R' U' F"), and match the string exactly when Java's matches.
   - port the relevant upstream tests in `scrambles/src/test/java/.../puzzle/NoInspectionThreeByThreeTest.java` and
     `ThreeByThreeCubeFewestMovesTest.java` if they are deterministic.
5. New crate `crates/tnoodle-cli` (add to workspace members): `tnoodle-cli <puzzle-key> [--seed S] [--count N]
   [--deterministic]` prints one scramble per line; `tnoodle-cli --list` prints keys and long names. No deps
   (hand-rolled arg parsing).

## Working directory / repo root
the repository root

## Allowed files (repo-relative)
`crates/**`, `Cargo.toml`, `Cargo.lock`.

## Forbidden
No commit/push; no installs/new non-dev deps; no sudo; nothing outside the allowed list (PROGRESS.md, PLAN.md,
AGENTS.md, fixtures/, harness/, docs/ are manager-owned); don't touch ~/dev/projects/tnoodle-ref or other projects.
Every cargo command via `scripts/sb cargo ...`, one at a time.

## Verification commands
`scripts/sb cargo test -p tnoodle`, `scripts/sb cargo build --release -p tnoodle-cli`,
`target/release/tnoodle-cli 333 --seed tnoodle-rs-0 --deterministic` (must equal fixtures/scrambles/333.json
seed tnoodle-rs-0), `scripts/sb cargo clippy --workspace --tests`, `scripts/sb cargo fmt --all`.

## Required final report
- Worker and outcome; files changed; new public API (1 line each)
- Checks with pass/fail counts per fixture file (N/N matched), table-build time, avg time per scramble
- Findings, deviations from Java, blocked/denied actions, anything not verified
