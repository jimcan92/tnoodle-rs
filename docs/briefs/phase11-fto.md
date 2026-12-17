Worker: claude-backend-tnoodle-<n> / codex-backend-tnoodle; role: implementer
Project: tnoodle-rs. Phase 11: FTO (face-turning octahedron; in upstream's registry, not a WCA event).

Read AGENTS.md, PLAN.md, PROGRESS.md (A12) first.

## Goal and acceptance criteria
1. Port `~/dev/projects/tnoodle-ref/tnoodle-lib/fto3phase/src/main/java/levigibson/fto3phase/` (`FtoCubie` incl.
   `randomCube(Random)`, `FtoCoord`, `Util`, `Search`) with tables built once (OnceLock), identical to Java.
2. Port `FaceTurningOctahedronPuzzle.java` from `~/dev/projects/tnoodle-ref/tnoodle-lib/scrambles/src/main/java/org/worldcubeassociation/tnoodle/puzzle/`: state (image[8][9]), all 16 moves, `getSuccessorsByName`
   (upstream uses a java.util.HashMap — iteration order only matters if it reaches output; for the generic
   `solveIn` existence check it does not. If it does matter anywhere, use the core's Java HashMap-order helper),
   equals/hash, `wcaMinScrambleDistance` as upstream, `generateRandomMoves` (fto3phase solution of a random
   state), names "fto"/upstream long name. Skip SVG (TODO hook). Keep solver state per instance if Search keeps state.
3. Registry key `fto`; CLI works.
4. Tests: `fixtures/scrambles/fto.json` and `fixtures/upstream/scrambles/fto.json` EXACT (seeded + batch).
   Report table build time and memory.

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
