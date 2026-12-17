# tnoodle-rs — rules for agents working in this repo

This is a standalone Rust port of TNoodle (WCA scrambler).


- Read PLAN.md and PROGRESS.md first. Java reference (read-only): ~/dev/projects/tnoodle-ref/tnoodle-lib (v0.20.1);
  JDK sources: ~/dev/projects/tnoodle-ref/jdk-src.
- Output must match fixtures/ exactly (see PROGRESS.md A8 for the deterministic vs upstream fixture sets).
- RAM is tight: run every cargo command as `scripts/sb cargo ...` (safe-build queue, -j 2). Never bare cargo,
  never several in parallel.
- No new non-dev dependencies without a reason in the report. No unsafe. Keep the lib wasm32-compatible.
- Do not commit; the manager commits on main. No push, no sudo.
