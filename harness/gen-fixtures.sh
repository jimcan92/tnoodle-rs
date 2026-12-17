#!/usr/bin/env bash
# Regenerate reference fixtures from the original tnoodle-lib (Java).
#
# Two variants are built from the same pinned sources (tnoodle-lib v0.20.1):
#   det       upstream + harness/patches/*.patch (deterministic mode):
#             - min2phase SearchWCA: wall-clock limit -> virtual clock (1 tick per initPhase2Pre call)
#             - Pyraminx/Skewb solvers: unseeded `new Random()` -> `new Random(0x7e57L)`
#             Output: fixtures/scrambles/*.json  -> the Rust port must match EXACTLY.
#   upstream  unmodified sources. Output: fixtures/upstream/*.json -> Rust must match the scramble
#             string where upstream is deterministic, and the scrambled state everywhere.
#
# Needs: JDK 8+ (JAVA_HOME or ~/.local/opt/jdk-17*), tnoodle-lib checkout at $TNOODLE_LIB
# (default ~/dev/projects/tnoodle-ref/tnoodle-lib, tag v0.20.1), `patch`.
# Run through the safe-build queue:
#   scripts/sb bash harness/gen-fixtures.sh [det|upstream|both] [rng] [PUZZLE[:count]...]
set -euo pipefail
cd "$(dirname "$0")"
JH="${JAVA_HOME:-$(ls -d "$HOME"/.local/opt/jdk-17* 2>/dev/null | head -1)}"
J="$JH/bin"
R="${TNOODLE_LIB:-$HOME/dev/projects/tnoodle-ref/tnoodle-lib}"
MODULES="min2phase threephase sq12phase fto3phase svglite scrambles"

build() { # variant
  local v=$1 cls=build/classes-$1 src=build/src-$1
  local stamp=$cls/.stamp
  if [ -f "$stamp" ] && [ "$stamp" -nt src/Fixtures.java ] && [ "$stamp" -nt patches ]; then return; fi
  rm -rf "$cls" "$src"; mkdir -p "$cls" "$src"
  for m in $MODULES; do mkdir -p "$src/$m"; cp -r "$R/$m/src" "$src/$m/"; done
  if [ "$v" = det ]; then
    for p in patches/*.patch; do patch -s -p1 -d "$src" < "$p"; done
  fi
  find "$src" -path '*/src/main/java/*.java' > "$src/files.txt"
  echo src/Fixtures.java >> "$src/files.txt"
  "$J/javac" -J-Xmx768m -nowarn -encoding UTF-8 --release 8 -cp "lib/*" -d "$cls" @"$src/files.txt" 2>&1 | grep -v '^Note' || true
  touch "$stamp"
}

ALL="TWO:200 THREE:100 FOUR:50 FOUR_FAST:100 FIVE:100 SIX:50 SEVEN:50 THREE_NI:100 FOUR_NI:30 FIVE_NI:50 THREE_FM:100 PYRA:200 SQ1:200 MEGA:100 CLOCK:200 SKEWB:200 FTO:100"

VARIANTS="both"
case "${1:-}" in det|upstream|both) VARIANTS=$1; shift ;; esac
[ "$VARIANTS" = both ] && VARIANTS="det upstream"
SEL="${*:-rng mbld $ALL}"

for v in $VARIANTS; do
  build "$v"
  if [ "$v" = det ]; then OUT=../fixtures; else OUT=../fixtures/upstream; fi
  for item in $SEL; do
    if [ "$item" = mbld ]; then
      echo "== [$v] mbld"; "$J/java" -Xmx1200m -cp "build/classes-$v:lib/*" Fixtures "$OUT" mbld
      continue
    fi
    if [ "$item" = rng ]; then
      [ "$v" = det ] && { echo "== rng"; "$J/java" -Xmx1200m -cp "build/classes-$v:lib/*" Fixtures "$OUT" rng; }
      continue
    fi
    name=${item%%:*}; n=${item#*:}
    [ "$n" = "$name" ] && n=$(echo "$ALL" | tr ' ' '\n' | grep "^$name:" | cut -d: -f2)
    echo "== [$v] $name ($n)"; s=$(date +%s)
    "$J/java" -Xmx1200m -cp "build/classes-$v:lib/*" Fixtures "$OUT" scrambles "$name" "$n" 3
    echo "   $(( $(date +%s) - s ))s"
  done
done
