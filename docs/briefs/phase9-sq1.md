Worker: claude-backend-tnoodle-<n> / codex-backend-tnoodle; role: implementer
Project: tnoodle-rs. Phase 9: Square-1.

Read AGENTS.md, PLAN.md, PROGRESS.md (A12: watch for solver state kept between scrambles) first.

## Goal and acceptance criteria
1. Port `~/dev/projects/tnoodle-ref/tnoodle-lib/sq12phase/src/main/java/cs/sq12phase/` (`FullCube` incl.
   `randomCube(Random)`, `Shape`, `Square`, `Search` with `INVERSE_SOLUTION`; skip SearchTest and the
   unused static `FullCube.r` unless the scramble path uses it — check) with tables built once (OnceLock),
   identical to Java.
2. Port `SquareOnePuzzle.java` from `~/dev/projects/tnoodle-ref/tnoodle-lib/scrambles/src/main/java/org/worldcubeassociation/tnoodle/puzzle/`: state model, move parsing "(x,y)" and "/", `wcaCostsByMove` /
   slashability costs, `getMoveCost`, successors in LinkedHashMap order, `getScrambleSuccessors`,
   `wcaMinScrambleDistance = 11`, `solveIn` (whatever upstream uses — check), `generateRandomMoves`
   (sq12phase solution of a random state, INVERSE), names "sq1"/"Square-1". Skip SVG (TODO hook).
   Upstream keeps one Search per puzzle per thread: if Search keeps state between calls, keep it per instance like
   phase 4 did for threephase.
3. Registry key `sq1`; CLI works.
4. Tests: `fixtures/scrambles/sq1.json` and `fixtures/upstream/scrambles/sq1.json` EXACT (seeded + batch).
   Port deterministic parts of `scrambles/src/test/java/.../puzzle/SquareOnePuzzleTest.java`.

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
