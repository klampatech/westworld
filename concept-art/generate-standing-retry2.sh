#!/usr/bin/env bash
# D141 second retry (roadmap F5's art half).
#
# The first retry fixed the citizen (a clean spoked wheel, no watermark) and
# missed twice more:
#
#   standing-outlaw   came back as an ampersand. "A coiled rattlesnake" read as
#                     a curl, and a curl is an ampersand. The fix is to name
#                     the animal's parts — head, rattle — so there is a snake
#                     to draw rather than a shape to interpret.
#   standing-stranger the boot is right but it wears an arc of pseudo-text the
#                     prompt forbade. Naming the badge as *empty* around the
#                     device is what stops the model filling the field.
#
# Two candidates each, because a generation that succeeds is not a generation
# that reads (D137's lesson), and picking is cheaper than re-rolling blind.
set -u

HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="$HERE/standing/retry2"
mkdir -p "$OUT"

BASE="Hand-painted western game art, weathered and aged. One warm low sun from the west, long violet shadows. Warm earthy palette: dust ochre, weathered timber brown, tarnished silver, deep indigo shadow. NOT photorealistic hyper-detail, NOT pixel art, no texel grid, NOT Minecraft, no bright green grass, no blue sky. One object centred on dark weathered wooden planks, seen from directly above, filling most of the frame, high contrast. The badge alone on the plank with nothing else on the wood. The field of the badge is completely empty around the device: no lettering, no characters, no words, no numbers, no symbols, no arc of decoration, nothing but the device itself and a plain beaded rim. No artist signature, no watermark, no copyright mark in any corner."

gen() {
  local id="$1" device="$2"
  echo "=== $id ==="
  mmx image generate \
    --prompt "$BASE A round struck tarnished-silver frontier town badge whose centre is raised in relief as $device." \
    --aspect-ratio 1:1 --n 2 --out-dir "$OUT" --out-prefix "$id" --timeout 300 2>&1 | tail -3
  ls -la "$OUT/${id}"* 2>/dev/null
}

gen standing-outlaw \
  "a rattlesnake: a coiled snake with a distinct triangular head raised at the top and a segmented rattle at the end of its tail, the coils wound in a spiral"

gen standing-stranger \
  "a single western cowboy boot with a high heeled angled toe, standing upright in profile, alone in the centre of an otherwise empty field"

echo "=== done ==="
ls -la "$OUT"