#!/usr/bin/env bash
# The sun-elevation probe (D106): the street's shadow depth against the
# concept is a question about the mesher's sun, and the answer is a
# measurement, not an argument. This script moves the mesher's sun to a given
# elevation, rebuilds, shoots the proof's street frame, measures it on D98's
# box, and puts the sun back.
#
#   tools/proofs/sun-probe.sh 22.7             # browser frame (canonical)
#   tools/proofs/sun-probe.sh 22.7 --software  # native frame (fast sweep)
#
# The browser mode rebuilds the wasm client and shoots the street camera
# (x=36, z=50, looking north) against a throwaway server on port 8160 with
# --no-world; the frame lands in /tmp/probe-street-<elev>deg.png and is
# measured with measure_street.py on D98's box (320,280,960,700). The
# software mode runs tests/street_attribution.rs with WW_PROBE=1 (the
# fidelity anchor is pinned to the shipped sun and would otherwise fail by
# design) and prints the same populations natively — the two agreed to a
# tenth of a point at the D106 landing.
#
# The probe never commits: mesh.rs is restored with `git checkout --`, and
# the frame stays in /tmp unless you copy it somewhere it will be seen.
set -euo pipefail
cd "$(dirname "$0")/../.."

ELEV="${1:?usage: sun-probe.sh <elevation-deg> [--software]}"
MODE="${2:-browser}"
MESH="crates/westworld-client/src/mesh.rs"

# The sun's west bearing is fixed at [-0.62, _, 0.36]; only the y (elevation)
# component moves. y = |horizontal| * tan(elevation).
Y=$(python3 -c "import math; print(f'{math.sqrt(0.62**2+0.36**2)*math.tan(math.radians($ELEV)):.6f}')")

restore() { git checkout -- "$MESH"; }
trap restore EXIT

sed -i "s/let raw = \[-0\.62f32, [0-9.]*, 0\.36\];/let raw = [-0.62f32, ${Y}, 0.36];/" "$MESH"
grep -q "let raw = \[-0.62f32, ${Y}, 0.36\];" "$MESH" || { echo "the sun patch did not land" >&2; exit 1; }
echo "== probe: sun elevation ${ELEV}deg (y=${Y}), mode=${MODE}"

if [[ "$MODE" == "--software" ]]; then
  WW_PROBE=1 cargo test -p westworld-client --test street_attribution -- --nocapture 2>&1 \
    | grep -E "^full town|^without|plum share"
  exit 0
fi

tools/build-wasm.sh >/dev/null

port=8160
out="/tmp/probe-street-${ELEV}deg.png"
./target/release/westworld-server --port "$port" --no-world --spawn 36,50 \
  >"/tmp/westworld-probe-$port.log" 2>&1 &
pid=$!
up=0
for _ in $(seq 1 100); do
  curl -fsS "http://localhost:$port/players" >/dev/null 2>&1 && { up=1; break; }
  kill -0 "$pid" 2>/dev/null || break
  sleep 0.1
done
if [[ "$up" != "1" ]]; then
  echo "the server on port $port never answered" >&2
  cat "/tmp/westworld-probe-$port.log" >&2
  kill "$pid" 2>/dev/null
  exit 1
fi
python3 tools/proofs/town.py --url "http://localhost:$port" --out "$out" \
  --yaw 3.14159265 --pitch 0.0 --clean >/dev/null
kill "$pid" 2>/dev/null
wait "$pid" 2>/dev/null

python3 tools/proofs/measure_street.py "$out" --box 320 280 960 700 \
  --label "probe street, sun ${ELEV}deg"