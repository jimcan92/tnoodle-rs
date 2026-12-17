# Shared core

This crate ports the non-drawing core of tnoodle-lib v0.20.1 and the JDK 17
Random/SUN SHA1PRNG algorithms. Runtime dependencies: none. Unsafe code is forbidden.

Implement `scrambles::PuzzleState` with immutable `Clone + Eq + Hash` states,
the upstream `java_hash_code`, an ordered `successors_by_name` list, and a
`solved_state` retaining puzzle parameters (for example cube size). Override
normalization, move costs, canonical moves or scramble successors where the
Java puzzle does. Move names must be unique; preferred aliases appear first.
Rust hashing is for membership; Java hashing is for observable iteration order.

Implement `scrambles::Puzzle` with its associated state, names, move count and
solved state. Specialized solvers override `solve_in`; custom scramblers override
`generate_random_moves`. Both generation hooks receive `&ScrambleOptions`.
`generate_random_moves` returns `PuzzleStateAndGenerator<State>` and must honor
the supplied RNG. Never recreate the RNG inside a batch.

`DynPuzzle` is blanket implemented for every `Puzzle`. Its object-safe methods
are `generate_seeded_scramble`, `generate_seeded_scrambles`, their `_with`
variants accepting options, `generate_wca_scramble(rng, options)` and
`generate_scramble`. Import `DynPuzzle` for seeded methods on a concrete puzzle;
use `Puzzle::generate_wca_scramble` to disambiguate if both traits are imported.
`registry::get(key)` returns `Result<Box<dyn DynPuzzle>, Error>`; the 17 registered
keys include implementations for `222`, `555`, `666`, and `777`; the other keys
return `NotYetPorted`, and unrecognized keys return `UnknownPuzzle`.

`ScrambleOptions::default()` selects upstream behavior. Later solvers must use
`deterministic: true` to select `VirtualClock` (one `tick()` at each
`initPhase2Pre`) and `JdkRandom::new(0x7e57)` for Pyraminx/Skewb solver RNGs.
`Clock` permits host clocks without putting `Instant` into portable solver code.
The shared core itself needs no clock for seeded generation.

`JavaRandom` is object safe. `JdkRandom::new(i64)` scrambles the seed as Java does;
`Sha1Prng::seeded(&[u8])` corresponds to setting the seed before first use.
`set_seed` supplements an existing SHA1PRNG state. `next_bytes` dispatches to the
SUN byte stream for SHA1PRNG, rather than the default Random int-to-byte packing.
Invalid RNG bounds and bit counts panic. This is a compatibility implementation,
not a cryptographic randomness API.

Unseeded generation creates a new SHA1PRNG per call from `tnoodle::host`: the
installed entropy hook, else (native) std's OS-seeded `RandomState` and system
time. Non-deterministic min2phase searches use the installed millisecond-clock
hook, else (native) `Instant`. On wasm32 without hooks these calls return
`EntropyUnavailable` / `ClockUnavailable` (no silent deterministic fallback);
`tnoodle-wasm` installs both hooks. Seeded deterministic code uses no time,
filesystem access, or threads.

Compatibility details and limits:

- `AlgorithmBuilder` implements both upstream modes, including canonical
  redundancy checks even in `NoMerging`. Algorithm splitting retains Java's
  surprising leading-empty-token and ASCII-whitespace behavior.
- Pure rotations in canonical mode return an explicit invariant error instead
  of upstream `appendMove` deleting the first move or attempting to apply null.
  Redundancy checks still recognize them. Invalid moves are transactional; preceding valid
  moves in `append_algorithm` remain applied, as in Java.
- The fringe solver uses the same expansion, tie alternation, pruning and cost
  rules. It reconstructs weighted paths with a sparse chain instead of Java's
  cost-indexed array (which assumes unit-cost steps on the scrambled side).
  Solution strings may differ; reachability is the contract. Canonical moves
  must be reversible and have nonnegative costs. Minimum WCA distance above 2
  requires a puzzle-specific solver, as upstream does.
- Java move-map ordering preserves hash spreading, insertion chains, load-factor
  resizes and early collision resizes. Treeified buckets (9 colliding entries
  at capacity >= 64) explicitly panic; such puzzles must override ordered
  canonical/scramble successors. Arbitrary Java object identity tie-breaking
  cannot be inferred from a Rust state. This limitation needs checking during
  each puzzle port.
