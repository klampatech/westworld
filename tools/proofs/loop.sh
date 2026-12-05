#!/usr/bin/env bash
# The full loop: one script that drives the whole game the way a person
# plays it — join, walk, sprint, jump, look, break, place, watch the
# townsman, ride a horse — and then proves the world is a file: the edits
# survive a page reload and a restart of the server.
#
#   tools/proofs/loop.sh
#
# The gameplay run is against `--no-world`, so it cannot write to a world
# file it measures. Persistence runs against a **real** world file, in a
# scratch root of its own, so the repo's own `.world/` is untouched — and
# the server is restarted mid-run, because "the server was killed and
# started again" is the only way to know the file is the world's memory.
#
# Each server runs on its own port, so a server left running by an earlier
# session cannot answer instead of the one this script started.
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

play_port=8210
persist_port=8211
failed=0

port_free() {
  ! curl -fsS "http://localhost:$1/players" >/dev/null 2>&1
}

wait_up() {
  local port="$1" pid="$2"
  for _ in $(seq 1 100); do
    if curl -fsS "http://localhost:$port/players" >/dev/null 2>&1; then
      return 0
    fi
    kill -0 "$pid" 2>/dev/null || return 1
    sleep 0.1
  done
  return 1
}

for port in "$play_port" "$persist_port"; do
  if ! port_free "$port"; then
    echo "port $port is already answering — refusing to run against a server this script did not start" >&2
    exit 1
  fi
done

# --- the gameplay run -----------------------------------------------------
# The townsman is on his schedule and the clock is the server's (D50):
# starting at 11.4 with an hour worth fifty real seconds puts his set-off
# from the bank at about 45 seconds in, which is where the run is when the
# proof goes to watch him.
echo "=== the loop (port $play_port)"
"$server" --port "$play_port" --no-world --spawn 34,30 --no-survival \
  --hour 11.4 --day-length 1800 >/tmp/westworld-$play_port.log 2>&1 &
play_pid=$!
if ! wait_up "$play_port" "$play_pid"; then
  echo "the server on port $play_port never came up" >&2
  cat /tmp/westworld-$play_port.log >&2
  kill "$play_pid" 2>/dev/null
  exit 1
fi
python3 tools/proofs/loop.py --stage loop \
  --url "http://localhost:$play_port" \
  --out docs/proofs/loop || failed=1
kill "$play_pid" 2>/dev/null
wait "$play_pid" 2>/dev/null

# --- persistence: a real world file, in a scratch root ---------------------
scratch=$(mktemp -d /tmp/westworld-loop-XXXXXX)
ln -s "$PWD/assets" "$scratch/assets"
# The server reads the client module from `<root>/target/wasm-release`, so
# the scratch root needs the build's target directory too.
ln -s "$PWD/target" "$scratch/target"

start_persist() {
  "$server" --port "$persist_port" --root "$scratch" --spawn 34,30 \
    >/tmp/westworld-$persist_port.log 2>&1 &
  persist_pid=$!
  if ! wait_up "$persist_port" "$persist_pid"; then
    echo "the server on port $persist_port never came up" >&2
    cat /tmp/westworld-$persist_port.log >&2
    return 1
  fi
}

echo "=== persistence (port $persist_port, world file in $scratch)"
if start_persist; then
  python3 tools/proofs/loop.py --stage persist \
    --url "http://localhost:$persist_port" \
    --out docs/proofs/loop \
    --report "$scratch/loop-persist.json" || failed=1

  # The server is killed and started again: the generator brings the
  # country back and the file brings the holes back (D35).
  kill "$persist_pid" 2>/dev/null
  wait "$persist_pid" 2>/dev/null
  sleep 0.5

  cell=$(python3 -c "import json; r=json.load(open('$scratch/loop-persist.json')); print(','.join(map(str, r['broken'])))" 2>/dev/null)
  place=$(python3 -c "import json; r=json.load(open('$scratch/loop-persist.json')); p=r.get('placed'); print(','.join(map(str, p)) if p else '')" 2>/dev/null)

  if [[ -n "$cell" ]] && start_persist; then
    python3 tools/proofs/loop.py --stage verify \
      --url "http://localhost:$persist_port" \
      --out docs/proofs/loop \
      --cell "$cell" --place "$place" || failed=1
    kill "$persist_pid" 2>/dev/null
    wait "$persist_pid" 2>/dev/null
  else
    echo "the persist stage left no cells to verify" >&2
    failed=1
    kill "$persist_pid" 2>/dev/null
  fi
fi

rm -rf "$scratch"

echo
echo "pictures:"
ls -l docs/proofs/loop-*.png
exit "$failed"