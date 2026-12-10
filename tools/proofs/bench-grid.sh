#!/usr/bin/env bash
# Phase 1b, unit 2: the shaped grid — the bench the server answers.
#
#   tools/proofs/bench-grid.sh
#
# One server, five stages: the bench opens on `B` and takes the mouse without
# pausing the world, the log in the wrong cells is refused with the reason,
# the log in the right cells is granted and the planks land in the pack, and
# every refusal at the API is refused, not half-run. The script refuses to
# run against a port something already answers on.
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

python3 tools/proofs/bench-grid.py --base-port "${1:-8320}" \
  --out docs/proofs/bench-grid --report /tmp/westworld-bench-grid.json
status=$?

echo
echo "pictures:"
ls -l docs/proofs/bench-grid-*.png 2>/dev/null
exit "$status"
