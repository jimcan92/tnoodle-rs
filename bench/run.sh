#!/usr/bin/env bash
# Benchmark tnoodle-rs (native + wasm in Node) against the original Java TNoodle (tnoodle-lib v0.20.1,
# unmodified classes in harness/build/classes-upstream). Everything runs SEQUENTIALLY: one process at a time.
# Run through the safe-build queue from the repo root:
#   scripts/sb bash bench/run.sh [puzzle-key...]
# Env: BENCH_SCALE (default 1) multiplies N; BENCH_MAX_S (default 120) caps each warm loop in seconds.
# Output: bench/results/<date>.json and docs/BENCHMARKS.md
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
JH="${JAVA_HOME:-$(ls -d "$HOME"/.local/opt/jdk-17* 2>/dev/null | head -1)}"
J="$JH/bin"
SCALE="${BENCH_SCALE:-1}"
MAX_S="${BENCH_MAX_S:-120}"
STARTUP_RUNS=5
CP="bench/build:harness/build/classes-upstream:harness/lib/*"
JAVA=("$J/java" -Xmx1g -cp "$CP" Bench)
NATIVE=target/release/examples/bench
WASM=(node bench/bench-wasm.mjs)

# key:REGISTRY_ENUM:N
PUZZLES="222:TWO:200 333:THREE:50 444:FOUR:50 444fast:FOUR_FAST:50 555:FIVE:200 666:SIX:200 777:SEVEN:200
333ni:THREE_NI:50 444ni:FOUR_NI:50 555ni:FIVE_NI:200 333fm:THREE_FM:50 pyram:PYRA:200 sq1:SQ1:200
minx:MEGA:200 clock:CLOCK:200 skewb:SKEWB:200 fto:FTO:50"
if [ $# -gt 0 ]; then
  sel=""
  for k in "$@"; do sel="$sel $(echo $PUZZLES | tr ' ' '\n' | grep "^$k:")"; done
  PUZZLES=$sel
fi

echo "== build"
cargo build --release -q -p tnoodle --example bench
cargo build --release -q -p tnoodle-cli
[ -f crates/tnoodle-wasm/pkg-node/tnoodle_wasm_bg.wasm ] ||
  wasm-pack build crates/tnoodle-wasm --target nodejs --release --out-dir pkg-node
if [ ! -f bench/build/Bench.class ] || [ bench/java/Bench.java -nt bench/build/Bench.class ]; then
  mkdir -p bench/build
  "$J/javac" -J-Xmx512m -nowarn --release 8 -cp "$CP" -d bench/build bench/java/Bench.java
fi
# reference jar of the upstream classes (size only)
rm -f bench/build/tnoodle-upstream.jar
"$J/jar" cf bench/build/tnoodle-upstream.jar -C harness/build/classes-upstream org \
  -C harness/build/classes-upstream cs -C harness/build/classes-upstream levigibson

DATE=$(date +%F)
OUT=bench/results/$DATE.json
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
ms_now() { date +%s%N; }

echo "== startup (median of $STARTUP_RUNS, no scramble)"
startup() { # name cmd...
  local name=$1; shift
  local walls=() last
  for _ in $(seq $STARTUP_RUNS); do
    local s e; s=$(ms_now); last=$("$@"); e=$(ms_now)
    walls+=($(( (e - s) / 1000 )))
  done
  local med; med=$(printf '%s\n' "${walls[@]}" | sort -n | sed -n "$(( (STARTUP_RUNS + 1) / 2 ))p")
  echo "$last" | sed "s/}\$/,\"wall_ms\":$(awk "BEGIN{printf \"%.1f\", $med/1000}")}/" >> "$TMP/startup.jsonl"
  echo "   $name: $(awk "BEGIN{printf \"%.1f\", $med/1000}") ms"
}
startup rust-native "$NATIVE" --startup
startup rust-wasm "${WASM[@]}" --startup
startup java-tnoodle "${JAVA[@]}" --startup

echo "== scrambles (normal mode, unseeded)"
for item in $PUZZLES; do
  IFS=: read -r key reg n <<< "$item"
  n=$(awk "BEGIN{v=int($n*$SCALE); print (v<1?1:v)}")
  for engine in rust-native rust-wasm java-tnoodle; do
    s=$(ms_now)
    case $engine in
      rust-native) line=$("$NATIVE" "$key" "$n" "$MAX_S") ;;
      rust-wasm) line=$("${WASM[@]}" "$key" "$n" "$MAX_S") ;;
      java-tnoodle) line=$("${JAVA[@]}" "$reg" "$key" "$n" "$MAX_S") ;;
    esac
    e=$(ms_now)
    line=$(echo "$line" | sed "s/}\$/,\"process_wall_ms\":$(( (e - s) / 1000000 ))}/")
    echo "$line" >> "$TMP/runs.jsonl"
    echo "   $key $engine: $line"
  done
done

echo "== machine info + sizes"
gz() { gzip -9c "$1" | wc -c; }
WASMF=crates/tnoodle-wasm/pkg-node/tnoodle_wasm_bg.wasm
cat > "$TMP/meta.json" <<JSON
{
  "date": "$DATE",
  "cpu": "$(lscpu | sed -n 's/^Model name: *//p' | head -1)",
  "cores": $(nproc),
  "ram_gb": $(awk '/MemTotal/{printf "%.1f", $2/1048576}' /proc/meminfo),
  "os": "$(. /etc/os-release; echo "$PRETTY_NAME"), Linux $(uname -r)",
  "rustc": "$(rustc --version)",
  "node": "$(node --version)",
  "java": "$("$J/java" -version 2>&1 | head -1 | tr -d '"')",
  "jvm_flags": "-Xmx1g",
  "scale": $SCALE,
  "max_warm_s": $MAX_S,
  "sizes": {
    "wasm_raw": $(stat -c %s "$WASMF"),
    "wasm_gzip": $(gz "$WASMF"),
    "native_cli": $(stat -c %s target/release/tnoodle-cli),
    "native_cli_gzip": $(gz target/release/tnoodle-cli),
    "java_upstream_jar": $(stat -c %s bench/build/tnoodle-upstream.jar),
    "java_upstream_classes_dir": $(find harness/build/classes-upstream \( -path '*/org/*' -o -path '*/cs/*' -o -path '*/levigibson/*' \) -name '*.class' -printf '%s\n' | awk '{s+=$1} END{print s}'),
    "java_deps_jars": $(find harness/lib -name '*.jar' -printf '%s\n' | awk '{s+=$1} END{print s}')
  }
}
JSON
mkdir -p bench/results
node bench/report.mjs "$TMP/meta.json" "$TMP/startup.jsonl" "$TMP/runs.jsonl" "$OUT" docs/BENCHMARKS.md
echo "== wrote $OUT and docs/BENCHMARKS.md"
