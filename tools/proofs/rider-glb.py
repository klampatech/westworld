#!/usr/bin/env python3
"""The rider GLB proof (D126): the mounted rider, through somebody else's eyes.

The client you ride yourself never draws your own rider — the camera is
inside that head — so the only picture of a rider on a horse is the one a
second tab takes (the server owns every body, D30). Tab A walks to the rail
horse and mounts it and stays mounted; tab B joins at the spawn, photographs
the mounted body from the street, then walks in for a closeup of the seated
figure. Run it against the box-rider client (origin/main's wasm) for the
before picture and against the GLB-rider client for the after, at the same
camera — `rider-glb.sh` does both.

It presses the same keys a person presses (W, E) and clicks nothing but the
Play button; with a `--no-world` server it cannot dirty a world file (D38).

    python3 tools/proofs/rider-glb.py --url http://localhost:8378 \
        --out docs/proofs/d126-rider-after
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


def wait_for(page, what, predicate, timeout=30.0):
    deadline = time.time() + timeout
    last = None
    while time.time() < deadline:
        last = state(page)
        if predicate(last):
            return last
        time.sleep(0.1)
    raise AssertionError(f"timed out waiting for {what}; last state: {last}")


def face(page, eye, target, pitch=0.0):
    """Point the camera at a world position. `forward(yaw) = [-sin, -cos]`."""
    dx = target[0] - eye[0]
    dz = target[2] - eye[2]
    yaw = math.atan2(-dx, -dz)
    page.evaluate("([y, p]) => window.__westworld.set_look(y, p)", [yaw, pitch])
    return yaw


def nearest(horses, pos):
    return min(
        horses,
        key=lambda h: sum((h["position"][i] - pos[i]) ** 2 for i in range(3)),
    )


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
    parser.add_argument("--url", default="http://localhost:8378")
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

        # ── tab A: walk to the rail horse and mount it ────────────────────
        horses = json.loads(page.evaluate("() => window.__westworld.horses()"))
        if not horses:
            print("the server published no horses", file=sys.stderr)
            return 1
        s = state(page)
        target = nearest(horses, s["position"])
        report["target"] = target["position"]
        face(page, s["position"], target["position"], -0.05)
        page.keyboard.down("KeyW")
        try:
            wait_for(
                page,
                "the player to walk within reach of the horse",
                lambda st: st["nearest_horse"] is not None
                and st["nearest_horse"]["distance"] < 2.6,
                25.0,
            )
        finally:
            page.keyboard.up("KeyW")
        time.sleep(0.4)

        mounted = None
        for attempt in range(5):
            page.keyboard.press("KeyE")
            time.sleep(1.2)
            s = state(page)
            if s["mounted"] is not None:
                mounted = s
                break
            if "away" not in s.get("mount_refusal", ""):
                raise AssertionError(
                    f"mount refused for another reason: {s['mount_refusal']}")
            hs = json.loads(page.evaluate("() => window.__westworld.horses()"))
            near = nearest(hs, s["position"])
            face(page, s["position"], near["position"], 0.0)
            page.keyboard.down("KeyW")
            time.sleep(0.2)
            page.keyboard.up("KeyW")
            time.sleep(0.2)
        if mounted is None:
            raise AssertionError("could not mount after five asks")
        report["mounted"] = {
            "id": mounted["mounted"],
            "position": mounted["position"],
        }
        print(f"tab A mounted horse {mounted['mounted']}")

        # ── tab B: the observer — the only eyes that ever see a rider ─────
        observer = browser.new_page(
            viewport={"width": args.width, "height": args.height}
        )
        watch(observer, errors)
        observer.goto(args.url)
        wait_for(
            observer, "the observer to become ready", lambda s: s.get("ready"), 60.0
        )
        observer.click("#play")
        # Let the country finish loading, the way the other two-tab proofs
        # do, so the frame holds ground and not sky.
        deadline = time.time() + 60.0
        while time.time() < deadline:
            s = state(observer)
            if (
                s.get("in_flight", 1) == 0
                and s.get("dirty", 1) == 0
                and s.get("meshed", 0) >= 9
            ):
                break
            time.sleep(0.1)

        ridden = json.loads(observer.evaluate("() => window.__westworld.horses()"))
        horse = next((h for h in ridden if h["id"] == report["mounted"]["id"]), None)
        if horse is None:
            print(
                "the observer's tab saw no ridden horse where the first tab mounted one",
                file=sys.stderr,
            )
            return 1

        # The numerical proof the client drew what it fetched: the observer
        # is the tab that draws the mounted rider (tab A's own rider is never
        # drawn — its camera is inside that head), so the observer's entity
        # triangle count is the one that moves between the box rider and the
        # GLB rider (D124's pattern).
        report["observer_entity_triangles"] = state(observer).get("entity_triangles")

        # 1 — the street view: the observer's own spawn, facing the mounted
        # body. The whole horse and rider, the street behind them.
        here = state(observer)["position"]
        face(
            observer,
            here,
            [horse["position"][0], horse["position"][1] + 1.3, horse["position"][2]],
            -0.05,
        )
        time.sleep(0.8)
        observer.screenshot(path=f"{args.out}-street.png")
        print(f"wrote {args.out}-street.png")
        report["street"] = {
            "camera": here,
            "distance": math.dist(here, horse["position"]),
        }

        # 2 — the closeup: walk in to within a few blocks and put the
        # camera on the seated figure itself.
        face(observer, here, horse["position"], 0.0)
        observer.keyboard.down("KeyW")
        try:
            wait_for(
                observer,
                "the observer to walk within a closeup's reach",
                lambda st: st["nearest_horse"] is not None
                and st["nearest_horse"]["distance"] < 4.5,
                25.0,
            )
        finally:
            observer.keyboard.up("KeyW")
        time.sleep(0.4)
        here = state(observer)["position"]
        # The rider sits about a head and a half above the horse's published
        # ground position; frame the seated figure, hat to boots.
        face(
            observer,
            here,
            [horse["position"][0], horse["position"][1] + 1.5, horse["position"][2]],
            -0.02,
        )
        time.sleep(0.8)
        observer.screenshot(path=f"{args.out}-closeup.png")
        print(f"wrote {args.out}-closeup.png")
        report["closeup"] = {
            "camera": here,
            "distance": math.dist(here, horse["position"]),
        }
        observer.close()

        # Leave the horse where it is: dismount so the world is as found.
        page.keyboard.press("KeyE")
        wait_for(
            page, "the server to dismount the player", lambda s: s["mounted"] is None, 10.0
        )
        browser.close()

    if errors:
        print("page errors:", file=sys.stderr)
        for e in errors[:5]:
            print(" ", e, file=sys.stderr)
    print(json.dumps(report, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())