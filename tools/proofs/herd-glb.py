#!/usr/bin/env python3
"""The herd GLB proof (D130): the longhorn ox, through somebody else's eyes —
before and after, at the same camera.

The herd is an entity the **server** owns (D30): this script never moves an
ox and never decides where it wanders. It reads where the server published
them (`window.__westworld.animals()`), picks the nearest, walks the player
toward it the way a person walks (W, re-facing as the gap closes), and
photographs the herd twice — once from a few blocks off with several oxen in
frame, once close enough to read the horns.

Run it against the box-animal client (origin/main's wasm) for the before
picture and against the GLB-ox client for the after, at the same server and
the same daylight hour — `herd-glb.sh` does both. The observer's
`entity_triangles` is the numerical proof the client drew what it fetched:
the box animal is 20 boxes (240 tris each), the rigged ox 2228.

It presses the same keys a person presses (W) and clicks nothing but the Play
button; with a `--no-world` server it cannot dirty a world file (D38).

    python3 tools/proofs/herd-glb.py --url http://localhost:8391 \
        --out docs/proofs/d130-herd-after
"""

import argparse
import json
import math
import sys
import time

from playwright.sync_api import sync_playwright

ARGS = [
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--ignore-gpu-blocklist",
    "--enable-webgl",
]

HERD = 8


def state(page):
    try:
        return page.evaluate("() => window.__westworld.state()")
    except Exception:
        return {"ready": False}


def animals(page):
    try:
        return json.loads(page.evaluate("() => window.__westworld.animals()"))
    except Exception:
        return []


def wait_for(page, what, predicate, timeout=30.0):
    deadline = time.time() + timeout
    last = None
    while time.time() < deadline:
        last = state(page)
        if predicate(last):
            return last
        time.sleep(0.1)
    raise AssertionError(f"timed out waiting for {what}; last state: {last}")


def settled(s):
    """Has the client finished streaming and drawing the country round it?

    A picture taken before this is true is a picture of a half-loaded world,
    and a closeup taken then shows an ox with no ground under it.
    """
    return bool(
        s.get("ready")
        and s.get("in_flight", 1) == 0
        and s.get("dirty", 1) == 0
        and s.get("meshed", 0) >= 9
        and s.get("triangles", 0) > 2000
    )


def face(page, eye, target, pitch=0.0):
    """Point the camera at a world position. `forward(yaw) = [-sin, -cos]`."""
    dx = target[0] - eye[0]
    dz = target[2] - eye[2]
    yaw = math.atan2(-dx, -dz)
    page.evaluate("([y, p]) => window.__westworld.set_look(y, p)", [yaw, pitch])
    return yaw


# The published position of an animal is the ground under it (Herd::spawn adds
# 1.0 to the ground height), so its body sits about this far above the point
# the server publishes. Aim at the feet and the ox is out of frame: the eye is
# 1.62 m up and a 1.32 m animal's mass is below the sightline.
OX_BODY_RISE = 0.72
EYE_HEIGHT = 1.62


def face_at(page, eye, target):
    """Aim the camera at a point in space, pitch included.

    The townsman proof gets away with a fixed pitch because a man's chest is
    near eye height; an ox's is not, and at three blocks a horizontal sightline
    puts the whole animal under the bottom of the frame.
    """
    dx = target[0] - eye[0]
    dy = target[1] - (eye[1] + EYE_HEIGHT)
    dz = target[2] - eye[2]
    yaw = math.atan2(-dx, -dz)
    horizontal = math.sqrt(dx * dx + dz * dz)
    pitch = math.atan2(dy, horizontal) if horizontal > 1e-6 else 0.0
    page.evaluate("([y, p]) => window.__westworld.set_look(y, p)", [yaw, pitch])
    return yaw, pitch


def dist(a, b):
    return math.sqrt(sum((a[i] - b[i]) ** 2 for i in range(3)))


