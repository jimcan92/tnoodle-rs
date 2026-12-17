Worker: codex-backend-tnoodle; role: implementer (follow-up to your Phase 1 work)
Project: tnoodle-rs. Phase 2: 2x2 (CubePuzzle + TwoByTwoSolver + TwoByTwoCubePuzzle).

Repo rules: read `AGENTS.md` (new), `PLAN.md`, `PROGRESS.md`. Your Phase 1 core is committed (b5192ab).

## Goal and acceptance criteria
Port, from `~/dev/projects/tnoodle-ref/tnoodle-lib/scrambles/src/main/java/org/worldcubeassociation/tnoodle/puzzle/`:
1. `CubePuzzle.java` — the generic NxN cube: `Face`, `CubeMove` (+ `toString` naming incl. wide/slice/rotation
   naming rules), image/sticker model, `slice`, `CubeState` (equals/hash, `getNormalized`/`isNormalized`,
   `getSuccessorsByName`, `getScrambleSuccessors` (`getSuccessorsWithinSlice`), `getCanonicalMovesByState`,
   `toTwoByTwoState`, `toFaceCube`), `getRandomOrientationMoves`, `getRandomMoveCount`, names
   ("2x2x2", "222", ...). Port it fully and generically for any size (later phases reuse it for 3x3..7x7 and
   the no-inspection variants); skip only SVG drawing / colour scheme / preferred size (leave a TODO hook).
2. `TwoByTwoSolver.java` — tables, `randomState(r)`, `solveIn`, `generateExactly`; tables built lazily once
   (`OnceLock`) and identical to Java.
3. `TwoByTwoCubePuzzle.java` — `wcaMinScrambleDistance = 4`, scramble length 11, custom `generateRandomMoves`
   and `solveIn`.
4. Register `222` in the registry so `registry::get("222")` works.
5. Tests: `tests/puzzle_222.rs` — every entry of `fixtures/scrambles/222.json` (seeded + batch) matches exactly,
   and `fixtures/upstream/scrambles/222.json` too (identical for 2x2). Use your common helper.
6. Bonus (only if it falls out of a faithful generic CubePuzzle): add tests for `555`, `666`, `777`
   (registry `CubePuzzle(5/6/7)`, random-turn scrambles via the default `generateRandomMoves`) against their
   fixtures. If they don't pass quickly, leave them for Phase 5 and say why in the report — do not hack.

Keep the Rust code structured like the Java (one module per Java file under e.g. `src/puzzle/`), with doc
comments naming the Java source. Performance: tests run with opt-level 2; keep generation per scramble fast.

## Working directory / repo root
the repository root

## Allowed files (repo-relative)
`crates/tnoodle/**`, `Cargo.toml`, `Cargo.lock`.

## Forbidden
No commit/push; no installs/new non-dev deps; no sudo; nothing outside the allowed list (PROGRESS.md, PLAN.md,
AGENTS.md, fixtures/, harness/ are manager-owned); don't touch ~/dev/projects/tnoodle-ref or other projects.
Every cargo command via `scripts/sb cargo ...`, one at a time.

## Verification commands
`scripts/sb cargo test -p tnoodle`, `scripts/sb cargo clippy -p tnoodle --tests`, `scripts/sb cargo fmt --all`.

## Required final report
- Worker and outcome; files changed; new public API (1 line each)
- Checks run with pass/fail counts (per fixture file: N/N matched)
- Findings, deviations from Java, blocked/denied actions, anything not verified
