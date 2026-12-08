#!/usr/bin/env python3
"""Is the facade's striping the plank tile's own grain, or mesher banding?

The graphics focus names one artifact and one question: the sunlit facades
show periodic luminance dips, and the handoff asks who put them there. The
answer has to be measured, because the two candidates live in different
places and behave differently:

  * **The plank tile's grain** lives in the texture. `weathered_planks`
    paints four boards per 32px tile; the dark board gaps sit at
    `fract(v*4) < 0.07`, so on any wall they are locked to the **world grid**
    — every 0.25 blocks, at the same tile-relative phase everywhere, with
    the same depth wherever the light is constant. Rule 5's weathering,
    wanted.
  * **Mesher banding** lives in the vertex light. It shows up as luminance
    structure that is *not* locked to the tile grid: broad bands at block or
    chunk scale, steps at quad-merge boundaries, gradients the tile cannot
    explain. Not wanted.

The test. For a head-on shot of a west-facing wall (yaw = -pi/2, pitch 0),
the wall plane is parallel to the image plane, so the mapping from image
rows to world coordinates is linear and calibrated by the camera's own
constants:

    focal        = (H/2) / tan(FOV/2)          FOV = 70 deg, game.rs
    px per block = focal / d                   d = wall_x - eye_x
    world y      = eye_y + (H/2 - row) * d / focal
    world z      = eye_z + (col - W/2) * d / focal

The expected luminance of a cleanly lit plank wall is then the atlas's own
`weathered_planks` tile — **the variant the position hash picks for that
very block**, not an average — sampled at `fract(world coord)`, times a
constant light. This script:

  1. extracts the four plank tiles from `assets/textures/atlas.png` and
     reproduces `position_hash` (crates/westworld-core/src/atlas.rs), so the
     expected profile is the tile the mesher actually drew,
  2. measures the vertical and horizontal luminance profiles of a chosen
     box of the wall,
  3. fits the expected profile (phase and gain only — the eye position is
     fitted, not assumed, so a spawn snap does not fail the test), and
     reports the correlation and the share of the profile's variance the
     tile explains,
  4. reports the autocorrelation's dominant period in px and in blocks, so
     a period that is *not* the board period (0.25 blocks) or the tile
     (1 block) names itself,
  5. detrends each profile with a half-block moving average and reports what
     survives: broad structure at block scale or above is mesher banding,
  6. for the horizontal profile, notes that the tile promises only faint
     vertical structure (nails, grain) — strong vertical periodicity there
     is joinery or mesher, not grain.

Usage:
  measure_facade.py IMAGE --wall-x 42 --eye-x 37.5 --eye-z 38.5 \\
      [--eye-y 65.62] [--box x0 y0 x1 y1] [--label NAME]

Only head-on east-facing shots (yaw = -pi/2, pitch 0) are calibrated; for
anything else, the profiles are still reported but the block-scale numbers
are not trustworthy.
"""
from __future__ import annotations

import argparse
import json
import sys

import numpy as np
from PIL import Image

FOV_DEG = 70.0  # crates/westworld-client/src/game.rs, FOV
TILE = 32  # tools/asset-gen/src/materials.rs, TILE
MASK64 = (1 << 64) - 1


def luminance(arr: np.ndarray) -> np.ndarray:
    a = arr.astype(np.float64)
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    return (r * 0.299 + g * 0.587 + b * 0.114)


def position_hash(x: int, y: int, z: int) -> int:
    """crates/westworld-core/src/atlas.rs, position_hash — FNV-1a over the
    little-endian bytes of the three i64 coordinates, then h ^ (h >> 29)."""
    h = 0xCBF29CE484222325
    for v in (x, y, z):
        for b in (v & MASK64).to_bytes(8, "little"):
            h ^= b
            h = (h * 0x100000001B3) & MASK64
    return h ^ (h >> 29)


def plank_tiles(atlas_png: str) -> list[np.ndarray]:
    """The four weathered_planks tiles as luminance arrays, variant order
    as the manifest lists them (the mesher indexes tiles by hash % len)."""
    img = np.asarray(Image.open(atlas_png).convert("RGB")).astype(np.float64)
    manifest = json.load(open(atlas_png.replace("atlas.png", "atlas.json")))
    entry = next(m for m in manifest["materials"]
                 if m["name"] == "weathered_planks")
    tiles = []
    for t in sorted(entry["tiles"], key=lambda t: t["index"]):
        tile = img[t["y"] : t["y"] + t["h"], t["x"] : t["x"] + t["w"]]
        tiles.append(luminance(tile))
    return tiles


