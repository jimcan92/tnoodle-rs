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
`registry::get(key)` returns `Result<Box<dyn DynPuzzle>, Error>`; all 17 registered
keys currently return `NotYetPorted`, and unrecognized keys return `UnknownPuzzle`.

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

Native unseeded generation creates a new SHA1PRNG using std's OS-seeded
`RandomState` and system time. Unlike Java's persistent per-puzzle RNG, each call
gets a fresh seed. On wasm32 it returns `EntropyUnavailable`; the host must
provide entropy through an explicitly seeded RNG. Seeded code uses no time,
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
- SVG/color/drawing functionality belongs in a later drawing module.

Tests in `tests/common/mod.rs` load both fixture families. Later phases can call
`common::assert_puzzle(name, &puzzle, state_equivalence_assertion)` from one test.
Patched fixtures and unaffected upstream puzzles compare exact strings;
upstream 333*/pyram/skewb use the supplied state-equivalence assertion (A8).
The loader retains SVG cases for the drawing phase.

Run every cargo command through the repository queue wrapper:

```sh
scripts/sb cargo test -p tnoodle
scripts/sb cargo clippy -p tnoodle --tests
scripts/sb cargo fmt --all
```
