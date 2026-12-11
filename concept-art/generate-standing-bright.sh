#!/usr/bin/env bash
# D141 third pass (roadmap F5's art half) — the readability pass.
#
# The first two passes produced five clean, correct emblems and they still did
# not work, because a 32x32 atlas tile cannot hold fine relief. The contact
# sheet said it plainly: the sheriff's star reads ("bright, sharply defined,
# fills much of its tile") and these do not ("internal detail is very dark",
# "too small and poorly cropped"). The star reads because it is a **bold
# silhouette**; a struck badge with engraved detail dissolves at this size.
#
# So the device is asked for as a shape, not as an object: thick, flat, high
# contrast against a dark recessed field, with a bright rim to give the badge
# its edge. Everything that spends pixels on texture is forbidden by name.
set -u

HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="$HERE/standing/bright"
mkdir -p "$OUT"

BASE="Hand-painted western game art. ONE round frontier town badge, seen from directly above, perfectly centred, filling eighty percent of the frame. The badge is BRIGHT POLISHED SILVER and strongly lit: a wide, gleaming silver rim around a BRIGHT, LIGHT, POLISHED SILVER field — the whole badge reads bright against the dark wood. The device raised in the centre of that bright field is a BOLD SIMPLE SOLID BLACK SILHOUETTE — thick solid shapes, solid BLACK against that bright silver field, high contrast, readable as a flat shape at a glance. No engraving, no filigree, no scrollwork, no fine detail, no texture inside the device, no stippling. Flat even lighting, no strong cast shadow. Background: plain dark weathered wooden planks and nothing else on the wood. No lettering, no words, no numbers, no arc of decoration, no rim text, no artist signature, no watermark, no copyright mark in any corner. NOT photorealistic hyper-detail, NOT pixel art, no texel grid, NOT Minecraft, no bright green grass, no blue sky."

gen() {
  local id="$1" device="$2"
  echo "=== $id ==="
  mmx image generate \
    --prompt "$BASE The device is: $device" \
    --aspect-ratio 1:1 --n 2 --out-dir "$OUT" --out-prefix "$id" --timeout 300 2>&1 | tail -3
  ls -la "$OUT/${id}"* 2>/dev/null
}

gen standing-outlaw \
  "a coiled rattlesnake in solid dark silhouette: one spiral coil, a triangular head raised at the top, a segmented rattle at the tail"

gen standing-suspect \
  "a single open human eye in solid dark silhouette: an almond shape with a round pupil"

gen standing-stranger \
  "a single western cowboy boot in solid dark silhouette, upright in profile, high heel and angled toe"

gen standing-citizen \
  "a wagon wheel in solid dark silhouette: a round rim with six straight spokes and a hub"

gen standing-friend \
  "a horseshoe in solid dark silhouette, curved in a U with the two ends at the bottom"

echo "=== done ==="
ls -la "$OUT"