def expected_vertical(world_y: np.ndarray, wall_x: int,
                      z_block: int, tiles: list[np.ndarray]) -> np.ndarray:
    """The expected luminance of each world-y sample: the tile the hash
    picks for block (wall_x, floor(y), z_block), sampled at fract(y)."""
    out = np.empty(len(world_y))
    for i, y in enumerate(world_y):
        block_y = int(np.floor(y))
        variant = position_hash(wall_x, block_y, z_block) % len(tiles)
        v = np.mod(y, 1.0)
        row = min(int(v * TILE), TILE - 1)
        out[i] = tiles[variant][row].mean()
    return out


def expected_horizontal(world_z: np.ndarray, wall_x: int,
                        y_block: int, tiles: list[np.ndarray]) -> np.ndarray:
    """The same, along the wall's z axis: tile for (wall_x, y_block, z),
    sampled at fract(z) — the tile's u axis."""
    out = np.empty(len(world_z))
    for i, z in enumerate(world_z):
        block_z = int(np.floor(z))
        variant = position_hash(wall_x, y_block, block_z) % len(tiles)
        u = np.mod(z, 1.0)
        col = min(int(u * TILE), TILE - 1)
        out[i] = tiles[variant][:, col].mean()
    return out


def fit_profile(measured: np.ndarray, expected: np.ndarray) -> dict:
    """Fit measured ~ gain * expected(phase), least squares over phase.

    The phase is the eye-position offset: the tile grid is locked to the
    world, but the exact world coordinate of the image's centre row depends
    on the eye, and a spawn snap or a half-block offset moves it. Fitting
    the phase tests the *structure*, not the arithmetic.
    """
    m = measured - measured.mean()
    best = None
    step = max(1, len(measured) // 400)
    for phase_px in np.arange(0, len(measured), step):
        shifted = np.roll(expected, int(round(phase_px)))
        e = shifted - shifted.mean()
        denom = float(np.dot(e, e))
        if denom <= 0:
            continue
        gain = float(np.dot(m, e)) / denom
        resid = m - gain * e
        score = float(np.dot(resid, resid))
        if best is None or score < best["resid_ss"]:
            best = {
                "phase_px": float(phase_px),
                "gain": gain,
                "resid_ss": score,
                "corr": float(np.dot(m, e) / np.sqrt(np.dot(m, m) * denom)),
            }
    total = float(np.dot(m, m))
    best["explained"] = 1.0 - best["resid_ss"] / total if total > 0 else 0.0
    return best


def dominant_period(profile: np.ndarray) -> float:
    """The autocorrelation's strongest peak away from zero lag; nan when
    the profile is too short to speak of one."""
    p = profile - profile.mean()
    n = len(p)
    if n < 12:
        return float("nan")
    ac = np.correlate(p, p, mode="full")[n - 1 :]
    # Ignore lags under 4 px: the board-gap itself is a few px wide and its
    # own width would otherwise dominate the spectrum.
    ac[:4] = 0.0
    return float(np.argmax(ac))


def detrended(profile: np.ndarray, window_px: int) -> np.ndarray:
    """Profile minus its moving average — what survives at larger scales."""
    kernel = np.ones(window_px) / window_px
    smooth = np.convolve(profile, kernel, mode="same")
    return profile - smooth


def report(name: str, profile: np.ndarray, expected: np.ndarray,
           px_per_block: float) -> None:
    print(f"  {name}: {len(profile)} samples")
    lag = dominant_period(profile)
    if not np.isnan(lag):
        print(f"    dominant autocorrelation period: {lag:.0f}px "
              f"= {lag / px_per_block:.3f} blocks "
              f"(board grid 0.25, tile 1.0)")
    fit = fit_profile(profile, expected)
    print(f"    per-block tile fit: corr {fit['corr']:.3f}, "
          f"explained {fit['explained'] * 100:.1f}% of the profile's "
          f"variance, phase {fit['phase_px']:.0f}px, gain {fit['gain']:.2f}")
    print(f"    raw std: {np.std(profile):.2f} lum")
    # The mesher-banding test: what survives a half-block detrend.
    half_block = max(4, int(round(0.5 * px_per_block)))
    if len(profile) > 2 * half_block + 12:
        resid = detrended(profile, half_block)
        core = resid[half_block:-half_block]
        rlag = dominant_period(core)
        rlag_s = f"{rlag:.0f}px ({rlag / px_per_block:.2f} blocks)" \
            if not np.isnan(rlag) else "n/a"
        print(f"    detrended (window {half_block}px = 0.5 blocks): "
              f"std {np.std(core):.2f}, max |dev| {np.max(np.abs(core)):.2f}, "
              f"dominant period {rlag_s}")
    else:
        print("    detrended: profile too short for a half-block window")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("image")
    ap.add_argument("--wall-x", type=float, required=True,
                    help="x of the wall plane the camera faces (head-on)")
    ap.add_argument("--eye-x", type=float, required=True)
    ap.add_argument("--eye-z", type=float, required=True)
    ap.add_argument("--eye-y", type=float, default=65.62,
                    help="eye height; default is the flat-town-pad value")
    ap.add_argument("--box", type=int, nargs=4, metavar=("x0", "y0", "x1", "y1"),
                    default=None, help="wall region; default is the whole frame")
    ap.add_argument("--label", default="image")
    ap.add_argument("--atlas", default="assets/textures/atlas.png")
    ap.add_argument("--dump", default=None,
                    help="write measured/expected/residual profiles as JSON")
    args = ap.parse_args()

    img = np.asarray(Image.open(args.image).convert("RGB"))
    h, w = img.shape[:2]
    box = args.box or (0, 0, w, h)
    x0, y0, x1, y1 = box
    region = img[y0:y1, x0:x1]

    focal = (h / 2.0) / np.tan(np.radians(FOV_DEG) / 2.0)
    d = args.wall_x - args.eye_x
    if d <= 0:
        print("the camera is not west of the wall; this tool calibrates "
              "head-on east-facing shots only", file=sys.stderr)
        return 1
    px_per_block = focal / d

    tiles = plank_tiles(args.atlas)

    rows = np.arange(y0, y1)
    world_y = args.eye_y + (h / 2.0 - rows) * d / focal
    cols = np.arange(x0, x1)
    world_z = args.eye_z + (cols - w / 2.0) * d / focal

    # The box's own block columns, for the per-block tile expectation.
    z_lo, z_hi = world_z.min(), world_z.max()
    y_lo, y_hi = world_y.min(), world_y.max()
    z_blocks = sorted(set(int(np.floor(z)) for z in world_z))
    y_blocks = sorted(set(int(np.floor(y)) for y in world_y))
    if len(z_blocks) > 3 or len(y_blocks) > 12:
        print(f"   note: the box spans {len(z_blocks)} z-blocks and "
              f"{len(y_blocks)} y-blocks; the per-block expectation uses the "
              f"middle block column/row", file=sys.stderr)
    z_mid = z_blocks[len(z_blocks) // 2]
    y_mid = y_blocks[len(y_blocks) // 2]

    print(f"== {args.label}: {args.image}  box={box}")
    print(f"   calibration: focal {focal:.1f}px, wall distance {d:.2f} blocks, "
          f"{px_per_block:.1f}px per block")
    print(f"   box spans z [{z_lo:.2f}, {z_hi:.2f}], y [{y_lo:.2f}, {y_hi:.2f}]; "
          f"expecting tile column z={z_mid}, row y={y_mid}")
    print(f"   board-gap grid: every {0.25 * px_per_block:.1f}px "
          f"(0.25 blocks); tile: {px_per_block:.1f}px")

    # Vertical profile: mean luminance of each row across the box. Each row
    # is a different block, so the expectation is per-row (variant by hash).
    vert = luminance(region).mean(axis=1)
    exp_vert = expected_vertical(world_y, int(args.wall_x), z_mid, tiles)
    report("vertical (world y)", vert, exp_vert, px_per_block)
    if args.dump:
        fit = fit_profile(vert, exp_vert)
        shifted = np.roll(exp_vert, int(round(fit["phase_px"])))
        resid = (vert - vert.mean()) - fit["gain"] * (shifted - shifted.mean())
        json.dump({
            "rows": rows.tolist(),
            "world_y": world_y.tolist(),
            "measured": vert.tolist(),
            "expected": shifted.tolist(),
            "residual": resid.tolist(),
            "px_per_block": px_per_block,
        }, open(args.dump, "w"))
        print(f"   wrote {args.dump}")

    # Horizontal profile: mean luminance of each column down the box.
    horiz = luminance(region).mean(axis=0)
    exp_horiz = expected_horizontal(world_z, int(args.wall_x), y_mid, tiles)
    report("horizontal (world z)", horiz, exp_horiz, px_per_block)

    # The tile's own gap depth, for the record.
    tile_mean = np.mean([t.mean() for t in tiles])
    darkest = min(t.min() for t in tiles)
    print(f"   tile lum: mean {tile_mean:.1f}, darkest row-mean "
          f"{darkest:.1f} — the grain's own dip is "
          f"{(1 - darkest / tile_mean) * 100:.0f}% of the tile's mean")
    return 0


if __name__ == "__main__":
    sys.exit(main())