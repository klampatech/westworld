#!/usr/bin/env bash
# The "boards sag / paint peels" close-ups: the last carried rule-5 piece,
# named at D108 and measured here (D116). The decomposition this unit starts
# from:
#
#   * **boards sag — geometry**: D87 gave the town its sag grammar — heaved
#     boards standing a hair proud of the boardwalks, the corral rails sagging
#     between settled posts, one fallen sign lying flat, patched roofs. The
#     corral was measured under D87; the heaved boards and the fallen sign
#     have never been photographed. The boardwalk itself is a flat fill —
#     there is no downward deflection in it anywhere.
#   * **paint peels — material**: D107 gave the plank facades their fade (the
#     seeded sun-bleach zones), D108 the adobe chalk, and the plank tile its
#     own 32 px fade-and-stain mottling. What no pass has ever given the town
#     is *peel*: paint coming away to show bare wood under it. The plank
#     painter has fade and stain, no flake (the bark painter has a flake; the
#     plank painter does not).
#
# So the unit measures exactly those two reads at the distances the pieces
# claim to work at — close range, sun-side (D115's rule: the sun is in the
# west, and a shadow-side read over-reports flat):
#
#   facade-hotel-d107cam  the hotel front from D107/D110's own doorstep
#                         camera (x=37, z=38), so the reads are comparable
#                         with the units that claimed the fade works there.
#                         The hotel's hitching rail stands in this frame —
#                         it stood in D107's and D110's too.
#   facade-hotel-clear    the same front from north of the rail (z=43), with
#                         no prop between the camera and the wall.
#   facade-hotel-upper    the false front above the porch roof from the
#                         street (x=34): the porch slab shades the wall
#                         under it, and the D110 closeup read found the
#                         doorstep camera's wall "predominantly in shadow"
#                         with the light on the *upper* boards — so the
#                         upper facade is shot too, or the peel read is made
#                         on a shadowed wall, the exact confound D115
#                         named.
#   facade-telegraph      the telegraph office front (z 59-66), the second
#                         plank facade, from its doorstep.
#   walk-east-down        the east boardwalk's boards, looked down along
#                         them — the flat fill, read for sag and wear.
#   walk-west-down        the west boardwalk's boards, looked down along
#                         them; the seeded heave at (30.5, 47.07) stands
#                         five blocks ahead.
#   heaved-board          the seeded heaved board at (30.5, 47.07) at
#                         arm's length, from the west (lit).
#   fallen-sign           the seeded fallen sign at (40.5, 56.0) — the six-
#                         block board that came off a false front and lies
#                         on the east boardwalk — at arm's length.
#   fallen-sign-topdown   the same sign from directly above and behind its
#                         south end, the angle at which a six-block pale
#                         board on a plank walk cannot be missed — it rules
#                         out "not drawn" before the read can conclude
#                         "blends in".
#   fallen-sign-north     the sign looked down its length from the north,
#                         the three-quarter read a player walking the
#                         boardwalk actually gets.
#
# Two instrument errors, recorded because each cost a pass.
#
# 1. **The yaw sign.** The client's yaw runs dir = (-sin yaw, -cos yaw), so
#    yaw 0 looks south (-z), -pi/2 east, +pi/2 west, pi north
#    (props-closeups.sh's own note). To look at a target to the NORTH-EAST
#    of the camera the yaw is NEGATIVE (atan2(-dx, -dz)); the first pass
#    used +2.46/+2.58 for two north-east targets and both cameras faced
#    north-WEST — the fallen-sign shot came back with the wagon in frame
#    and no sign.
#
# 2. **The decimal spawn.** The first pass also spawned six cameras at
#    decimal coordinates ("40.5,45" and the like) — and the server parsed
#    `--spawn` as (i32, i32), so a decimal failed the parse SILENTLY and
#    every one of those six players started at the world's own spawn point
#    (8.5, 8.5), in the country, not on the boardwalk. The six frames were
#    pictures of terrain the reads politely described as boardwalk. The
#    server now parses the spawn as a point and lands on the cell that
#    contains it (westworld-server main.rs, `parse_spawn`, with tests), and
#    the spawns below are integers on the cells the shot stands on — the
#    eye telemetry in each shot's output is the check that the camera is
#    where the shot thinks it is.
#
# Same rules as props-closeups.sh: every server fresh, `--no-world` so the
# proof cannot write the world it measures, on its own port, every shot
# `--clean`.
#
#   tools/proofs/sag-peel-closeups.sh
set -uo pipefail
cd "$(dirname "$0")/../.."

mkdir -p docs/proofs

port=8190

# name                     x     z     yaw       pitch
shots=(
  "facade-hotel-d107cam 37   38   -1.5708  0.0"
  "facade-hotel-clear   37   43   -1.5708  0.0"
  "facade-hotel-upper   34   38   -1.5708  0.25"
  "facade-telegraph     37   61   -1.5708  0.0"
  "walk-east-down       40   45   3.14159  -0.55"
  "walk-west-down       30   52   0.0      -0.55"
  "heaved-board         29   45   -2.575   -0.6"
  "fallen-sign          40   51   3.14159  -0.55"
  "fallen-sign-topdown  40   52   3.14159  -1.0"
  "fallen-sign-north    41   60   0.219    -0.55"
)

shoot() {
  local name="$1" x="$2" z="$3" yaw="$4" pitch="$5"
  local out="docs/proofs/closeup-d116-$name.png"

  echo "=== sag-peel/$name (port $port) spawn $x,$z yaw $yaw pitch $pitch"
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
ls -l docs/proofs/closeup-d116-*.png
exit "$failed"