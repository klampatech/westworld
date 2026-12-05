#!/usr/bin/env bash
# Phase 1's second unit: the herd is hunted, the meat is eaten, and the
# hunger bar finally has a way back (D57).
#
#   tools/proofs/hunt.sh
#
# Two servers on two ports: the town country with its herd of eight, and
# the --no-animals control (D38). The script refuses to run against a port
# something already answers on, so a server left behind by an earlier
# session cannot answer for it.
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

python3 tools/proofs/hunt.py --base-port 8270 \
  --out docs/proofs/hunt --report /tmp/westworld-hunt.json
status=$?

echo
echo "pictures:"
ls -l docs/proofs/hunt-*.png 2>/dev/null
exit "$status"
