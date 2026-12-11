#!/usr/bin/env bash
# D141 retry pass (roadmap F5's art half).
#
# The first pass at generate-standing.sh came back five-for-five in file size
# but three-for-five in content, which is the lesson D137 already taught about
# sheets: a generation that *succeeded* is not a generation that *reads*.
#
#   standing-outlaw   rim lettering the prompt forbade, a stray rope knot on
#                     the plank beside it, and a watermark in the corner
#   standing-citizen  a watermark in the corner
#   standing-stranger a hand, not a boot print — "print" read as handprint
#
# standing-suspect and standing-friend were clean and are not regenerated.
#
# What changed: the base prompt now forbids the signature and the rim lettering
# by name (a watermark is not a "text" the model recognises it must avoid, so
# it has to be asked for separately), and "a single boot print" became
# "a single western cowboy boot, upright, seen from the side" — an object, not
# an impression, because an impression is what the model turned into a hand.
set -u

HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="$HERE/standing/retry"
mkdir -p "$OUT"

BASE="Hand-painted western game art, weathered and aged. One warm low sun from the west, long violet shadows. Warm earthy palette: dust ochre, weathered timber brown, tarnished silver, deep indigo shadow. NOT photorealistic hyper-detail, NOT pixel art, no texel grid, NOT Minecraft, no bright green grass, no blue sky. One object centred on dark weathered wooden planks, seen from directly above, filling most of the frame, high contrast, a bold simple silhouette that reads at small size. The badge alone on the plank with nothing else on the wood. No text, no letters, no numbers, no writing anywhere on the badge, and its rim is plain beading with no lettering. No artist signature, no signature, no watermark, no copyright mark in any corner."

gen() {
  local id="$1" device="$2" seed="$3"
  echo "=== $id ==="
  mmx image generate \
    --prompt "$BASE A round struck tarnished-silver frontier town badge, embossed with $device, the device raised in relief against a plain field." \
    --aspect-ratio 1:1 --seed "$seed" --out "$OUT/$id.png" --timeout 300 2>&1 | tail -2
  if [ -s "$OUT/$id.png" ]; then
    echo "OK $id $(stat -c %s "$OUT/$id.png") bytes"
  else
    echo "FAIL $id"
  fi
}

gen standing-outlaw   "a coiled rattlesnake" 41001
gen standing-stranger "a single western cowboy boot, upright, seen from the side" 41003
gen standing-citizen  "a spoked wagon wheel" 41004

echo "=== done ==="
ls -la "$OUT"