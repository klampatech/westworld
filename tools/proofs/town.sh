#!/usr/bin/env bash
# The town proof: four cameras, each photographed twice — once with the
# town and once with `--no-town` (D38). The negative control is the point:
# a picture of a street proves nothing if the same camera shows a street
# when the town is taken away.
#
#   tools/proofs/town.sh
#
# Every server is started with `--no-world`, so the proof cannot write to
# the world file it is measuring, and on its own port, so a server left
# running by an earlier session cannot answer instead of the one this
# script started.
#
# Every shot is taken with `--clean`: the title screen, debug panel and HUD
# are DOM overlays, and town.py clicks nothing, so without --clean every
# frame carries the interface over the world it is meant to measure (D99).
# The shipped screen keeps its overlays; only the measurement is cleaned.
set -uo pipefail
cd "$(dirname "$0")/../.."

mkdir -p docs/proofs

port=8160

# name  x  z  yaw  pitch   (x,z "-" = the world's own spawn point)
#
# yaw 0 looks south (-z) and yaw pi looks north (+z). The street runs north
# from z=12 to z=90, with the water tower closing it at z=91. The cameras
# stand on the street's midline (x=36, D94), looking down it the way reading
# 09's viewpoint looks down its own.
#
# There is no camera from far outside the town: the client keeps a square of
# chunks of radius 3 around the camera (D28, D89), so from far outside the
# town the picture is of haze. That is the streaming radius's business, not
# the town's.
shots=(
  "approach 36 6 3.14159265 0.05"
  "street 36 50 3.14159265 0.0"
  "northend 36 88 0.0 0.0"
  "spawn - - -1.986 0.05"
)

shoot() {
  local name="$1" x="$2" z="$3" yaw="$4" pitch="$5" town="$6"
  local suffix="$name"
  [[ "$town" == "no" ]] && suffix="$name-no-town"
  local out="docs/proofs/town-$suffix.png"
  local flags=(--port "$port" --no-world)
  [[ "$town" == "no" ]] && flags+=(--no-town)
  [[ "$x" != "-" ]] && flags+=(--spawn "$x,$z")

  echo "=== $suffix (port $port) ${flags[*]}"
  ./target/release/westworld-server "${flags[@]}" >"/tmp/westworld-$port.log" 2>&1 &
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
    --yaw "$yaw" --pitch "$pitch" --clean || echo "the shot $suffix failed" >&2

  kill "$pid" 2>/dev/null
  wait "$pid" 2>/dev/null
  port=$((port + 1))
}

failed=0
for shot in "${shots[@]}"; do
  read -r name x z yaw pitch <<<"$shot"
  shoot "$name" "$x" "$z" "$yaw" "$pitch" yes || failed=1
  shoot "$name" "$x" "$z" "$yaw" "$pitch" no || failed=1
done

echo
echo "pictures:"
ls -l docs/proofs/town-*.png
exit "$failed"
