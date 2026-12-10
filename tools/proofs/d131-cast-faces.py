#!/usr/bin/env python3
"""The cast-faces proof (D131): the townsman's face, through somebody
else's eyes — before and after, at the same camera. D128's proof walked up
to the wardrobe; this one walks one step closer and puts the lens on the
head, because the face is the part a human looks at and the part D128 left
a featureless mannequin oval.

The townsman is an entity the **server** owns (D30): this script never moves
him and never decides where he goes. It reads where the server published him
(`window.__westworld.npcs()`), walks the player toward him the way a person
walks (W, re-facing as he re-aims), and photographs him standing at his stop
— once from a few blocks off, once close enough to read the wardrobe.

Run it against origin/main's wasm (the featureless D128 townsman) for the
before picture and against this tree's wasm (the faced townsman) for the
after, at the same server and the same daylight hour — `d131-cast-faces.sh`
does both. The observer's `entity_triangles` is the numerical proof the
client drew what it fetched: the D128 townsman is 1840 tris, the faced
one 2208.

It presses the same keys a person presses (W) and clicks nothing but the Play
button; with a `--no-world` server it cannot dirty a world file (D38).

    python3 tools/proofs/d131-cast-faces.py --url http://localhost:8381 \
        --out docs/proofs/d131-cast-faces-after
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
    parser.add_argument("--url", default="http://localhost:8379")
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
        # sees the townsman the way every other client does, so the entity
        # triangle count is the one that moves between the box townsman and
        # the GLB townsman (D124's pattern, a third time).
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
            "hour": at["hour"],
        }
        print(f"he is standing at the {at['stop']}")

        me = state(page)["position"]
        report["camera_start"] = me
        report["start_distance"] = dist(me, at["position"])

        # Walk to him the way a person walks: face him, hold W, re-face as
        # the gap closes. The server owns both bodies; this only drives the
        # player's own input (D30).
        def walk_until(closer_than: float, timeout: float) -> float:
            end = time.time() + timeout
            page.keyboard.down("KeyW")
            try:
                while time.time() < end:
                    now = npcs(page)
                    s = state(page)
                    if not now:
                        break
                    d = dist(s["position"], now[0]["position"])
                    face(page, s["position"], now[0]["position"], -0.02)
                    if d < closer_than:
                        return d
                    time.sleep(0.3)
            finally:
                page.keyboard.up("KeyW")
            now = npcs(page)
            s = state(page)
            return dist(s["position"], now[0]["position"]) if now else 999.0

        # 1 — the street view: a few blocks off, the whole figure in the
        # street with the town behind him.
        d = walk_until(6.5, 30.0)
        report["street_distance"] = d
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-street.png")
        print(f"wrote {args.out}-street.png at {d:.1f} m")

        # 2 — the closeup: close enough to read the hat, the neckerchief and
        # the boots.
        d = walk_until(3.0, 25.0)
        report["closeup_distance"] = d
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-closeup.png")
        print(f"wrote {args.out}-closeup.png at {d:.1f} m")

        # 3 — the face: the front of him, lens on the head. D131's picture:
        # eyes, brows, nose and moustache on the skin head, or the D128
        # mannequin oval. D130's proof walked up wherever the walk ended and
        # once caught the back of the head — a face proof has to stand in
        # front of him, so it reads his published yaw (forward(yaw) is the
        # client's own [-sin, -cos] convention) and walks to a spot 1.25 m
        # out along it — close enough that the face fills the frame — before
        # putting the lens on the head (feet + 1.72 m).
        now = npcs(page)
        if not now:
            print("the townsman vanished before the face shot", file=sys.stderr)
            return 1
        # He is standing, but the server may still be turning him toward his
        # stop's heading — a front computed from a yaw that is mid-turn is a
        # back by the time the player arrives (D131's first proof caught
        # exactly that). Wait for the yaw to hold, and re-compute the front
        # from the live yaw every step of the walk, so the walk corrects
        # itself instead of landing behind him.
        last_yaw = None
        settle_end = time.time() + 10.0
        while time.time() < settle_end:
            now = npcs(page)
            if not now:
                break
            y = now[0].get("yaw", 0.0)
            if last_yaw is not None and abs(y - last_yaw) < 0.03:
                break
            last_yaw = y
            time.sleep(0.5)
        FRONT_DIST = 1.25  # a head, not a headshot: the face fills the frame

        def walk_to_front(seconds: float) -> None:
            end = time.time() + seconds
            page.keyboard.down("KeyW")
            try:
                while time.time() < end:
                    now2 = npcs(page)
                    s2 = state(page)
                    if not now2:
                        break
                    y2 = now2[0].get("yaw", 0.0)
                    front = [
                        now2[0]["position"][0] - math.sin(y2) * FRONT_DIST,
                        now2[0]["position"][1],
                        now2[0]["position"][2] - math.cos(y2) * FRONT_DIST,
                    ]
                    if dist(s2["position"], front) < 0.45:
                        break
                    face(page, s2["position"], front)
                    time.sleep(0.2)
            finally:
                page.keyboard.up("KeyW")

        def in_front() -> bool:
            now2 = npcs(page)
            s2 = state(page)
            if not now2:
                return False
            y2 = now2[0].get("yaw", 0.0)
            fx, fz = -math.sin(y2), -math.cos(y2)
            dx = s2["position"][0] - now2[0]["position"][0]
            dz = s2["position"][2] - now2[0]["position"][2]
            return dx * fx + dz * fz > 0.5

        walk_to_front(30.0)
        if not in_front():
            # the walk ended on the wrong side of him (or never arrived):
            # one more try, straight at the recomputed front point.
            walk_to_front(20.0)
        time.sleep(0.4)
        now = npcs(page)
        s = state(page)
        if now:
            head = [now[0]["position"][0], now[0]["position"][1] + 1.72,
                    now[0]["position"][2]]
            face(page, s["position"], head)
        report["face_distance"] = (
            dist(s["position"], now[0]["position"]) if now else 999.0)
        # Ground truth for the picture: where is the player relative to the
        # axis he faces? dot > 0 is in front of him, dot < 0 is behind. A
        # face proof with a negative dot is a picture of the back of his
        # head, however the walk ended.
        if now:
            y = now[0].get("yaw", 0.0)
            fx, fz = -math.sin(y), -math.cos(y)
            dx = s["position"][0] - now[0]["position"][0]
            dz = s["position"][2] - now[0]["position"][2]
            report["front_dot"] = dx * fx + dz * fz
            report["npc_position"] = now[0]["position"]
            report["player_position"] = s["position"]
            report["npc_yaw_at_shot"] = y
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-face.png")
        print(f"wrote {args.out}-face.png, {report['face_distance']:.1f} m "
              f"from him, front_dot {report.get('front_dot', float('nan')):.2f}")

        report["entity_triangles_after"] = state(page).get("entity_triangles")
        browser.close()

    print(json.dumps(report, indent=2))
    if errors:
        print(f"page errors: {errors[:5]}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())