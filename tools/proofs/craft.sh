#!/usr/bin/env bash
# Phase 1's fifth unit: the crafting graph, and the block drops that feed
# it (D60).
#
#   tools/proofs/craft.sh
#
# One server, four stages: breaking earns the block's item, placing spends
# one, the graph runs what the pack can feed and refuses what it cannot, and
# a client that never joined cannot craft at all. The script refuses to run
# against a port something already answers on.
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

python3 tools/proofs/craft.py --base-port "${1:-8290}" \
  --out docs/proofs/craft --report /tmp/westworld-craft.json
status=$?

echo
echo "pictures:"
ls -l docs/proofs/craft-*.png 2>/dev/null
exit "$status"