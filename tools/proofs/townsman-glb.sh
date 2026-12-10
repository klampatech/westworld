#!/usr/bin/env bash
# The townsman GLB proof (D128): before and after pictures of the townsman.
#
#   before = origin/main's client (the box townsman), built in a throwaway
#            worktree — the wasm the last merged session shipped.
#   after  = this tree's client (the GLB townsman from tools/props/build.py).
#
# Both runs use the SAME server binary and the same daylight showcase
# (--hour 11 --day-length 86400, D125's trap: the live 24-minute day is dark
# half the time and the whole art direction is invisible in the dark), at the
# same spawn; only the client wasm swaps. The server reads the client from
# <root>/target/wasm-release, so the swap is a directory swap — and the
# tree's own wasm is put back at the end.
#
#   tools/proofs/townsman-glb.sh
set -uo pipefail
cd "$(dirname "$0")/../.."

mkdir -p docs/proofs /tmp/ww-townsman-proof

port=8379
spawn="34,16"
failed=0

# ── the two clients ────────────────────────────────────────────────────────
echo "=== building this tree's wasm (after)"
tools/build-wasm.sh > /tmp/ww-townsman-proof/build-after.log 2>&1 || {
  echo "the after wasm build failed" >&2
  tail -5 /tmp/ww-townsman-proof/build-after.log >&2
  exit 1
}
rm -rf /tmp/ww-townsman-proof/wasm-after
cp -r target/wasm-release /tmp/ww-townsman-proof/wasm-after

echo "=== building origin/main's wasm (before), in a throwaway worktree"
git worktree remove --force /tmp/ww-main 2>/dev/null
git worktree add --detach /tmp/ww-main origin/main > /dev/null || {
  echo "the worktree add failed" >&2
  exit 1
}
(cd /tmp/ww-main && tools/build-wasm.sh > /tmp/ww-townsman-proof/build-before.log 2>&1) || {
  echo "the before wasm build failed" >&2
  tail -5 /tmp/ww-townsman-proof/build-before.log >&2
  git worktree remove --force /tmp/ww-main 2>/dev/null
  exit 1
}
rm -rf /tmp/ww-townsman-proof/wasm-before
cp -r /tmp/ww-main/target/wasm-release /tmp/ww-townsman-proof/wasm-before
git worktree remove --force /tmp/ww-main

# ── the two runs ───────────────────────────────────────────────────────────
run() {
  local name="$1" wasm_dir="$2"
  echo "=== $name (port $port)"
  rm -rf target/wasm-release
  cp -r "$wasm_dir" target/wasm-release
  ./target/release/westworld-server --port "$port" --no-world --spawn "$spawn" \
    --hour 11 --day-length 86400 > "/tmp/ww-townsman-proof/server-$port.log" 2>&1 &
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
    cat "/tmp/ww-townsman-proof/server-$port.log" >&2
    kill "$pid" 2>/dev/null
    return 1
  fi
  # The route the after client fetches, and the byte count it fetches: the
  # numerical proof the server serves the built townsman file.
  curl -fsS -o /dev/null -w "  townsman GLB route: %{http_code} %{size_download} bytes\n" \
    "http://localhost:$port/models/townsman/townsman-rigged.glb" || true
  python3 tools/proofs/townsman-glb.py --url "http://localhost:$port" \
    --out "docs/proofs/d128-townsman-$name" || failed=1
  kill "$pid" 2>/dev/null
  wait "$pid" 2>/dev/null
}

run before /tmp/ww-townsman-proof/wasm-before
run after /tmp/ww-townsman-proof/wasm-after

# ── put the tree's own wasm back ───────────────────────────────────────────
rm -rf target/wasm-release
cp -r /tmp/ww-townsman-proof/wasm-after target/wasm-release

echo
echo "pictures:"
ls -l docs/proofs/d128-townsman-*.png
exit "$failed"