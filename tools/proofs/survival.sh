#!/usr/bin/env bash
# Phase 1's first unit: hunger, thirst and stamina run on the server's
# clock; water is drunk where there is water; neglect kills (D56).
#
#   tools/proofs/survival.sh
#
# Three servers on three ports: the --no-survival control, the curves at a
# scale a proof can measure, and a scale fast enough to watch a body die of
# thirst. The script refuses to run against a port something already answers
# on, so a server left behind by an earlier session cannot answer for it.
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

python3 tools/proofs/survival.py --base-port 8230 \
  --out docs/proofs/survival --report /tmp/westworld-survival.json
status=$?

echo
echo "pictures:"
ls -l docs/proofs/survival-*.png 2>/dev/null
exit "$status"
