#!/usr/bin/env bash
# Build the npm package @jimcan92/tnoodle-rs into npm/dist (web + nodejs wasm builds in one package).
# Run through the build queue:  scripts/sb bash scripts/build-npm.sh
# Then: cd npm/dist && npm pack --dry-run   (and npm publish --access public when approved)
set -euo pipefail
cd "$(dirname "$0")/.."
# Match scripts/sb even when this script is invoked directly.
REPO="$(pwd)"
for mapping in "$HOME/.cargo/registry/src=/cargo/registry/src" "$HOME/.cargo/git/checkouts=/cargo/git" "$HOME/.rustup=/rustup" "$REPO=tnoodle-rs"; do
  flag="--remap-path-prefix=$mapping"
  case " ${RUSTFLAGS:-} " in
    *" $flag "*) ;;
    *) export RUSTFLAGS="${RUSTFLAGS:-} $flag" ;;
  esac
done
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
wasm-pack build crates/tnoodle-wasm --target web --release
wasm-pack build crates/tnoodle-wasm --target nodejs --release --out-dir pkg-node
for wasm in crates/tnoodle-wasm/pkg/*.wasm crates/tnoodle-wasm/pkg-node/*.wasm; do
  if LC_ALL=C grep -aFq "$HOME" "$wasm"; then
    echo "private home path found in $wasm" >&2
    exit 1
  fi
done
D=npm/dist
rm -rf "$D" && mkdir -p "$D/web" "$D/node"
cp crates/tnoodle-wasm/pkg/tnoodle_wasm.js crates/tnoodle-wasm/pkg/tnoodle_wasm_bg.wasm \
   crates/tnoodle-wasm/pkg/tnoodle_wasm.d.ts crates/tnoodle-wasm/pkg/tnoodle_wasm_bg.wasm.d.ts "$D/web/"
cp crates/tnoodle-wasm/pkg-node/tnoodle_wasm.js crates/tnoodle-wasm/pkg-node/tnoodle_wasm_bg.wasm \
   crates/tnoodle-wasm/pkg-node/tnoodle_wasm.d.ts crates/tnoodle-wasm/pkg-node/tnoodle_wasm_bg.wasm.d.ts "$D/node/"
echo '{ "type": "commonjs" }' > "$D/node/package.json"   # the nodejs build is CommonJS
cp npm/README.md LICENSE NOTICE "$D/"
cat > "$D/package.json" <<JSON
{
  "name": "@jimcan92/tnoodle-rs",
  "version": "$VERSION",
  "description": "WCA scrambles and SVG scramble images (TNoodle-identical) in the browser and Node.js: Rust port of TNoodle compiled to WebAssembly",
  "license": "AGPL-3.0-or-later",
  "author": "jimcan92",
  "homepage": "https://github.com/jimcan92/tnoodle-rs#readme",
  "repository": { "type": "git", "url": "git+https://github.com/jimcan92/tnoodle-rs.git", "directory": "npm" },
  "bugs": { "url": "https://github.com/jimcan92/tnoodle-rs/issues" },
  "keywords": ["wca", "tnoodle", "scramble", "scrambler", "speedcubing", "rubiks-cube", "wasm", "webassembly", "svg"],
  "engines": { "node": ">=20" },
  "type": "module",
  "main": "./node/tnoodle_wasm.js",
  "module": "./web/tnoodle_wasm.js",
  "types": "./web/tnoodle_wasm.d.ts",
  "exports": {
    ".": {
      "node": { "types": "./node/tnoodle_wasm.d.ts", "default": "./node/tnoodle_wasm.js" },
      "types": "./web/tnoodle_wasm.d.ts",
      "default": "./web/tnoodle_wasm.js"
    },
    "./tnoodle_wasm_bg.wasm": "./web/tnoodle_wasm_bg.wasm",
    "./package.json": "./package.json"
  },
  "files": ["web/", "node/", "README.md", "LICENSE", "NOTICE"],
  "sideEffects": false
}
JSON
echo "built $D (version $VERSION)"
