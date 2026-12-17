Worker: claude-backend-tnoodle-<n> / codex-backend-tnoodle; role: implementer
Project: tnoodle-rs. Phase 8: Megaminx (Pochmann-style scrambles).

Read AGENTS.md, PLAN.md, PROGRESS.md first. Earlier phases are committed.

## Goal and acceptance criteria
1. Port `MegaminxPuzzle.java` from `~/dev/projects/tnoodle-ref/tnoodle-lib/scrambles/src/main/java/org/worldcubeassociation/tnoodle/puzzle/`: `Face` enum, MegaminxState (image model, all turn
   functions incl. the "++"/"--" Pochmann moves, U/U' etc., `getSuccessorsByName` in LinkedHashMap order,
   `getScrambleSuccessors` / pochmannFaceNames where used, normalisation, equals/hash), `getRandomMoveCount`,
   `generateRandomMoves` (7 lines of 10 R/D moves + U/U', joined with "\n" exactly as Java), names
   ("minx", "Megaminx"). `generateWcaScramble` still runs the generic `solveIn(wcaMinScrambleDistance - 1)`
   check, so state successors/normalisation must be correct (existence only).
   Skip SVG drawing (TODO hook) but keep the geometry constants you need for state, if any.
2. Registry key `minx`; CLI prints the multi-line scramble as-is.
3. Tests: `fixtures/scrambles/minx.json` and `fixtures/upstream/scrambles/minx.json` EXACT (seeded + batch;
   strings contain "\n"). Add a few state tests (e.g. a move applied 5 times = identity, R++ x5 = identity).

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
