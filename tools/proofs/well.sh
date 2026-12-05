#!/usr/bin/env bash
# Phase 1's third unit: the well a player digs (D58).
#
#   tools/proofs/well.sh
#
# One server, two stages: the plain's column weeps at the water table and
# the body drinks from the shaft it dug; the mesa's column stays dry at
# every depth — the land itself is the control (D38). The script refuses to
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

python3 tools/proofs/well.py --base-port 8280 \
  --out docs/proofs/well --report /tmp/westworld-well.json
status=$?

echo
echo "pictures:"
ls -l docs/proofs/well-*.png 2>/dev/null
exit "$status"
