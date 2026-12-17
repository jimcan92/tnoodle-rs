Worker: claude-backend-tnoodle-<n> / codex-backend-tnoodle; role: implementer
Project: tnoodle-rs. Phase 10: Clock.

Read AGENTS.md, PLAN.md, PROGRESS.md first.

## Goal and acceptance criteria
1. Port `ClockPuzzle.java` from `~/dev/projects/tnoodle-ref/tnoodle-lib/scrambles/src/main/java/org/worldcubeassociation/tnoodle/puzzle/`: `turns`, pin/move model (`moves` matrix), ClockState (posit[18],
   rightSideUp, `getSuccessorsByName` in LinkedHashMap order incl. y2/x2-style rotation moves as upstream,
   equals/hash), `getRandomMoveCount`, `generateRandomMoves` (r.nextInt(12)-5 per dial, "y2", trimmed string —
   exact Java formatting), generic `solveIn` for the WCA distance check, names "clock"/"Clock".
   Skip SVG (TODO hook).
2. Registry key `clock`; CLI works.
3. Tests: `fixtures/scrambles/clock.json` and `fixtures/upstream/scrambles/clock.json` EXACT (seeded + batch).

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
