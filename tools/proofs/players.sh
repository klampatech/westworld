#!/usr/bin/env bash
# The second-tab proof: a second browser tab draws the first one's body, and
# the same camera with one tab draws nothing (D38).
#
#   tools/proofs/players.sh
#
# The server runs with `--no-world`, so the proof cannot write to a world
# file it measures, and with `--no-horse --no-npc --no-animals`, so the only body that can
# be in the frame is the other player's — the entity triangle count is then a
# number with exactly one possible cause. It runs on its own port, so a
# server left running by an earlier session cannot answer instead of the one
# this script started.
#
# `--no-town` keeps that one-cause rule true: the saloon's doors landed
# (D142) as 272 entity triangles in any town, a second possible cause for a
# count this proof measures as exactly the player body. The town is not the
# subject of this proof — the second tab drawing the first one's body is —
# so the town goes, and the count keeps its single cause.
set -uo pipefail
cd "$(dirname "$0")/../.."

mkdir -p docs/proofs

server=./target/release/westworld-server
if [[ ! -x "$server" ]]; then
  echo "no release server: run cargo build --release first" >&2
  exit 1
fi
if [[ ! -f target/wasm-release/client_bg.wasm ]]; then
  echo "no release client module: run tools/build-wasm.sh first" >&2
  exit 1
fi

port=8190
if curl -fsS "http://localhost:$port/players" >/dev/null 2>&1; then
  echo "port $port is already answering — refusing to run against a server this script did not start" >&2
  exit 1
fi

# 34,27 is the middle of the street, the cell the townsman proof uses: the
# sight line north along the street is clear of porch posts and rails.
"$server" --port "$port" --no-world --spawn 34,27 --no-horse --no-npc --no-animals --no-town \
  >/tmp/westworld-$port.log 2>&1 &
pid=$!

up=0
for _ in $(seq 1 100); do
  if curl -fsS "http://localhost:$port/players" >/dev/null 2>&1; then
    up=1
    break
  fi
  kill -0 "$pid" 2>/dev/null || break
  sleep 0.1
done
if [[ "$up" != "1" ]]; then
  echo "the server on port $port never answered" >&2
  cat /tmp/westworld-$port.log >&2
  kill "$pid" 2>/dev/null
  exit 1
fi

python3 tools/proofs/players.py --url "http://localhost:$port" \
  --out docs/proofs/players --report /tmp/westworld-players.json
status=$?

kill "$pid" 2>/dev/null
wait "$pid" 2>/dev/null

echo
echo "pictures:"
ls -l docs/proofs/players-*.png
exit "$status"