- Empty successor sets return `NoScrambleSuccessor` rather than Java's assertion
  or null-related failure. An impossible WCA distance can still loop indefinitely,
  matching upstream; puzzle implementations must supply feasible parameters.
- Drawing (SVG, colour schemes) is described under "SVG drawing (Phase 14)" below.

Tests in `tests/common/mod.rs` load both fixture families. Later phases can call
`common::assert_puzzle(name, &puzzle, state_equivalence_assertion)` from one test.
Patched fixtures and unaffected upstream puzzles compare exact strings;
upstream 333*/pyram/skewb use the supplied state-equivalence assertion (A8).
The loader retains SVG cases for the drawing phase.

## Cubes (Phase 2)

`puzzle::cube` ports `CubePuzzle.java` for sizes 2–11, including slice turns,
wide-move/rotation notation, exact sticker equality and Java deep hashing,
BLD-corner normalization, ordered successors, 24 orientation choices, and
conversion to 2x2 coordinates or a 3x3 URFDLB facelet string. `CubeState` owns an
immutable flat sticker image in R/U/F/L/D/B order; its normalization cache does
not participate in equality or hashing. `CubeMove::name(size)` returns `None`
for unnamed rotations. Inner-only slice ranges can be applied with
`CubeState::apply_move`, but have no string notation in upstream.

`TwoByTwoSolver` builds immutable move/pruning tables through `OnceLock`.
`random_state`, `solve_in` and `generate_exactly` use the original coordinate
system and exhaustive ergonomic-cost selection, including first-found ties.
`tables()` exposes the immutable tables, and `pack_perm`, `unpack_perm`,
`pack_orient`, `unpack_orient` expose coordinate conversion for later ports.
`TwoByTwoCubePuzzle` generates 11-move scrambles and rejects states within three
moves of solved. `555`/`666`/`777` use the generic random-turn generator unchanged.
Both fixture families match exact seeded and batch strings for all four keys.
Regression tests also compare all four solver-table fingerprints against the
upstream Java build; the small read-only Java oracle is retained under
`harness/oracles/` (repo root) for reproducibility and is not needed to run Cargo tests.

Additional boundary behavior: degenerate size-0/1 puzzles are rejected instead
of exposing Java's unusable edge cases. Images are shape/color checked, but
physical solvability is the caller's responsibility, as upstream. Solver
coordinates are checked; negative bounds return no solution, and exact lengths
20 or greater return an error instead of Java's fixed-array failure. Large
`solve_in` upper bounds still accept short solutions.

## SVG drawing (Phase 14)

`svglite` ports tnoodle-lib's tiny SVG DOM (one `Element` type with `svg`,
`group`, `path`, `rectangle`, `ellipse`/`circle`, `text` constructors, plus
`Transform`, `Color`, `Dimension`, `Point2D`). Output is byte-identical to Java:
attribute/style maps are `java::JavaHashMap` (JDK 17 iteration order, including
resizes and `new HashMap<>(other)` pre-sizing) and numbers print with
`java::java_double_to_string`, a port of JDK 17 `FloatingDecimal` (not Rust's
shortest representation; e.g. `1.0E23` prints `9.999999999999999E22`). Its unit
test checks 8000+ values produced by `harness/oracles/DoubleToStringOracle.java`.

Drawing API on `Puzzle` (and object-safe on `DynPuzzle`):
`default_color_scheme()`, `face_names()` (sorted), `parse_color_scheme(&str)`,
`preferred_size()`, `preferred_size_within(max_w, max_h)`,
`draw_scramble(scramble, Option<&ColorScheme>) -> Svg` and
`draw_scramble_svg(scramble) -> String` (= Java `drawScramble(s, null).toString()`).
Puzzles implement three hooks (`default_color_scheme`, `preferred_size`,
`draw_state`); the defaults return `Error::NotYetDrawable` (kept for puzzles
added later). All 17 registry keys draw (cubes in 14a; pyram, skewb, minx,
sq1, clock, fto in 14b), byte-identical to the fixtures.

