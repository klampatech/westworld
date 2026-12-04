#!/usr/bin/env bash
# The townsman proof: watch him leave one stop, walk the street, and arrive
# at the next — and the same cameras against a server with the townsman
# taken away (`--no-npc`, D38). A picture of a man on a street proves nothing
# if the same camera shows a man when there is none.
#
#   tools/proofs/npc.sh
#
# The world starts at 11.0 hours on an 1800-second day — seventy-five real
# seconds to the hour — so the page has time to load, settle and photograph
# him standing at the bank, and at 12:00 the schedule sends him across the
# street to the saloon.
#
# The camera is the player's own body, and the server owns it (D30), so the
# proof asks for a spawn rather than teleporting: `34,27` is the middle of the
# street, three blocks south of the crossing. That cell is chosen, not
# guessed: from it the sight line to the bank doorstep (38.5,24.5) passes
# x=36.5 at z=26.0, and the bank's porch posts are at z 20.3, 24.5 and 28.7 —
# so nothing is in the way; the line to the saloon doorstep (30.5,24.5)
# passes x=31.5 at z=25.25 and that porch's posts are at z 18.3, 24.0 and
# 29.7, and the telegraph pole at (30.5,26.5) is off the line too. Two earlier
# cameras were wrong in ways the pictures showed: `33,22` is *inside* a horse,
# and from `34,32` the post at (36.5,28.7) stands exactly on the sight line
# and hides the man completely.
#
# Both servers run with `--no-world`, so the proof cannot write to the world
# file it measures, and each on its own port, so a server left running by an
# earlier session cannot answer instead of the one this script started.
set -uo pipefail
cd "$(dirname "$0")/../.."

mkdir -p docs/proofs

spawn="34,27"
port=8180
failed=0

run() {
  local name="$1" expect="$2"
  shift 2
  local flags=(--port "$port" --no-world --spawn "$spawn" --hour 11.0 --day-length 1800 "$@")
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

  python3 tools/proofs/npc.py --url "http://localhost:$port" \
    --out "docs/proofs/$name" --expect-npcs "$expect" \
    --report "/tmp/westworld-$name.json" ${aim:+--aim "$aim"} || failed=1

  kill "$pid" 2>/dev/null
  wait "$pid" 2>/dev/null
  port=$((port + 1))
}

run npc 1 || failed=1
# The control looks at the very spot the townsman was standing on, so the two
# pictures differ by the man and by nothing else.
aim=$(python3 -c "
import json
try:
    print(','.join(str(v) for v in json.load(open('/tmp/westworld-npc.json'))['at_start']['position']))
except Exception:
    print('')
")
echo "=== the control will look at $aim"
run npc 0 --no-npc || failed=1

echo
echo "pictures:"
ls -l docs/proofs/npc-*.png
exit "$failed"
