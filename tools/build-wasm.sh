#!/usr/bin/env bash
# Build the browser client and run it through wasm-bindgen.
#
#   tools/build-wasm.sh            # release, into target/wasm-release
#   tools/build-wasm.sh --debug    # debug, into target/wasm-debug
#
# The dev server serves the **release** client by default (D33): the mesher
# runs on the browser's main thread, and a debug wasm meshes a chunk in
# several times the time a release one does.
set -euo pipefail
cd "$(dirname "$0")/.."

profile="release"
out="target/wasm-release"
if [[ "${1:-}" == "--debug" ]]; then
  profile="debug"
  out="target/wasm-debug"
fi

if [[ "$profile" == "release" ]]; then
  cargo build -p westworld-client --target wasm32-unknown-unknown --release
else
  cargo build -p westworld-client --target wasm32-unknown-unknown
fi

mkdir -p "$out"
wasm-bindgen \
  --target web \
  --no-typescript \
  --out-dir "$out" \
  --out-name client \
  "target/wasm32-unknown-unknown/$profile/westworld_client.wasm"

ls -l "$out"
