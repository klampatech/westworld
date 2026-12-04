#!/usr/bin/env bash
# The mouse proof: click to lock, look around, left click to break, right
# click to place — driven by a real pointer, the first proof that is not
# pointed by `set_look`. Pointer lock was broken because `pointerlockchange`
# fires at the document and does not bubble, so the listener that sat on the
# window never ran and the client never knew the pointer was locked.
#
#   tools/proofs/mouse.sh
#
# The server runs `--no-world`, so the proof cannot write to the world file
# it measures, and on its own port, so a server left running by an earlier
# session cannot answer instead of the one this script started.
set -uo pipefail
cd "$(dirname "$0")/../.."

mkdir -p docs/proofs

# The spawn is the middle of the town's street; the proof aims the camera at
# the flat pad in front of it and breaks and places there.
spawn="34,16"
port=8190

./target/release/westworld-server --port "$port" --no-world --spawn "$spawn" \
  >/tmp/westworld-$port.log 2>&1 &
pid=$!

up=0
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
  exit 1
fi

python3 tools/proofs/mouse.py --url "http://localhost:$port" --out docs/proofs/mouse
failed=$?

kill "$pid" 2>/dev/null
wait "$pid" 2>/dev/null

echo
echo "pictures:"
ls -l docs/proofs/mouse-*.png
exit "$failed"