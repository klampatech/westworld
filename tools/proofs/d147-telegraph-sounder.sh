#!/usr/bin/env bash
# The telegraph sounder proof (D147, roadmap F11) — and the surface-convention
# proofs (D148) that landed with it: the sounder, the claim stakes and the
# surveyor's station, each standing ON the surface of its own column.
#
# The server sets one sounder up at startup on the west boardwalk at the
# middle of the pole line (crates/westworld-server/src/telegraph.rs::place)
# and publishes it on /entities as `sounders`; the client draws it from the
# GLB the general 3D pipeline built (assets/models/telegraph-sounder/).
#
# D148's fix rides in the same commit: `ground_height` is the y of the
# topmost solid block and the surface a body stands on is one above it
# (world.rs::spawn returns top + 1, the herd is placed at ground + 1). The
# stake, the station and the sounder were all published at `ground_height`
# itself — one block under the surface — so the country wore three stubs
# where it should have worn a stake, an instrument and a sounder. The
# before picture of the sounder (the dark bump flush with the boardwalk) is
# committed as docs/proofs/d148-sounder-buried-before.png; it was shot with
# the pre-fix binary and this script cannot reproduce it — the after pictures
# are the deliverable.
#
#   before = a country with no town (--no-town): the server publishes no
#            sounder, no stakes and no station and the client draws nothing —
#            the negative control the board, the shop, the herd, the dogs use.
#            The client unit test
#            `the_towns_sounder_is_drawn_where_the_server_put_it` carries the
#            same control in code.
#
# The cameras are chosen, not guessed. The sounder stands at (31.1, 50.5)
# facing east over the street, so the camera comes from the street: spawn
# `34,50` is two and a half blocks east of it. The SW stake stands at
# (10.5, -6.5): spawn `14,-9` puts it dead centre four and a half blocks out
# (the D145 proof's camera at spawn `16,-3` yaw 2.5 did NOT frame the stake —
# it stood 87 degrees off the sight line and that picture shows the corral;
# this camera was found by diffing the shot against a --no-town control of
# the same camera). The station stands at (8.5, -7.5): the D146 camera
# (spawn `8,-6`, yaw 0.0) frames it, at pitch -0.20 so the feet AND the top
# of the instrument are both inside the frame.
#
# The server owns the player (D30), so each camera is its own server
# instance — a proof cannot walk.
#
#   tools/proofs/d147-telegraph-sounder.sh
set -uo pipefail
cd "$(dirname "$0")/../.."

mkdir -p docs/proofs
port=8487

echo "=== building the release server and the wasm client"
cargo build --release -p westworld-server || exit 1
tools/build-wasm.sh || exit 1

serve() { # serve <spawn> <extra flags...>
  # The previous instance may still hold the port for a moment after its
  # kill: wait for it to let go, or the new server panics on the bind and
  # the picture that follows is some other server's.
  for _ in $(seq 1 40); do
    ss -ltn 2>/dev/null | grep -q ":$port " || break
    sleep 0.5
  done
  ./target/release/westworld-server --port $port --hour 11 --day-length 86400 \
    --no-world --spawn "$1" "${@:2}" > /tmp/ww-d147-server.log 2>&1 &
  server=$!
  trap 'kill $server 2>/dev/null' EXIT
  for _ in $(seq 1 100); do
    grep -q panicked /tmp/ww-d147-server.log && {
      cat /tmp/ww-d147-server.log >&2; return 1; }
    curl -fsS "http://localhost:$port/players" >/dev/null 2>&1 && return 0
    kill -0 "$server" 2>/dev/null || { cat /tmp/ww-d147-server.log >&2; return 1; }
    sleep 0.1
  done
  return 1
}

echo "=== the daylight showcase (--hour 11 --day-length 86400, D125's trap)"
serve 34,50 || exit 1

echo "=== the sounder is set"
curl -s "http://localhost:$port/entities" | python3 -c \
  "import json,sys; print('sounders:', json.load(sys.stdin)['sounders'])"
curl -s -o /dev/null -w "the GLB: %{http_code}, %{size_download} bytes\n" \
  "http://localhost:$port/models/telegraph-sounder/telegraph-sounder-rigged.glb"

echo "=== the picture — the sounder, from two and a half blocks up the street"
python3 tools/proofs/town.py --url "http://localhost:$port" \
  --out docs/proofs/d147-telegraph-sounder.png \
  --yaw 1.742 --pitch -0.12 --settle 12 --clean
kill $server 2>/dev/null; trap - EXIT; sleep 1

echo "=== the stake — from four and a half blocks out, dead centre"
serve 14,-9 || exit 1
python3 tools/proofs/town.py --url "http://localhost:$port" \
  --out docs/proofs/d148-stake-on-the-surface.png \
  --yaw 2.035 --pitch -0.20 --settle 12 --clean
kill $server 2>/dev/null; trap - EXIT; sleep 1

echo "=== the station — the D146 camera, pitched so feet and top are both in"
serve 8,-6 || exit 1
python3 tools/proofs/town.py --url "http://localhost:$port" \
  --out docs/proofs/d148-station-on-the-surface.png \
  --yaw 0.0 --pitch -0.20 --settle 12 --clean
kill $server 2>/dev/null; trap - EXIT; sleep 1

echo "=== the negative control: --no-town carries no instrument, no stake, no station"
serve 34,50 --no-town || exit 1
curl -s "http://localhost:$port/entities" | python3 -c \
  "import json,sys; d=json.load(sys.stdin); \
   assert d['sounders'] == [], d['sounders']; \
   assert d['stakes'] == [], d['stakes']; \
   assert d['stations'] == [], d['stations']; \
   print('sounders: []  stakes: []  stations: [] — the negative control holds')"
kill $server 2>/dev/null; trap - EXIT

echo "=== done"