#!/usr/bin/env bash
# Phase 1c, unit 2: the wire — the telegraph carries postings and state
# between the town and the railhead, and a rumour travels at the speed of
# the wire.
#
#   tools/proofs/wire.sh [port]
#
# The wire seeded in flight, the board before the wire, the clock running
# while the six hours pass, the landing on eight cards with the railhead's
# place on them, the files holding the landing before the answer, and the
# restart not posting it twice. The script refuses to run against a port
# something already answers on.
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

python3 tools/proofs/wire.py --base-port "${1:-8410}" \
  --out docs/proofs/wire --report /tmp/westworld-wire.json
status=$?

echo
echo "pictures:"
ls -l docs/proofs/wire-*.png 2>/dev/null
exit "$status"
