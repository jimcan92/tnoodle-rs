#!/usr/bin/env bash
# Manager verification after each phase: scope, full test run, CLI vs fixtures for every ported key.
set -uo pipefail
cd "$(dirname "$0")/.."
echo "== files changed outside crates/ and Cargo.*:"; git status --short | grep -v " crates/\| Cargo\.\|docs/briefs/\|PROGRESS.md\|scripts/" || echo "   none"
echo "== tests:"; scripts/sb cargo test --workspace 2>&1 | tee "${TMPDIR:-/tmp}/tnoodle-verify-test.log" | grep -E "^test result" | awk '{p+=$4; f+=$6} END {print "   passed", p, "failed", f}'
grep -E "FAILED|panicked" "${TMPDIR:-/tmp}/tnoodle-verify-test.log" | head -5
scripts/sb cargo build --release -p tnoodle-cli >/dev/null 2>&1 || echo "   CLI BUILD FAILED"
echo "== CLI seed tnoodle-rs-0 (deterministic) vs fixtures:"
for k in $(./target/release/tnoodle-cli --list | grep -v "not yet ported" | cut -f1); do
  exp=$(python3 -c "import json;print(json.load(open('fixtures/scrambles/$k.json'))['seeded'][0]['scramble'])")
  got=$(./target/release/tnoodle-cli "$k" --seed tnoodle-rs-0 --deterministic)
  [ "$exp" = "$got" ] && echo "   $k OK" || echo "   $k MISMATCH"
done
