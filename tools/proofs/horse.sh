#!/usr/bin/env bash
# The horse proof: walk to the saloon's horse, mount it, ride the street,
# get off — and the same keys against a server with the horses taken away
# (`--no-horse`, D38). A picture of somebody riding proves nothing if the
# same camera shows a horse when there is none. The rider itself is
# photographed by a second tab: your own rider is never drawn (the camera
# is inside its head), so `horse-rider.png` is the only picture of the
# seated figure the cast's treatment is proved against (D91).
#
#   tools/proofs/horse.sh
#
# Both servers run with `--no-world`, so the proof cannot write to the world
# file it measures, and each on its own port, so a server left running by an
# earlier session cannot answer instead of the one this script started.
set -uo pipefail
cd "$(dirname "$0")/../.."

mkdir -p docs/proofs

# The player starts in the middle of the street, six blocks south of the
# saloon's horse, facing north. The street runs north (+z); yaw pi is north.
# `--spawn` takes whole columns. A fractional one is not a column: since
# D116 the server lands it on the cell that contains it, where before the
# parse failed quietly and the player started at the world's own spawn.
# Whole columns keep the shot where this proof means it.
spawn="34,16"
port=8170
failed=0

run() {
  local name="$1" expect="$2"
  shift 2
  local flags=(--port "$port" --no-world --spawn "$spawn" "$@")
  echo "=== $name (port $port) ${flags[*]}"
  ./target/release/westworld-server "${flags[@]}" >"/tmp/westworld-$port.log" 2>&1 &
  local pid=$!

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

  python3 tools/proofs/horse.py --url "http://localhost:$port" \
    --out "docs/proofs/$name" --expect-horses "$expect" || failed=1

  kill "$pid" 2>/dev/null
  wait "$pid" 2>/dev/null
  port=$((port + 1))
}

run horse 4 || failed=1
# The control isolates the horses: --no-npc as well, because the townsman
# is a body too (228 entity triangles, D49) and the control's claim is
# that the frame holds no *horse* — a stale assertion here failed the whole
# proof once the townsman landed after it was written. The same thing
# happened again when the saloon's doors landed (D142): a door pair is
# 272 entity triangles in any town, so the control takes the town away too
# (--no-town). The control's claim is still that the frame holds no *horse*,
# and the triangle proxy still has exactly one possible cause: a horse.
run horse 0 --no-horse --no-npc --no-animals --no-town || failed=1

echo
echo "pictures:"
ls -l docs/proofs/horse-*.png
exit "$failed"
