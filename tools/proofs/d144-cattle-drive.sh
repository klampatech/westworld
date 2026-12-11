#!/usr/bin/env bash
# The cattle-drive proof (D144, roadmap F8): before and after pictures of the
# drive — the cattle dog working the herd, the dust it kicks up, and the trail
# markers laid from the town's west gate into the open country — at the same
# cameras, in the same daylight.
#
#   before = origin/main's client against origin/main's assets: the server
#            runs from this tree (the binary is additive — a new route the
#            old client never asks for, and a block the old client renders as
#            air) but with --root pointing at a throwaway origin/main
#            worktree, so it serves the OLD assets and the OLD wasm. No old
#            server build needed.
#   after  = this tree's client against this tree's assets.
#
# Both runs use the same daylight showcase (--hour 11 --day-length 86400,
# D125's trap: the live 24-minute day is dark half the time and the whole art
# direction is invisible in the dark), at the same spawn — a point on the
# trail's own line, a few blocks from the herd —; only the client and the
# asset root swap. The server reads the client from <root>/target/wasm-
# release, so the before run's client lives in the worktree's own target.
#
#   tools/proofs/d144-cattle-drive.sh
set -uo pipefail
cd "$(dirname "$0")/../.."

mkdir -p docs/proofs /tmp/ww-d144-proof

port=8462
# The player lands on the trail's own line (the trail runs from the town's
# west gate through the world's spawn, and the spawn sits a few blocks from
# the herd), so both the trail shot and the walk to the dogs are short.
spawn="12,20"
failed=0

# ── the two clients ────────────────────────────────────────────────────────
echo "=== building this tree's wasm (after)"
tools/build-wasm.sh > /tmp/ww-d144-proof/build-after.log 2>&1 || {
  echo "the after wasm build failed" >&2
  tail -5 /tmp/ww-d144-proof/build-after.log >&2
  exit 1
}

echo "=== building the release server"
cargo build --release -p westworld-server > /tmp/ww-d144-proof/build-server.log 2>&1 || {
  echo "the server build failed" >&2
  tail -5 /tmp/ww-d144-proof/build-server.log >&2
  exit 1
}

echo "=== building origin/main's wasm (before), in a throwaway worktree"
git worktree remove --force /tmp/ww-main 2>/dev/null
git worktree add --detach /tmp/ww-main origin/main > /dev/null || {
  echo "the worktree add failed" >&2
  exit 1
}
(cd /tmp/ww-main && tools/build-wasm.sh > /tmp/ww-d144-proof/build-before.log 2>&1) || {
  echo "the before wasm build failed" >&2
  tail -5 /tmp/ww-d144-proof/build-before.log >&2
  git worktree remove --force /tmp/ww-main
  exit 1
}

# ── the two runs ───────────────────────────────────────────────────────────
run() {
  local name="$1" root="$2"
  echo "=== $name (port $port, root $root)"

  ./target/release/westworld-server --port "$port" --root "$root" --no-world \
    --spawn "$spawn" --hour 11 --day-length 86400 \
    > "/tmp/ww-d144-proof/server-$port-$name.log" 2>&1 &
  local pid=$!
  local up=0
  for _ in $(seq 1 100); do
    if curl -fsS "http://localhost:$port/players" > /dev/null 2>&1; then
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
    cat "/tmp/ww-d144-proof/server-$port-$name.log" >&2
    kill "$pid" 2>/dev/null
    return 1
  fi
  # The routes the client fetches, and the byte counts: the numerical proof
  # the server serves the built files. The before root has no cattle dog —
  # its route 404s, which is exactly what the dogless client expects.
  curl -fsS -o /dev/null -w "  cattle-dog GLB route: %{http_code} %{size_download} bytes\n" \
    "http://localhost:$port/models/cattle-dog/cattle-dog-rigged.glb" || \
    echo "  cattle-dog route: 404 (no cattle dog in this country)"
  python3 tools/proofs/d144-cattle-drive.py --url "http://localhost:$port" \
    --out "docs/proofs/d144-cattle-drive-$name" || failed=1
  kill "$pid" 2>/dev/null
  wait "$pid" 2>/dev/null
}

run before /tmp/ww-main
run after .

git worktree remove --force /tmp/ww-main 2>/dev/null

echo
echo "pictures:"
ls -l docs/proofs/d144-cattle-drive-*.png
exit "$failed"