#!/usr/bin/env bash
# Manager verification after each phase: scope, full test run, CLI vs fixtures for every ported key.
set -uo pipefail
cd "$(dirname "$0")/.."
echo "== files changed outside crates/ and Cargo.*:"; git status --short | grep -v " crates/\| Cargo\.\|docs/briefs/\|PROGRESS.md\|scripts/" || echo "   none"
test_log=$(mktemp "${TMPDIR:-/tmp}/tnoodle-verify-test.XXXXXX") || exit 1
trap 'rm -f "$test_log"' EXIT
echo "== tests:"; scripts/sb cargo test --workspace 2>&1 | tee "$test_log" | grep -E "^test result" | awk '{p+=$4; f+=$6} END {print "   passed", p, "failed", f}'
grep -E "FAILED|panicked" "$test_log" | head -5
scripts/sb cargo build --release -p tnoodle-cli >/dev/null 2>&1 || echo "   CLI BUILD FAILED"
echo "== CLI seed tnoodle-rs-0 (deterministic) vs fixtures:"
fail=0
for k in $(./target/release/tnoodle-cli --list | grep -v "not yet ported" | cut -f1); do
  [ "$k" = 333mbf ] && continue
  f=fixtures/scrambles/$k.json
  [ -f "$f" ] || { echo "   $k NO FIXTURE"; fail=1; continue; }
  exp=$(python3 -c "import json;print(json.load(open('$f'))['seeded'][0]['scramble'])")
  got=$(./target/release/tnoodle-cli "$k" --seed tnoodle-rs-0 --deterministic)
  if [ -n "$got" ] && [ "$exp" = "$got" ]; then echo "   $k OK"; else echo "   $k MISMATCH"; fail=1; fi
done
if ./target/release/tnoodle-cli --list | grep -q "^333mbf"; then
  exp=$(python3 -c "import json;c=json.load(open('fixtures/mbld.json'))['cases'][1];print('\n\n'.join(c['scrambles']))")
  got=$(./target/release/tnoodle-cli 333mbf --cubes 5 --attempts 3 --seed tnoodle-rs-mbld-1 --deterministic)
  if [ -n "$got" ] && [ "$exp" = "$got" ]; then echo "   333mbf OK"; else echo "   333mbf MISMATCH"; fail=1; fi
fi
exit $fail
