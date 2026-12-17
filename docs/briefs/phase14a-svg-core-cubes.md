Worker: claude-backend-tnoodle-<n> / codex-backend-tnoodle; role: implementer
Project: tnoodle-rs. Phase 14a (extra): SVG drawing — svglite port, colour schemes, and all NxN cube drawings.

Read AGENTS.md, PLAN.md, PROGRESS.md first. Phases 1–13 are committed.

## Goal and acceptance criteria
1. Port `~/dev/projects/tnoodle-ref/tnoodle-lib/svglite/src/main/java/org/worldcubeassociation/tnoodle/svglite/`
   (Svg, Element, Group, Path (+ PathIterator), Rectangle, Circle, Ellipse, Text, Transform, Color, Dimension,
   Point2D, ...) to `crates/tnoodle/src/svglite/`. Serialisation (`toString`) must be byte-identical:
   - `Element.attributes` / `style` are `java.util.HashMap<String,String>` -> iteration order = Java HashMap order
     (use/extend the core `java_string_map_order` helper; mind resize growth with insertion count and copy
     constructors `new HashMap<>(other)` which re-size from the source size).
   - Numbers are printed with Java `String.valueOf(double)` / `Double.toString` **as implemented in JDK 17**
     (`jdk.internal.math.FloatingDecimal`, NOT the shortest-repr algorithm Rust uses; JDK 17 sometimes emits extra
     digits). Port `FloatingDecimal.toJavaFormatString` (+ needed parts of `FDBigInteger`) from
     `~/dev/projects/tnoodle-ref/jdk-src/java.base/jdk/internal/math/` into e.g. `src/java/double_to_string.rs`, with
     unit tests (1.0 -> "1.0", 0.001 -> "0.001", 1.0E-4, 1.0E7, 99.99999999999999, -0.0, NaN, Infinity, and
     a few hundred values taken from the SVG fixtures).
   - Java `Math.sin/cos/sqrt/atan2`: use Rust f64 methods first; if a fixture mismatch traces back to a 1-ulp trig
     difference, report it with the exact value instead of hacking around it.
2. `Puzzle` drawing API: `default_color_scheme()` (HashMap order where it matters), `get_face_names()` (sorted),
   `parse_color_scheme(&str)`, `get_preferred_size()`, `draw_scramble(scramble, Option<color scheme>) -> Svg`
   matching `Puzzle.drawScramble` (Java passes `null` colour scheme in the fixtures = default scheme).
   Add it to `DynPuzzle` (e.g. `draw_scramble_svg(scramble) -> Result<String, Error>`), returning
   "not yet drawable" for puzzles done in 14b.
3. Implement `CubePuzzle` drawing (`drawScramble`, `getPreferredSize`, colour scheme, sticker layout) so every
   cube key draws: 222, 333, 444, 444fast, 555, 666, 777, 333ni, 444ni, 555ni, 333fm.
4. Tests `tests/svg_cubes.rs`: for each of those keys, every `svg` entry in `fixtures/scrambles/<key>.json`
   (and the upstream set) — `draw(scramble)` == fixture `svg` byte for byte.
5. CLI: `tnoodle-cli <key> --seed S --svg` prints scramble then SVG (or a separate `draw` subcommand; your choice,
   document it).

## Allowed files
`crates/**`, `Cargo.toml`, `Cargo.lock`.

## Forbidden
No commit/push/installs/sudo; nothing outside allowed files (PROGRESS.md, PLAN.md, AGENTS.md, docs/, fixtures/,
harness/, scripts/ are manager-owned). Every cargo/wasm-pack command via `scripts/sb ...`, one at a time.
If you need more SVG reference data, write a Java oracle under crates/tnoodle/tests/reference/ and run it with the
JDK at ~/.local/opt/jdk-17* against harness/build/classes-upstream (through `scripts/sb`).

## Verification
`scripts/verify.sh`, `scripts/sb cargo clippy --workspace --tests`, `scripts/sb cargo fmt --all`; wasm build from
phase 13 must still build (`scripts/sb cargo build -p tnoodle --target wasm32-unknown-unknown`).

## Report
Outcome; files changed; new public API; N/N SVGs per fixture file; deviations; anything not verified.
