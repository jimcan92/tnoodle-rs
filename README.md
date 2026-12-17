# tnoodle-rs

A Rust port of [TNoodle](https://github.com/thewca/tnoodle) (AGPL-3.0), the official WCA
scramble program. The scramble logic comes from
[tnoodle-lib](https://github.com/thewca/tnoodle-lib) v0.20.1 (GPL-3.0). Seeded scrambles and
SVG scramble images are checked byte-for-byte against the original Java output.

**Credit:** all algorithms, tables, scramble rules and drawing layouts are the work of the
TNoodle authors: Jeremy Fleischman, Chen Shuang (min2phase, threephase, sq12phase and the
small-puzzle solvers), Gregor Billing, Clément Gallet, Lucas Garron, Levi Gibson (fto3phase),
Luis J. Iáñez and the WCA Software Team. This repository is only a translation; see
[NOTICE](NOTICE). This is an unofficial port and is not endorsed by the WCA.

## What's included

- `crates/tnoodle`: the library. It covers every puzzle in the upstream registry: 222–777,
  333ni/444ni/555ni, 333fm, 444fast, pyram, skewb, minx, sq1, clock and fto, plus multi-blind,
  and SVG drawing for each of them.
- `crates/tnoodle-cli`: command-line scrambler.
- `crates/tnoodle-wasm`: wasm-bindgen build for browsers and Node, published on npm as
  [`@jimcan92/tnoodle-rs`](https://www.npmjs.com/package/@jimcan92/tnoodle-rs) (see `npm/README.md`).

```sh
cargo run --release -p tnoodle-cli -- --list
cargo run --release -p tnoodle-cli -- 333 --count 5
cargo run --release -p tnoodle-cli -- 333 --seed my-seed --svg
cargo run --release -p tnoodle-cli -- 333mbf --cubes 5
```

## Development

- `scripts/verify.sh`: runs the full test suite, then checks the CLI against the fixtures for
  every puzzle.
- `scripts/build-npm.sh`: builds the npm package `@jimcan92/tnoodle-rs` (browser + Node) into `npm/dist`.
- `scripts/sb <cmd>`: runs a build command with cargo limited to 2 jobs, and through a
  memory-capped `safe-build` queue if one is installed. Used on low-RAM machines.
- Regenerating the fixtures: `bash harness/gen-fixtures.sh`. This needs a JDK and a
  tnoodle-lib v0.20.1 checkout (`TNOODLE_LIB`).
- Plan and status: [PLAN.md](PLAN.md), [PROGRESS.md](PROGRESS.md).

## License

AGPL-3.0-or-later (see [LICENSE](LICENSE) and [NOTICE](NOTICE)), the same as TNoodle. The
ported tnoodle-lib code is GPL-3.0-derived and combined under GPLv3 §13.
