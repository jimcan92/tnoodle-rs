Worker: codex-backend-tnoodle; role: implementer (follow-up to your Phase 1–3 work)
Project: tnoodle-rs. Phase 4: 4x4 (threephase) + 444ni + 444fast.

Repo rules: read `AGENTS.md`, `PLAN.md`, `PROGRESS.md`. Phases 1–3 are committed.

## Goal and acceptance criteria
Port from `~/dev/projects/tnoodle-ref/tnoodle-lib/`:
1. `threephase/src/main/java/cs/threephase/` — all files needed by `Search.randomState(Random)`: `Util`,
   `Moves`, `Center1`, `Center2`, `Center3`, `Edge3`, `CenterCube`, `CornerCube`, `EdgeCube`, `FullCube`,
   `Search`, `Tools` (`Tools.r` static unseeded Random is unused by the scramble path — confirm and skip).
   threephase calls `cs.min2phase.Search` (probe-limited, non-WCA, `solution(facelet, 21, 1000000, 500, 0)`) for
   the final 3x3 stage: reuse your Phase 3 min2phase port (the base `Search`, without SearchWCA's clock) —
   it is deterministic, no virtual clock needed.
   Tables identical to Java, lazily built once (`OnceLock`). These tables are big in Java (Edge3 especially):
   measure peak RSS and build time in release; keep memory as close to Java's array sizes as possible (use the
   same compact element types — `int[]`/`char[]`/`byte[]` -> `i32`/`u16`/`i8`/`u8` as appropriate — and no
   per-entry boxing). Report both numbers. If a table needs more than ~1 GB, stop and report instead of
   continuing (server RAM is tight; tests run under a 2 GB cap).
2. `scrambles/.../puzzle/FourByFourCubePuzzle.java`, `NoInspectionFourByFourCubePuzzle.java`
   (`applyOrientation` with discardRedundantMoves=true; note 333ni already uses applyOrientation —
   share it), `FourByFourRandomTurnsCubePuzzle.java` (`444fast`).
3. Registry keys `444`, `444ni`, `444fast`.
4. Tests `tests/puzzle_444.rs`: `fixtures/scrambles/{444,444ni,444fast}.json` and
   `fixtures/upstream/scrambles/` versions — every seeded + batch entry EXACT (both sets are identical for 4x4;
   threephase is deterministic). If the 444 test is slow, mark the full-fixture test `#[ignore]` only if it takes
   more than ~2 minutes in the test profile, and keep a 10-seed subset un-ignored; report timings.
5. CLI: the new keys must work in `tnoodle-cli`.

## Working directory / repo root
the repository root

## Allowed files (repo-relative)
`crates/**`, `Cargo.toml`, `Cargo.lock`.

## Forbidden
No commit/push; no installs/new non-dev deps; no sudo; nothing outside the allowed list (PROGRESS.md, PLAN.md,
AGENTS.md, fixtures/, harness/, docs/ are manager-owned); don't touch ~/dev/projects/tnoodle-ref or other projects.
Every cargo command via `scripts/sb cargo ...`, one at a time. For a memory measurement use
`/usr/bin/env time -v` if present or `/proc/self/status` VmHWM from inside a test/bench binary.

## Verification commands
`scripts/sb cargo test -p tnoodle` (and `-- --ignored` for any ignored full-fixture test, once),
`scripts/sb cargo build --release -p tnoodle-cli` then `target/release/tnoodle-cli 444 --seed tnoodle-rs-0`,
`scripts/sb cargo clippy --workspace --tests`, `scripts/sb cargo fmt --all`.

## Required final report
- Worker and outcome; files changed; new public API (1 line each)
- Checks with pass/fail counts per fixture file (N/N), table build time, peak RSS, time per scramble
- Findings, deviations from Java, blocked/denied actions, anything not verified