Megaminx caveat: upstream iterates a `HashMap<Face, Path>` whose enum keys
hash by JVM identity hash, so the order of the 12 face groups in Java's SVG
depends on the JVM run (same elements, different order). The port uses the
order of every fixture SVG (DR, B, DBL, U, BL, R, L, DL, F, BR, DBR, D);
`harness/oracles/SvgOracle.java` run in another JVM context produced another
order, with otherwise identical elements.

Extra reference data: `harness/oracles/SvgOracle.java` draws the solved state
and 20 random walks per key; `svg_others::svg_oracle_file` (ignored, needs
`TNOODLE_SVG_ORACLE=<file>`) compares them (see the file header).
Java's `parseColorScheme` returns `null` on bad input; here that is
`Error::InvalidColorScheme`. Colours parsed from hex have alpha 0, as in Java.

CLI: `tnoodle-cli <key> --seed S --svg` prints each scramble followed by its SVG.

## Testing (Phase 15b)

Besides the fixture tests (exact seeded output vs. upstream Java), the suite
ports every upstream tnoodle-lib JUnit test and adds property and thread tests:

- `tests/junit_scrambles.rs`: `HugeScrambleTest`, `AlgorithmBuilderTest`,
  `NoInspectionThreeByThreeTest`, `NoInspectionFiveByFiveTest`,
  `SquareOnePuzzleTest`, `ThreeByThreeCubeFewestMovesTest` (one module per
  Java class, one snake_case function per `@Test`). `benchmarking` is ignored.
- `tests/junit_fto3phase.rs`: `FtoCubieTest`. The master seed is fixed;
  `TNOODLE_TEST_SEED=<i64>` replaces it (upstream: `-Dtest.seed`).
- `tests/junit_scrambleanalysis.rs` (needs `--features analysis`):
  `ScrambleProviderTest`, `CubeTestTest`, `CubeHelperTest`, `DistributionTest`,
  `MathUtilsTest`, `StringUtilsTest`, checks of the commons-math3 port, and two
  ignored statistical runs over 6500 random-state 3x3x3 scrambles.
- `tests/properties.rs`: one test per registry key over 25-300 seeds: the
  scramble applies, its inverse returns to solved, its length/shape follows the
  upstream generator (333 <= 21 moves, ni reorientation tails, 333fm
  `R' U' F` padding, random-turn counts, pyram tips, sq1 slashes, minx lines,
  clock order), seeded generation repeats, and SVGs are well-formed XML.
- `tests/threads.rs`: all 17 puzzles from 51 threads released together
  (cold solver tables), one instance shared by several threads, and
  `registry::get` per thread; seeded results equal the single-thread ones.

Upstream randomness (`SecureRandom`) is replaced by seeded streams, so every
failure is reproducible. Tests that cannot be ported 1:1: the GWT `@Export`
half of `testNames`, and `testThreads`' `LockHolder` (Rust callers do not lock
puzzles).

### Scramble analysis (`analysis` feature)

`tnoodle::analysis` ports tnoodle-lib's `scrambleanalysis` module: piece
orientation/position/parity helpers on `toFaceCube` strings (`cube_helper`),
the chi-squared and binomial randomness tests (`cube_test`), expected
distributions (`statistics::distribution`), and the commons-math3 pieces they
need (`statistics::inference`). It is off by default (no extra code in the
library or the wasm build) and has no dependencies.

```rust
use tnoodle::{analysis::{cube_test, scramble_provider}, puzzle::ThreeByThreeCubePuzzle,
              scrambles::ScrambleOptions};
let opts = ScrambleOptions { deterministic: true };
let scrambles = scramble_provider::generate_seeded_wca_scrambles(
    &ThreeByThreeCubePuzzle, "my-seed", 6500, &opts)?;
let states = scramble_provider::convert_to_cube_states(&scrambles)?;
println!("{}", cube_test::test_scrambles_report(&states)?);
```

```sh
scripts/sb cargo test --workspace                       # default features
scripts/sb cargo test -p tnoodle --features analysis    # + scrambleanalysis tests
# statistical runs (6500 scrambles; deterministic ~30 s, normal mode ~22 min) and benchmarking (~7 min):
scripts/sb cargo test -p tnoodle --release --features analysis -- --ignored
```

Run every cargo command through the repository queue wrapper:

```sh
scripts/sb cargo test -p tnoodle
scripts/sb cargo clippy -p tnoodle --tests
scripts/sb cargo fmt --all
```
