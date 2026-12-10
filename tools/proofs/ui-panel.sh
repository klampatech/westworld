#!/usr/bin/env bash
# Phase 1b, unit 1: the UI foundation — the panel system every western
# screen plugs into (WESTERN-LAYER.md § 2.1).
#
#   tools/proofs/ui-panel.sh
#
# One server, five stages: the pack screen shows the server's pack with the
# atlas's own tiles, the panel takes the mouse without pausing the world,
# the input gate holds while the panel is open and lifts after it closes,
# the text panel carries server-owned words in full, and every box the page
# draws is measured against the client's own ui_spec(). The script refuses
# to run against a port something already answers on.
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

python3 tools/proofs/ui-panel.py --base-port "${1:-8310}" \
  --out docs/proofs/ui-panel --report /tmp/westworld-ui-panel.json
status=$?

echo
echo "pictures:"
ls -l docs/proofs/ui-panel-*.png 2>/dev/null
exit "$status"
