#!/usr/bin/env bash
# Phase 1c, unit 1: the board — the postings the server owns, read at the
# board, and the world changing because the server changed it.
#
#   tools/proofs/board.sh
#
# One town, one body at the board's face: the board in the world, the read
# that opens only on the server's yes, the take that the file remembers
# across a restart, the second hand refused by name, the far hand refused
# with a distance, and the no-town country's negative control. The script
# refuses to run against a port something already answers on.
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

python3 tools/proofs/board.py --base-port "${1:-8390}" \
  --out docs/proofs/board --report /tmp/westworld-board.json
status=$?

echo
echo "pictures:"
ls -l docs/proofs/board-*.png 2>/dev/null
exit "$status"
