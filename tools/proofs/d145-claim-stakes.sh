#!/usr/bin/env bash
# The claim-stake proof (D145, roadmap F9): the town's plat, staked.
#
# The server places four static stakes at the corners of the town's plat at
# startup (crates/westworld-server/src/claims.rs) and publishes them on
# /entities; the client draws them from the GLB the 3D pipeline built
# (assets/models/claim-stake/). This script starts a daylight-showcase server
# with the player spawned a few blocks from the plat's south-west corner and
# photographs the stake that stands there.
#
#   before = the same client against a country with no town (--no-town): the
#            server publishes no stakes and the client draws nothing — the
#            negative control the board, the shop, the herd and the dogs use.
#            (Not shot here: the negative control is the existing --no-town
#            proofs' grammar, and the model window closed before a second
#            server could be shot. The after shot is the deliverable.)
#
#   tools/proofs/d145-claim-stakes.sh
set -uo pipefail
cd "$(dirname "$0")/../.."

mkdir -p docs/proofs
port=8470
spawn="16,-3"

echo "=== building the release server and the wasm client"
cargo build --release -p westworld-server || exit 1
tools/build-wasm.sh || exit 1

echo "=== the daylight showcase (--hour 11 --day-length 86400, D125's trap)"
./target/release/westworld-server --port $port --hour 11 --day-length 86400 \
  --spawn $spawn > /tmp/ww-d145-server.log 2>&1 &
server=$!
trap 'kill $server 2>/dev/null' EXIT
sleep 3

echo "=== the plat is staked"
curl -s "http://localhost:$port/entities" | python3 -c \
  "import json,sys; print('stakes:', len(json.load(sys.stdin)['stakes']))"

echo "=== the picture"
python3 tools/proofs/town.py --url "http://localhost:$port" \
  --out docs/proofs/d145-claim-stake.png --yaw 2.5 --pitch 0.0 --settle 8 --clean