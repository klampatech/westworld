#!/usr/bin/env bash
# Roadmap F28: the town moves like a town — every published body carried
# between the server's four-times-a-second publications, and the saloon
# door's swing interpolated, not snapped.
#
#   tools/proofs/town-moves.sh [port]
#
# The same town under two fresh servers: the ease on (the fix) and the ease
# off (`?ease=0`, the client as it was before F28). A frame-by-frame sampler
# rides the client's own frame loop through a walk that swings the saloon
# door; the numbers say smooth versus slideshow, and the pictures are the
# town at the door before the walk and mid-flap after it. The script refuses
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

python3 tools/proofs/town-moves.py --base-port "${1:-8470}" \
  --out docs/proofs/town-moves --report /tmp/westworld-town-moves.json
status=$?

echo
echo "pictures:"
ls -l docs/proofs/town-moves-*.png 2>/dev/null
exit "$status"
