Worker: claude-backend-tnoodle-<n> / codex-backend-tnoodle; role: implementer
Project: tnoodle-rs. Phase 14b (extra): SVG drawing for pyram, skewb, minx, sq1, clock, fto; expose in wasm.

Read AGENTS.md, PLAN.md, PROGRESS.md first. Phase 14a (svglite, Java double formatting, cube drawings) is committed;
reuse it.

## Goal and acceptance criteria
1. Port each puzzle's drawing code exactly (`drawScramble`, `getPreferredSize`, default colour scheme, geometry
   constants, helper path builders) from
   `~/dev/projects/tnoodle-ref/tnoodle-lib/scrambles/src/main/java/org/worldcubeassociation/tnoodle/puzzle/`:
   PyraminxPuzzle, SkewbPuzzle, MegaminxPuzzle (note `HashMap<Face, Path>` — enum keys hash by identity in Java;
   check whether that iteration order reaches the output and, if it does, report it), SquareOnePuzzle, ClockPuzzle,
   FaceTurningOctahedronPuzzle.
2. Tests `tests/svg_others.rs`: every `svg` entry in both fixture sets for those 6 keys, byte for byte. The manager
   already generated all fixtures (SVGs included) twice in separate JVMs with identical output, so identity-hash
   order does not reach the SVG text; it must match exactly.
3. wasm: add `drawScramble(key, scramble)` -> SVG string to `crates/tnoodle-wasm`, extend the node smoke test and the
   demo page (show the image under each scramble).

## Allowed files
`crates/**`, `Cargo.toml`, `Cargo.lock`.

## Forbidden
Same as earlier phases: no commit/push/installs/sudo; manager-owned files untouched; every cargo/wasm-pack command
via `scripts/sb ...`, one at a time.

## Verification
`scripts/verify.sh`, wasm build + node smoke test (see crates/tnoodle-wasm/README.md), clippy, fmt.

## Report
Outcome; files changed; N/N SVGs per fixture file; wasm size change; deviations; anything not verified.
