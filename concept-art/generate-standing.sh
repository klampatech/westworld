#!/usr/bin/env bash
# D141 (roadmap F5's art half): the town's ladder of standing.
#
# Five struck town badges, one per rank, generated as five whole frames rather
# than one sheet — D137's lesson: a sheet can come out right in the cells that
# were asked for and wrong in the ones that were not, and a wrong cell in a
# five-cell sheet is a fifth of the ladder. Each is a whole frame, reviewed on
# its own, and only then committed.
#
# The art direction is restated in full in every prompt, because the model
# forgets it between calls (the runbook's rule).
set -u

HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="$HERE/standing"
mkdir -p "$OUT"

BASE="Hand-painted western game art, weathered and aged. One warm low sun from the west, long violet shadows. Warm earthy palette: dust ochre, weathered timber brown, tarnished silver, deep indigo shadow. NOT photorealistic hyper-detail, NOT pixel art, no texel grid, NOT Minecraft, no text, no letters, no numbers, no watermark, no bright green grass, no blue sky. One object centred on dark weathered wooden planks, seen from directly above, filling most of the frame, high contrast, a bold simple silhouette that reads at small size."

gen() {
  local id="$1" device="$2"
  echo "=== $id ==="
  mmx image generate \
    --prompt "$BASE A round struck tarnished-silver frontier town badge, embossed with $device, the device raised in relief against a plain field with a beaded rim." \
    --aspect-ratio 1:1 --out "$OUT/$id.png" --timeout 300 2>&1 | tail -2
  if [ -s "$OUT/$id.png" ]; then
    echo "OK $id $(stat -c %s "$OUT/$id.png") bytes"
  else
    echo "FAIL $id"
  fi
}

gen standing-outlaw   "a coiled rattlesnake"
gen standing-suspect  "an open human eye"
gen standing-stranger "a single boot print"
gen standing-citizen  "a spoked wagon wheel"
gen standing-friend   "a horseshoe"

echo "=== done ==="
ls -la "$OUT"