#!/usr/bin/env bash
# Phase 1's sixth unit: day and night with real consequences (D61).
#
#   tools/proofs/daynight.sh
#
# Three servers, three skies, one browser: midnight, noon, and a day that
# turns. The script refuses to run against a port something already answers
# on. An optional first argument moves the base port.
set -uo pipefail
cd "$(dirname "$0")/../.."

mkdir -p docs/proofs

server=./target/release/westworld-server
if [[ ! -x "$server" ]]; then
  echo "no release server: run cargo build --release first" >&2
  exit 1
fi
if [[ ! -f target/wasm-release/client_bg.wasm ]]; then
  echo "no release client module: run tools/build-wasm.sh first" >&2
  exit 1
fi

python3 tools/proofs/daynight.py --base-port "${1:-8340}" \
  --out docs/proofs/daynight --report /tmp/westworld-daynight.json
status=$?

echo
echo "pictures:"
ls -l docs/proofs/daynight-*.png 2>/dev/null
exit "$status"