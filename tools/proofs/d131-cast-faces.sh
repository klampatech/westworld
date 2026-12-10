#!/usr/bin/env bash
# The cast-faces proof (D131): before and after pictures of the townsman's
# FACE — eyes, brows, nose, moustache where D128 left a mannequin oval.
#
# The variable this unit changes is the MODEL BYTES, not the client: the
# face lives in tools/props/specs/townsman.json → the GLB the server serves.
# (The client wasm is byte-identical across this unit — the only client
# change is test constants — so swapping the wasm proves nothing, and the
# first draft of this proof did exactly that and photographed the NEW model
# twice, calling the smaller face "before".) So the two runs differ in
# their --root:
#
#   before = the server rooted at origin/main's throwaway worktree, serving
#            the old townsman GLB (236,852 bytes) from its own assets.
#   after  = the server rooted at this tree, serving the faced GLB
#            (292,280 bytes).
#
# Same server binary, same seed, same spawn, same daylight showcase
# (--hour 11 --day-length 86400, D125's trap), same client wasm in both.
#
#   tools/proofs/d131-cast-faces.sh
set -uo pipefail
cd "$(dirname "$0")/../.."

mkdir -p docs/proofs /tmp/ww-d131-proof

port=8381
spawn="34,16"
failed=0

# ── the two roots ──────────────────────────────────────────────────────────
echo "=== building this tree's wasm (the client both runs serve)"
tools/build-wasm.sh > /tmp/ww-d131-proof/build-after.log 2>&1 || {
  echo "the wasm build failed" >&2
  tail -5 /tmp/ww-d131-proof/build-after.log >&2
  exit 1
}

echo "=== origin/main's worktree (the before root), with its own wasm"
git worktree remove --force /tmp/ww-main 2>/dev/null
git worktree add --detach /tmp/ww-main origin/main > /dev/null || {
  echo "the worktree add failed" >&2
  exit 1
}
(cd /tmp/ww-main && tools/build-wasm.sh > /tmp/ww-d131-proof/build-before.log 2>&1) || {
  echo "the before wasm build failed" >&2
  tail -5 /tmp/ww-d131-proof/build-before.log >&2
  git worktree remove --force /tmp/ww-main 2>/dev/null
  exit 1
}

# ── the two runs ───────────────────────────────────────────────────────────
run() {
  local name="$1" root="$2" expect="$3"
  echo "=== $name (root $root, port $port)"
  ./target/release/westworld-server --root "$root" --port "$port" --no-world \
    --spawn "$spawn" --hour 11 --day-length 86400 \
    > "/tmp/ww-d131-proof/server-$port-$name.log" 2>&1 &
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
    cat "/tmp/ww-d131-proof/server-$port-$name.log" >&2
    kill "$pid" 2>/dev/null
    return 1
  fi
  # The numerical proof the server serves THIS run's townsman bytes — the
  # one variable between the two pictures.
  local size
  size=$(curl -fsS -o /dev/null -w "%{size_download}" \
    "http://localhost:$port/models/townsman/townsman-rigged.glb" || echo 0)
  echo "  townsman GLB route: $size bytes (expected $expect)"
  if [[ "$size" != "$expect" ]]; then
    echo "  THE WRONG GLB: the $name run is not serving the bytes it should" >&2
    kill "$pid" 2>/dev/null
    wait "$pid" 2>/dev/null
    return 1
  fi
  python3 tools/proofs/d131-cast-faces.py --url "http://localhost:$port" \
    --width 1920 --height 1080 \
    --out "docs/proofs/d131-cast-faces-$name" || failed=1
  kill "$pid" 2>/dev/null
  wait "$pid" 2>/dev/null
}

run before /tmp/ww-main 236852
run after . 292280

git worktree remove --force /tmp/ww-main 2>/dev/null

echo
echo "pictures:"
ls -l docs/proofs/d131-cast-faces-*.png
exit "$failed"