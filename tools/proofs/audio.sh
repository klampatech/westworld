#!/usr/bin/env bash
# The sound proof: what the page actually played — which buffers decoded,
# how often each one started, and the two beds' gains — against a country
# with a town, and the same script against a country without one (D38),
# where the town's ambience must be silent.
#
#   tools/proofs/audio.sh
#
# A headless browser has no ears, so this proof does not claim to hear
# anything: it records what the page's own audio graph says it started (see
# `crates/westworld-client/src/audio.rs`). Both servers run with `--no-world`
# so the proof cannot write to a world file it measures, and each on its own
# port so a server left running by an earlier session cannot answer instead
# of the one this script started.
set -uo pipefail
cd "$(dirname "$0")/../.."

mkdir -p docs/proofs

failed=0
port=8191

run() {
  local name="$1" expect="$2"
  shift 2
  local flags=(--port "$port" --no-world --spawn 34,27 "$@")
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

  python3 tools/proofs/audio.py --url "http://localhost:$port" \
    --out "docs/proofs/audio-$name" --expect-town "$expect" \
    --report "/tmp/westworld-audio-$name.json" || failed=1

  kill "$pid" 2>/dev/null
  wait "$pid" 2>/dev/null
  port=$((port + 1))
}

# The town is on in the first run: the street's ambience must be audible.
run the-street 1 || failed=1
# The control is the same script against --no-town: the server publishes no
# town, so the ambience bed must be silent there and nowhere else.
run no-town 0 --no-town || failed=1

echo
echo "pictures:"
ls -l docs/proofs/audio-*.png
exit "$failed"