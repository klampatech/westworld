#!/usr/bin/env bash
# D141 fourth pass (roadmap F5's art half) — the two that did not read.
#
# The bright pass fixed contrast on all ten and the contact sheet said so: the
# eye, the wheel and the horseshoe read at 32x32. Two did not.
#
#   standing-outlaw   came back as a **treble clef**. A coiled snake is a curl
#                     with a head on it, and at 32 pixels a curl with a head on
#                     it is a musical symbol. This is the third generation the
#                     snake has failed — first as lettering, then as an
#                     ampersand, now as notation — and the lesson is the same
#                     each time: a device that is *one curve* cannot survive
#                     this size. An outlaw is asked for as a skull instead,
#                     which is a shape with holes in it and reads at any size.
#   standing-stranger the boot is identifiable but "the dark shape blends
#                     together". The boot has a shaft, a foot and a heel — three
#                     masses that merge when they are a block wide. It is asked
#                     for again, but as one thick mass with the heel cut out.
set -u

HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="$HERE/standing/final"
mkdir -p "$OUT"

BASE="Hand-painted western game art. ONE round frontier town badge, seen from directly above, perfectly centred, filling eighty percent of the frame. The badge is BRIGHT POLISHED SILVER and strongly lit: a wide, gleaming silver rim around a BRIGHT, LIGHT, POLISHED SILVER field — the whole badge reads bright against the dark wood. The device raised in the centre of that bright field is a BOLD SIMPLE SOLID BLACK SILHOUETTE — thick solid shapes, high contrast, readable as a flat shape at a glance. No engraving, no filigree, no scrollwork, no fine detail, no texture inside the device. Flat even lighting, no strong cast shadow. Background: plain dark weathered wooden planks and nothing else on the wood. No lettering, no words, no numbers, no arc of decoration, no rim text, no artist signature, no watermark, no copyright mark in any corner. NOT photorealistic hyper-detail, NOT pixel art, no texel grid, NOT Minecraft, no bright green grass, no blue sky."

gen() {
  local id="$1" device="$2"
  echo "=== $id ==="
  mmx image generate \
    --prompt "$BASE The device is: $device" \
    --aspect-ratio 1:1 --n 2 --out-dir "$OUT" --out-prefix "$id" --timeout 300 2>&1 | tail -3
}

gen standing-outlaw \
  "a human skull in solid black silhouette, seen from the front: a rounded cranium, two large empty eye sockets, a triangular nose hole and a row of teeth"

gen standing-stranger \
  "a single western cowboy boot in solid black silhouette, seen from the side: ONE thick connected mass, a tall shaft at the back, a pointed toe at the front, and the heel cut away as a clean notch so the boot does not read as a blob"

echo "=== done ==="
ls -la "$OUT"
