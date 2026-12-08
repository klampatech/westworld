#!/usr/bin/env python3
"""Measure how much of a street reads as cast shadow versus sunlit.

The graphics-overhaul loop (art-runbook) needs a number, not a mood. This
script classifies every pixel of a picture into the four populations the
palette report and the D92/D93 shadow work already use, then reports the
street's shadow coverage.

Populations (thresholds fixed by the D92/D93 measurements, not tuned per
image — the same thresholds are applied to the concept and to the game, so
the comparison is fair):

  plum cast shadow   lum < 90 and blue >= red - 8
                     the cool mauve/violet a surface reads when the one low
                     sun is blocked and only the sky's fill reaches it.
  warm lit           red > blue + 12 and lum >= 90
                     road or wall wearing the sun.
  warm dark          red > blue + 12 and lum < 90
                     a warm surface turned away from the sun — building
                     faces, not cast shadow.
  other              everything else (sky, haze, water, glass...).

The street's shadow coverage is reported two ways:

  plum share         plum / all pixels in the box — how much of the framed
                     street is dark-plum cast shadow.
  shadow ratio       plum / (plum + warm lit) — of the surfaces that are
                     clearly *either* cast-shadowed or sunlit, what share is
                     shadowed. This is the apples-to-apples number: it drops
                     the warm-dark building faces and the sky, which are not
                     the road.

Usage:
  measure_street.py IMAGE [--box x0 y0 x1 y1] [--label NAME]

With no --box the whole frame is measured. Run it on the concept and on the
game's street shot with street-sized boxes and compare the shadow ratios.
"""
from __future__ import annotations

import argparse
import sys

import numpy as np
from PIL import Image


def classify(arr: np.ndarray) -> dict[str, np.ndarray]:
    """Split an HxWx3 uint8 array into the four named populations."""
    a = arr.astype(np.int32)
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    # Rec. 601 luminance, integer-safe (int32, never int16).
    lum = (r * 299 + g * 587 + b * 114) // 1000
    plum = (lum < 90) & (b >= r - 8)
    warm_lit = (r > b + 12) & (lum >= 90)
    warm_dark = (r > b + 12) & (lum < 90)
    classified = plum | warm_lit | warm_dark
    return {
        "plum": plum,
        "warm_lit": warm_lit,
        "warm_dark": warm_dark,
        "other": ~classified,
    }


def report(path: str, box: tuple[int, int, int, int] | None, label: str) -> None:
    img = Image.open(path).convert("RGB")
    arr = np.asarray(img)
    if box is not None:
        x0, y0, x1, y1 = box
        arr = arr[y0:y1, x0:x1]
    pops = classify(arr)
    total = arr.shape[0] * arr.shape[1]
    counts = {k: int(v.sum()) for k, v in pops.items()}
    plum = counts["plum"]
    warm_lit = counts["warm_lit"]
    denom = plum + warm_lit
    ratio = (plum / denom * 100.0) if denom else 0.0
    print(f"== {label}: {path}" + (f"  box={box}" if box else "  (full frame)"))
    print(f"   pixels: {total}")
    for k in ("plum", "warm_lit", "warm_dark", "other"):
        print(f"   {k:<9} {counts[k]:>8}  {counts[k] / total * 100:5.1f}%")
    print(f"   plum share of frame : {plum / total * 100:5.1f}%")
    print(f"   shadow ratio        : {ratio:5.1f}%  (plum / (plum + warm lit))")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("image", help="PNG to measure")
    ap.add_argument("--box", type=int, nargs=4, metavar=("x0", "y0", "x1", "y1"),
                    help="street region to measure; default is the full frame")
    ap.add_argument("--label", default="image", help="name printed in the report")
    args = ap.parse_args()
    box = tuple(args.box) if args.box else None
    report(args.image, box, args.label)
    return 0


if __name__ == "__main__":
    sys.exit(main())