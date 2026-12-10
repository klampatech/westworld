#!/usr/bin/env bash
# Phase 1b, unit 3: the bench's show — the camera pans, the hand carries,
# the hammer smashes, and the server's answer is the answer.
#
#   tools/proofs/bench-smash.sh
#
# One server, one body, the whole acceptance sentence played in a browser:
# two juniper logs become planks, planks become sticks, two planks and a
# stick become the hammer — and the wrong cells are refused with the reason,
# not with a smash. The script refuses to run against a port something
# already answers on.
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

python3 tools/proofs/bench-smash.py --base-port "${1:-8330}" \
  --out docs/proofs/bench-smash --report /tmp/westworld-bench-smash.json
status=$?

echo
echo "pictures:"
ls -l docs/proofs/bench-smash-*.png 2>/dev/null
exit "$status"
