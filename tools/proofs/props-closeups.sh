#!/usr/bin/env bash
# The props close-ups: barrels, crates, the wagon, the cargo cluster and the
# hitching rails, photographed from arm's length — the close-range read of
# rule 5's weathering on the town's props (the facades got D107-D110; the
# corral, the fallen sign and the ruts got D87; these are the last unmeasured
# props). Same rules as town.sh: every server is fresh, `--no-world` so the
# proof cannot write the world it measures, on its own port, and every shot
# is `--clean` so the picture is the world and not the interface.
#
#   tools/proofs/props-closeups.sh
#
# Camera notes. The street runs north from z=12 to z=90 with its midline at
# x=36; yaw 0 looks south (-z), yaw pi looks north, yaw +pi/2 west, -pi/2
# east. The spawns stand on the road or at the kerb, a block or two from the
# prop, pitched down far enough that the prop fills the frame.
#
# THE SUN-SIDE RULE, measured the hard way (D115): the sun is in the **west**
# (-x, low — mesh.rs's Sun default), so a prop read is only a weathering read
# from the **west** side. The first pass shot the wagon from the south and the
# hitching rail from the east — both unlit faces — and both read "flat,
# clean boxes"; the same props from the west read "hand-painted weathered." A
# shadow-side read over-reports flat because the light that carries the tile's
# detail is not there; it is not a texture defect, and the shadow colour the
# reads found on those faces is the violet rule 4 asks for. So each prop that
# matters gets BOTH faces, and the west-side shot is the measurement:
#
#   barrels       the east boardwalk's barrel at (40.6,60.4), bleached staves
#                 wearing two tin hoops, from the kerb (west of it — lit)
#   crate         the east boardwalk's crate at (40.6,49.5), from the kerb (lit)
#   wagon         the wagon's tongue and bed from the south — the SHADOW face,
#                 kept as the shadow-side control
#   wagon-side    the bed's west face, lit — the measurement read
#   wagon-3q      the wagon three-quarter from the southwest: lit west face
#                 and shadowed south face in one frame, plus the running gear
#   cargo         the kerb cluster — the stacked crates and the dark barrel at
#                 (39.0,53.2)/(38.9,54.6) — from the road (lit)
#   hitching      the saloon's rail at the west kerb (x=32.4, z 21-24) from
#                 the east — the SHADOW face, kept as the control
#   hitching-sun  the bank's rail at the east kerb (x=39.6, z 22-25) from the
#                 west — lit, the measurement read
set -uo pipefail
cd "$(dirname "$0")/../.."

mkdir -p docs/proofs

port=8180

# name  x  z  yaw  pitch
shots=(
  "barrels 39 60 -1.5708 -0.25"
  "crate 39 49 -1.5708 -0.25"
  "wagon 37 52 3.14159 -0.15"
  "wagon-side 35 57 -1.5708 -0.15"
  "wagon-3q 35 53 -2.64 -0.15"
  "cargo 36 54 -1.31 -0.30"
  "hitching 34 22 1.5708 -0.10"
  "hitching-sun 38 23 -1.5708 -0.10"
)

shoot() {
  local name="$1" x="$2" z="$3" yaw="$4" pitch="$5"
  local out="docs/proofs/closeup-props-$name.png"

  echo "=== props-$name (port $port) spawn $x,$z yaw $yaw pitch $pitch"
  ./target/release/westworld-server --port "$port" --no-world \
    --spawn "$x,$z" >"/tmp/westworld-$port.log" 2>&1 &
  local pid=$!

  # Wait for *this* server, not for a port that happens to answer.
  local up=0
  for _ in $(seq 1 100); do
    if curl -fsS "http://localhost:$port/players" >/dev/null 2>&1; then
      up=1
      break
    fi
    if ! kill -0 "$pid" 2>/dev/null; then
      break
    fi
    sleep 0.1
  done
  if [[ "$up" != "1" ]]; then
    echo "the server on port $port never answered" >&2
    cat "/tmp/westworld-$port.log" >&2
    kill "$pid" 2>/dev/null
    return 1
  fi

  python3 tools/proofs/town.py --url "http://localhost:$port" --out "$out" \
    --yaw "$yaw" --pitch "$pitch" --clean || echo "the shot $name failed" >&2

  kill "$pid" 2>/dev/null
  wait "$pid" 2>/dev/null
  port=$((port + 1))
}

failed=0
for shot in "${shots[@]}"; do
  read -r name x z yaw pitch <<<"$shot"
  shoot "$name" "$x" "$z" "$yaw" "$pitch" || failed=1
done

echo
echo "pictures:"
ls -l docs/proofs/closeup-props-*.png
exit "$failed"