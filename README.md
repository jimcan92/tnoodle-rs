# tnoodle-rs

A Rust port of [TNoodle](https://github.com/thewca/tnoodle), the official WCA
scramble program (scramble logic from
[tnoodle-lib](https://github.com/thewca/tnoodle-lib) v0.20.1). Seeded scrambles
are checked byte-for-byte against the original Java output.

All credit for the algorithms goes to the TNoodle authors (Jeremy Fleischman,
Chen Shuang, Gregor Billing, Clément Gallet, Lucas Garron, Levi Gibson and the
WCA Software Team). See [NOTICE](NOTICE).

License: AGPL-3.0-or-later (see LICENSE and NOTICE).

- Plan: [PLAN.md](PLAN.md) · Status: [PROGRESS.md](PROGRESS.md)
- Build/test on coe-server: `scripts/sb cargo test` (queued, memory-capped, `-j 2`)
- Regenerate fixtures: `scripts/sb bash harness/gen-fixtures.sh` (needs a JDK)
