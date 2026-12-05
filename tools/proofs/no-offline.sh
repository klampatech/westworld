#!/usr/bin/env bash
# The no-offline-path proof: the game cannot exist without its server
# (D13, D30 — single-player *is* a server session with one client).
#
#   tools/proofs/no-offline.sh
#
# The proof drives all four stages itself, in order: the dead port, the live
# control, the dead port again after the kill, and the structural read of the
# client's source. It refuses to run against a port something already answers
# on, so a server left behind by an earlier session cannot answer for it.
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

port=8220
python3 tools/proofs/no-offline.py --port "$port" \
  --out docs/proofs/no-offline --report /tmp/westworld-no-offline.json
status=$?

echo
echo "pictures:"
ls -l docs/proofs/no-offline-*.png 2>/dev/null
exit "$status"