def watch(page, errors):
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on(
        "console",
        lambda m: errors.append(m.text)
        if m.type == "error" and "400" not in m.text
        else None,
    )


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="http://localhost:8391")
    parser.add_argument("--out", required=True, help="prefix for the pictures")
    parser.add_argument("--settle", type=float, default=8.0)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    report = {"url": args.url}
    errors: list[str] = []

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        page = browser.new_page(viewport={"width": args.width, "height": args.height})
        watch(page, errors)
        page.goto(args.url)

        wait_for(page, "the client to become ready", lambda s: s.get("ready"), 60.0)
        # The title screen hides the picture behind its own logo: the Play
        # button goes first, the explicit affordance (D64).
        page.click("#play")
        time.sleep(args.settle)
        wait_for(page, "the country to finish loading", settled, 60.0)
        wait_for(
            page,
            "the server to publish the herd",
            lambda s: s.get("animals", 0) > 0,
            30.0,
        )

        published = animals(page)
        report["herd"] = len(published)
        if len(published) != HERD:
            print(
                f"the page drew {len(published)} animals, not the herd's {HERD}",
                file=sys.stderr,
            )
            return 1

        # The numerical proof the client drew what it fetched: the observer
        # sees the herd the way every other client does, so the entity triangle
        # count is the one that moves between the box animal and the ox (D124's
        # pattern, a fourth time).
        report["entity_triangles"] = state(page).get("entity_triangles")

        me = state(page)["position"]
        # The nearest ox, and the whole herd's spread — the first picture is of
        # the herd, so how many are in frame is the point.
        nearest = min(published, key=lambda a: dist(a["position"], me))
        report["start_distance"] = dist(me, nearest["position"])
        print(
            f"the herd is {report['start_distance']:.1f} m off; "
            f"{len(published)} oxen published"
        )

        # Walk to the nearest ox the way a person walks: face it, hold W,
        # re-face as the gap closes. The server owns both bodies; this only
        # drives the player's own input (D30).
        def walk_to(target_id, closer_than, timeout):
            end = time.time() + timeout
            page.keyboard.down("KeyW")
            try:
                while time.time() < end:
                    now = animals(page)
                    s = state(page)
                    mine = [a for a in now if a["id"] == target_id]
                    if not mine:
                        break
                    d = dist(s["position"], mine[0]["position"])
                    face(page, s["position"], mine[0]["position"], -0.02)
                    if d < closer_than:
                        return d
                    time.sleep(0.3)
            finally:
                page.keyboard.up("KeyW")
            now = [a for a in animals(page) if a["id"] == target_id]
            s = state(page)
            return dist(s["position"], now[0]["position"]) if now else 999.0

        target_id = nearest["id"]

        # 1 — the herd view: a few blocks off, several oxen in frame with the
        # country behind them. This is the picture that says "the herd", not
        # "one animal".
        d = walk_to(target_id, 9.0, 60.0)
        report["herd_distance"] = d
        s = state(page)
        # Turn to take in as much of the herd as the lens does: aim at the
        # centroid of every ox, not just the one walked to.
        herd = animals(page)
        cx = sum(a["position"][0] for a in herd) / len(herd)
        cz = sum(a["position"][2] for a in herd) / len(herd)
        cy = sum(a["position"][1] for a in herd) / len(herd) + OX_BODY_RISE
        face_at(page, s["position"], [cx, cy, cz])
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-herd.png")
        print(f"wrote {args.out}-herd.png at {d:.1f} m")

        # 2 — the closeup: close enough to read the horns, the muzzle and the
        # dark points. This is where the read said the box animal was "a crude
        # stack of boxes".
        d = walk_to(target_id, 3.4, 45.0)
        report["closeup_distance"] = d
        now = [a for a in animals(page) if a["id"] == target_id]
        if now:
            # Three and a half blocks: close enough to read the horns and the
            # muzzle, far enough that the whole 1.32 m animal is in frame.
            face_at(
                page,
                state(page)["position"],
                [now[0]["position"][0],
                 now[0]["position"][1] + OX_BODY_RISE,
                 now[0]["position"][2]],
            )
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-closeup.png")
        print(f"wrote {args.out}-closeup.png at {d:.1f} m")

        report["final"] = {
            "entity_triangles": state(page).get("entity_triangles"),
            "animals": state(page).get("animals"),
        }
        report["errors"] = errors
        browser.close()

    with open(f"{args.out}-report.json", "w") as fh:
        json.dump(report, fh, indent=2)
    print(json.dumps(report, indent=2))

    if errors:
        print(f"\n{len(errors)} page errors:", file=sys.stderr)
        for e in errors[:5]:
            print(f"  {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())