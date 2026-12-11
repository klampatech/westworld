#!/usr/bin/env python3
"""The ranching-kit proof (D143, roadmap F7): the branding iron, the
cattleman's hat and the herd's brands, through somebody else's eyes — before
and after, at the same cameras.

The townsman and the herd are entities the **server** owns (D30): this script
never moves them and never decides where they go. It reads where the server
published them (`window.__westworld.npcs()` and `window.__westworld.animals()`),
walks the player toward each the way a person walks (W, re-facing as the gap
closes), and photographs:

  -herd     the nearest animal the server published: the flank the brand is
            burned into (the before run's flank is plain — that is the proof)
  -flank    aimed at the barrel rather than the body's centre: the brand at
            the flank, close enough to read
  -street   the townsman in the street: the hat and the iron in context
  -closeup  close enough to read the wardrobe: the hat on the head, the iron
            in the hand opposite the revolver's hip
  -hand     aimed at the hand line rather than the face: the iron hanging
            from the left fist, the way it is built to hang

The before run is origin/main's client against origin/main's assets: a box
hatted townsman with no iron, and an unbranded herd. The after run is this
tree's: the GLB townsman's head is bare and the cattleman's hat is the
pipeline's prop composited onto it, the branding iron rides his left hand
through the posed forearm frame, and each animal wears the brand the server
published it with.

It presses the same keys a person presses (W) and clicks nothing but the Play
button; with a `--no-world` server it cannot dirty a world file (D38).

    python3 tools/proofs/d143-ranching-kit.py --url http://localhost:8443 \
        --out docs/proofs/d143-ranching-kit-after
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

# The observer's eye, over the player's feet (westworld-sim's EYE_HEIGHT,
# D143): the pitch of a shot is the angle from THIS, not from the feet — a
# proof that aims from the feet looks up at the ceiling (the bug D140's hip
# shot shipped with, and this script does not ship with).
EYE_HEIGHT = 1.62
# The hand line, in the townsman's own frame: the left fist closes at 0.87 m
# over his feet (D143), and the iron hangs from it down to the knee. The hand
# shot aims at the middle of the iron's hang.
HAND_HEIGHT = 0.6
# The brand, on the animal's own frame: the barrel's centre sits 0.78 m over
# its feet (the ox spec's barrel), and the brand is burned at it. The herd
# shot aims here.
BRAND_HEIGHT = 0.78


def state(page):
    try:
        return page.evaluate("() => window.__westworld.state()")
    except Exception:
        return {"ready": False}


def npcs(page):
    try:
        return json.loads(page.evaluate("() => window.__westworld.npcs()"))
    except Exception:
        return []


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
    and a closeup taken then shows a figure with no ground under it.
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


def face_height(page, eye, target, height):
    """Point the camera at a world position's given height over its feet, not
    at its centre: the pitch is the angle from the observer's eye — the feet
    plus EYE_HEIGHT — down to that height, and the yaw still faces it.
    `view_direction`'s y component is sin(pitch), so looking DOWN is negative
    (math.rs); aiming from the feet instead of the eye is the bug that points
    the camera at the ceiling."""
    dx = target[0] - eye[0]
    dz = target[2] - eye[2]
    horiz = math.sqrt(dx * dx + dz * dz)
    eye_y = eye[1] + EYE_HEIGHT
    pitch = math.atan2(target[1] + height - eye_y, horiz)
    return face(page, eye, target, pitch)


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
    parser.add_argument("--url", default="http://localhost:8443")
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
            "the server to publish a townsman",
            lambda s: s.get("npcs", 0) > 0,
            30.0,
        )

        # The numerical proof the client drew what it fetched: the observer
        # sees the figures the way every other client does, so the entity
        # triangle count is the one that moves between the bare-headed
        # townsman and the hatted, iron-carrying one (D124's pattern).
        report["entity_triangles"] = state(page).get("entity_triangles")

        # He stands at his stop — the daylight showcase pins the hour, and
        # the schedule keeps him on a doorstep between stops. Wait for the
        # frame to hold him standing, or the picture is of a walk mid-stride
        # and the two runs are not the same picture.
        deadline = time.time() + 60.0
        at = None
        while time.time() < deadline:
            now = npcs(page)
            if now and not now[0]["walking"]:
                at = now[0]
                break
            time.sleep(0.2)
        if at is None:
            print("the townsman never stood still at a stop", file=sys.stderr)
            return 1
        report["at"] = {
            "stop": at["stop"],
            "position": at["position"],
            "yaw": at.get("yaw"),
            "hour": at.get("hour"),
        }
        print(f"he is standing at the {at['stop']}")

        me = state(page)["position"]
        report["camera_start"] = me
        report["start_distance"] = dist(me, at["position"])

        # Walk to him the way a person walks: face him, hold W, re-face as
        # the gap closes. The server owns both bodies; this only drives the
        # player's own input (D30).
        def walk_to(getter, closer_than: float, timeout: float, index=0) -> float:
            end = time.time() + timeout
            page.keyboard.down("KeyW")
            try:
                while time.time() < end:
                    now = getter(page)
                    s = state(page)
                    if len(now) <= index:
                        break
                    d = dist(s["position"], now[index]["position"])
                    face(page, s["position"], now[index]["position"], -0.02)
                    if d < closer_than:
                        return d
                    time.sleep(0.3)
            finally:
                page.keyboard.up("KeyW")
            now = getter(page)
            s = state(page)
            return dist(s["position"], now[index]["position"]) if len(now) > index else 999.0

        # 1 — the herd, first: the animals stand within a stride or two of
        # the spawn, and the walk to the townsman's stop would carry the
        # player away from them. The nearest animal is re-drawn at every
        # check — the herd wanders, and a fixed target walks out from under
        # the camera.
        wait_for(
            page,
            "the server to publish the herd",
            lambda s: s.get("animals", 0) > 0,
            30.0,
        )

        def walk_to_herd(closer_than: float, timeout: float) -> tuple[float, int]:
            end = time.time() + timeout
            page.keyboard.down("KeyW")
            try:
                while time.time() < end:
                    now = animals(page)
                    s = state(page)
                    if not now:
                        break
                    near = min(
                        range(len(now)),
                        key=lambda i: dist(s["position"], now[i]["position"]),
                    )
                    d = dist(s["position"], now[near]["position"])
                    face(page, s["position"], now[near]["position"], -0.02)
                    if d < closer_than:
                        return d, near
                    time.sleep(0.3)
            finally:
                page.keyboard.up("KeyW")
            now = animals(page)
            s = state(page)
            if not now:
                return 999.0, 0
            near = min(
                range(len(now)),
                key=lambda i: dist(s["position"], now[i]["position"]),
            )
            return dist(s["position"], now[near]["position"]), near

        d, nearest = walk_to_herd(4.5, 60.0)
        report["herd_distance"] = d
        herd = animals(page)
        if len(herd) > nearest:
            report["herd"] = {
                "id": herd[nearest]["id"],
                "position": herd[nearest]["position"],
                "brand": herd[nearest].get("brand"),
            }
            print(
                f"the nearest animal is #{herd[nearest]['id']} at "
                f"{report['herd']['position']}, brand {report['herd']['brand']}"
            )
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-herd.png")
        print(f"wrote {args.out}-herd.png at {d:.1f} m")

        # 2 — the flank shot: aimed at the barrel rather than the body's
        # centre, from where the herd shot already stands. The brand is burned
        # at the barrel's centre, so the pitch is what makes this shot the
        # brand shot.
        now = animals(page)
        s = state(page)
        if len(now) > nearest:
            face_height(page, s["position"], now[nearest]["position"], BRAND_HEIGHT)
        time.sleep(0.6)
        d = dist(state(page)["position"], animals(page)[nearest]["position"])
        report["flank_distance"] = d
        page.screenshot(path=f"{args.out}-flank.png")
        print(f"wrote {args.out}-flank.png at {d:.1f} m")

        # 3 — the street view: a few blocks off, the whole figure in the
        # street with the town behind him.
        d = walk_to(npcs, 6.5, 45.0)
        report["street_distance"] = d
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-street.png")
        print(f"wrote {args.out}-street.png at {d:.1f} m")

        # 4 — the closeup: close enough to read the hat and the hand.
        d = walk_to(npcs, 3.0, 25.0)
        report["closeup_distance"] = d
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-closeup.png")
        print(f"wrote {args.out}-closeup.png at {d:.1f} m")

        # 5 — the hand shot: aimed at the hand line rather than the face,
        # from where the closeup already stands. No further walking: the walk
        # loop re-faces every 0.3 s and covers about a metre per check, so
        # asking it for a tighter distance overshoots into the figure.
        d = dist(state(page)["position"], npcs(page)[0]["position"])
        report["hand_distance"] = d
        now = npcs(page)
        s = state(page)
        if now:
            face_height(page, s["position"], now[0]["position"], HAND_HEIGHT)
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-hand.png")
        print(f"wrote {args.out}-hand.png at {d:.1f} m")

        report["entity_triangles_after"] = state(page).get("entity_triangles")
        browser.close()

    print(json.dumps(report, indent=2))
    if errors:
        print(f"page errors: {errors[:5]}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())