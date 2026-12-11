#!/usr/bin/env bash
# Phase 2, F2: jobs that pay — the board's postings become contracts, the
# server tracks the objective, completing it pays money into the purse, and
# the posting leaves the open board.
#
#   tools/proofs/jobs.sh [port]
#
# Seven server phases over one `.world/`: the take and the by-name refusal,
# the kill that pays, the paid stamp, the delivery that pays at the store's
# counter, the reach that pays at the tower's middle, and the whole loop
# closed with every card worn paid. The player's name is the browser's own,
# so the purse and the job ride the restart exactly as a person's would. The
# script refuses to run against a port something already answers on.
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

python3 tools/proofs/jobs.py --base-port "${1:-8470}" \
  --out docs/proofs/jobs --report /tmp/westworld-jobs.json
status=$?

echo
echo "pictures:"
ls -l docs/proofs/jobs-*.png 2>/dev/null
exit "$status"
