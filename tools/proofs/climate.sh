#!/usr/bin/env bash
# Phase 1's fourth unit: heat and dust — the west's climate as a survival
# pressure (D59).
#
#   tools/proofs/climate.sh
#
# Four servers on four ports: the night (the baseline), noon in the open and
# then under a roof, the afternoon dust storm, and the --no-survival control
# in the same full sun. The script refuses to run against a port something
# already answers on, so a server left behind by an earlier session cannot
# answer for it.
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

python3 tools/proofs/climate.py --base-port 8330 \
  --out docs/proofs/climate --report /tmp/westworld-climate.json
status=$?

echo
echo "pictures:"
ls -l docs/proofs/climate-*.png 2>/dev/null
exit "$status"
