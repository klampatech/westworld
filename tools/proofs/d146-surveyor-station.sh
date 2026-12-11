#!/usr/bin/env bash
# The surveyor's station proof (D146, roadmap F9): the instrument he left
# standing where he laid the plat out.
#
# The server sets one theodolite up beside the plat's south-west corner at
# startup (crates/westworld-server/src/claims.rs::place_station) and publishes
# it on /entities as `stations`; the client draws it from the GLB the general
# 3D pipeline built (assets/models/survey-theodolite/).
#
#   before = a country with no town (--no-town): the server publishes no
#            station and the client draws nothing — the negative control the
#            board, the shop, the herd, the dogs and the stakes use.
#
#   tools/proofs/d146-surveyor-station.sh
set -uo pipefail
cd "$(dirname "$0")/../.."

mkdir -p docs/proofs
port=8484
spawn="8,-6"

echo "=== building the release server and the wasm client"
cargo build --release -p westworld-server || exit 1
tools/build-wasm.sh || exit 1

echo "=== the daylight showcase (--hour 11 --day-length 86400, D125's trap)"
./target/release/westworld-server --port $port --hour 11 --day-length 86400 \
  --spawn $spawn > /tmp/ww-d146-server.log 2>&1 &
server=$!
trap 'kill $server 2>/dev/null' EXIT
sleep 3

echo "=== the station is set"
curl -s "http://localhost:$port/entities" | python3 -c \
  "import json,sys; print('stations:', json.load(sys.stdin)['stations'])"
curl -s -o /dev/null -w "the GLB: %{http_code}, %{size_download} bytes\n" \
  "http://localhost:$port/models/survey-theodolite/survey-theodolite-rigged.glb"

echo "=== the picture"
python3 tools/proofs/town.py --url "http://localhost:$port" \
  --out docs/proofs/d146-surveyor-station.png \
  --yaw 0.0 --pitch -0.1 --settle 12 --clean