#!/usr/bin/env bash
# Phase 2, F1: money, prices, and a store — the purse the server owns, the
# price list that moves, and the money that changes hands because the
# server changed it.
#
#   tools/proofs/shop.sh [port]
#
# The store in the world, the read at the counter, the buy and the sell
# with both books written down first, every refusal by name, the restart
# holding the purse and the shelf, and the prices moving across a day turn
# on a server whose clock runs fast. The script refuses to run against a
# port something already answers on.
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

python3 tools/proofs/shop.py --base-port "${1:-8460}" \
  --out docs/proofs/shop --report /tmp/westworld-shop.json
status=$?

echo
echo "pictures:"
ls -l docs/proofs/shop-*.png 2>/dev/null
exit "$status"
