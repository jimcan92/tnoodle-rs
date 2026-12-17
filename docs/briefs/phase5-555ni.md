Worker: claude-backend-tnoodle-<n> / codex-backend-tnoodle; role: implementer
Project: tnoodle-rs. Phase 5: finish 5x5–7x7 — add 555ni (5x5x5 no inspection). 555/666/777 already pass.

Read AGENTS.md, PLAN.md, PROGRESS.md first. Phases 1–4 are committed.

## Goal and acceptance criteria
1. Port `~/dev/projects/tnoodle-ref/tnoodle-lib/scrambles/src/main/java/org/worldcubeassociation/tnoodle/puzzle/NoInspectionFiveByFiveCubePuzzle.java`
   exactly. NOTE: its `applyOrientation` differs from the 333ni/444ni one (it pops the last scramble turn
   while `isRedundant(firstReorientMove)`); compare both Java versions carefully and share code only where the
   behaviour is identical. `getRandomOrientationMoves(size / 2)`, random-turn base scramble from CubePuzzle(5).
2. Registry key `555ni`.
3. Test `tests/puzzle_555ni.rs` (or extend puzzle_large_cubes.rs): `fixtures/scrambles/555ni.json` and
   `fixtures/upstream/scrambles/555ni.json`, every seeded + batch entry EXACT.
4. Full workspace tests stay green; CLI shows 555ni.

## Allowed files
`crates/**`, `Cargo.toml`, `Cargo.lock`.

## Forbidden
No commit/push/installs/sudo; nothing outside allowed files (PROGRESS.md, PLAN.md, AGENTS.md, docs/, fixtures/,
harness/ are manager-owned). Every cargo command via `scripts/sb cargo ...`, one at a time.

## Verification
`scripts/sb cargo test --workspace`, `scripts/sb cargo clippy --workspace --tests`, `scripts/sb cargo fmt --all`.

## Report
Outcome; files changed; N/N per fixture file; deviations from Java; anything not verified.
