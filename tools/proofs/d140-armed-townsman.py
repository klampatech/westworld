#!/usr/bin/env python3
"""The armed-townsman proof (D140): the gun belt and the revolver, through
somebody else's eyes — before and after, at the same camera.

The townsman is an entity the **server** owns (D30): this script never moves
him and never decides where he goes. It reads where the server published him
(`window.__westworld.npcs()`), walks the player toward him the way a person
walks (W, re-facing as the gap closes), and photographs him three times —
from the street, close enough to read the wardrobe, and close enough to read
the HIP: the gun belt, the cartridge loops, the holster, and the revolver the
client composites onto it (D140).

The before run is origin/main's client against origin/main's assets: an
unarmed townsman. The after run is this tree's: the townsman wears the gun
belt his spec grew, and the revolver GLB rides his hip at his own yaw. The
observer's `entity_triangles` is the numerical proof the client drew what it
fetched: the old GLB townsman is 2208 tris; the gun-belted one is 2340, plus
the revolver's 420 when it is drawn.

It presses the same keys a person presses (W) and clicks nothing but the Play
button; with a `--no-world` server it cannot dirty a world file (D38).

    python3 tools/proofs/d140-armed-townsman.py --url http://localhost:8441 \
        --out docs/proofs/d140-armed-townsman-after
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

# The waist, in the townsman's own frame: the gun belt sits at 1.06 m over
# his feet and the holster hangs from it (D140). The hip shot aims here.
HIP_HEIGHT = 1.03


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


def face_hip(page, eye, npc):
    """Point the camera at the townsman's hip, not his face: the pitch is
    the angle down from the eye to the belt line, and the yaw still faces
    him. `view_direction`'s y component is sin(pitch), so looking DOWN is
    negative (math.rs)."""
    dx = npc["position"][0] - eye[0]
    dz = npc["position"][2] - eye[2]
    horiz = math.sqrt(dx * dx + dz * dz)
    pitch = math.atan2(npc["position"][1] + HIP_HEIGHT - eye[1], horiz)
    return face(page, eye, npc["position"], pitch)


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
    parser.add_argument("--url", default="http://localhost:8441")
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
        # triangle count is the one that moves between the unarmed townsman
        # and the armed one (D124's pattern, a fourth time).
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

        # 3 — the hip shot: aimed at the belt line rather than the face, from
        # where the closeup already stands. No further walking: the walk loop
        # re-faces every 0.3 s and covers about a metre per check, so asking
        # it for a tighter distance overshoots into the figure (the first run
        # of this proof landed at 0.54 m with the townsman outside the frame).
        # The closeup distance already reads the hip; the pitch is what makes
        # this shot the gun shot.
        d = dist(state(page)["position"], npcs(page)[0]["position"])
        report["hip_distance"] = d
        now = npcs(page)
        s = state(page)
        if now:
            face_hip(page, s["position"], now[0])
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-hip.png")
        print(f"wrote {args.out}-hip.png at {d:.1f} m")

        report["entity_triangles_after"] = state(page).get("entity_triangles")
        browser.close()

    print(json.dumps(report, indent=2))
    if errors:
        print(f"page errors: {errors[:5]}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())