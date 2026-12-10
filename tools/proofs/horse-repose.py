#!/usr/bin/env python3
"""The horse re-pose proof: the neck and head, at the rail, under the rider.

One job: photograph the GLB horse's neck and head the way D124's findings
said they were wrong — tucked, ambiguous, absent from the riding view. Four
pictures per run, at the same cameras before and after a re-pose:

  1. `-street.png`    — the horse at its rail, from where the player starts.
  2. `-closeup.png`   — walked up to it, camera on the head: the neck's
                        silhouette and where the muzzle actually is.
  3. `-ridden.png`    — mounted, looking forward along the line of travel:
                        the neck must reach into the frame (D124's finding).
  4. `-rider.png`     — a second tab's view of the mounted horse from the
                        street: the whole animal, neck and head included.

It presses the same keys a person presses (W, E) and clicks nothing but the
Play button; with `--no-world` servers it cannot dirty a world file (D38).

    python3 tools/proofs/horse-repose.py --url http://localhost:8377 \
        --out docs/proofs/d125-horse-repose-after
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


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="http://localhost:8377")
    parser.add_argument("--out", required=True, help="prefix for the pictures")
    parser.add_argument("--settle", type=float, default=8.0)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    report = {"url": args.url}

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        page = browser.new_page(viewport={"width": args.width, "height": args.height})
        errors: list[str] = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.on(
            "console",
            lambda m: errors.append(m.text)
            if m.type == "error" and "400" not in m.text
            else None,
        )
        page.goto(args.url)

        wait_for(page, "the client to become ready", lambda s: s.get("ready"), 60.0)
        # The title screen hides the picture behind its own logo: the Play
        # button goes first, the explicit affordance (D64).
        page.click("#play")
        time.sleep(args.settle)

        before = state(page)
        report["entity_triangles"] = before.get("entity_triangles")
        horses = json.loads(page.evaluate("() => window.__westworld.horses()"))
        if not horses:
            print("the server published no horses", file=sys.stderr)
            return 1
        target = min(
            horses,
            key=lambda h: sum(
                (h["position"][i] - before["position"][i]) ** 2 for i in range(3)
            ),
        )
        report["target"] = target["position"]

        # 1 — the horse at its rail, from the spawn.
        face(page, before["position"], target["position"], -0.10)
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-street.png")
        print(f"wrote {args.out}-street.png")

        # 2 — walk to it. The horses face north along the street (yaw pi)
        # and the player starts south of them, so "walk up" lands the camera
        # behind the tail; keep walking a little further north to get past
        # the head, then turn back to face it — the picture of a neck is a
        # picture of its FRONT, not its rear.
        page.keyboard.down("KeyW")
        wait_for(
            page,
            "the player to walk within reach of the horse",
            lambda s: s["nearest_horse"] is not None
            and s["nearest_horse"]["distance"] < 3.2,
            25.0,
        )
        time.sleep(1.2)  # past the horse, to its north side
        page.keyboard.up("KeyW")
        time.sleep(0.4)
        # If the walk carried us too far past it, step back toward the horse.
        for _ in range(40):
            s = state(page)
            if s["nearest_horse"] and s["nearest_horse"]["distance"] < 3.0:
                break
            face(page, s["position"], target["position"], 0.0)
            page.keyboard.down("KeyW")
            time.sleep(0.15)
            page.keyboard.up("KeyW")
            time.sleep(0.1)
        here = state(page)["position"]
        # The head lives ~1.5 m above the horse's published ground position.
        face(page, here, [target["position"][0], target["position"][1] + 1.5,
                          target["position"][2]], -0.05)
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-closeup.png")
        print(f"wrote {args.out}-closeup.png")

        # 2b — the whole animal: step back north and take in the full
        # silhouette, head and neck included.
        page.evaluate(
            "([y, p]) => window.__westworld.set_look(y, p)", [math.pi, 0.0]
        )  # turn away from the horse, north
        page.keyboard.down("KeyW")
        time.sleep(1.6)
        page.keyboard.up("KeyW")
        time.sleep(0.4)
        wide = state(page)["position"]
        face(page, wide, [target["position"][0], target["position"][1] + 1.0,
                          target["position"][2]], -0.05)
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-full.png")
        print(f"wrote {args.out}-full.png")

        # 3 — walk back into reach, mount, and look down the line of travel:
        # the neck belongs in this frame (D124: the tucked head sat below
        # the frame edge).
        for _ in range(60):
            s = state(page)
            if s["nearest_horse"] and s["nearest_horse"]["distance"] < 2.2:
                break
            hs = json.loads(page.evaluate("() => window.__westworld.horses()"))
            near = min(
                hs,
                key=lambda h: sum(
                    (h["position"][i] - s["position"][i]) ** 2 for i in range(3)
                ),
            )
            face(page, s["position"], near["position"], 0.0)
            page.keyboard.down("KeyW")
            time.sleep(0.15)
            page.keyboard.up("KeyW")
            time.sleep(0.1)
        # The reach is 3.5 blocks and the walk can drift; ask, and if the
        # server refuses for distance, close the last step and ask again.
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
            near = min(
                hs,
                key=lambda h: sum(
                    (h["position"][i] - s["position"][i]) ** 2 for i in range(3)
                ),
            )
            face(page, s["position"], near["position"], 0.0)
            page.keyboard.down("KeyW")
            time.sleep(0.2)
            page.keyboard.up("KeyW")
            time.sleep(0.2)
        if mounted is None:
            raise AssertionError("could not mount after five asks")
        time.sleep(0.5)
        page.evaluate(
            "([y, p]) => window.__westworld.set_look(y, p)",
            [math.atan2(-0.0, -1.0), -0.30],  # yaw pi: north, the street's run
        )
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-ridden.png")
        print(f"wrote {args.out}-ridden.png")

        # 4 — ride a few blocks north so the gait shows, then look back at
        # nothing in particular: the point of the ride is that the neck stays
        # in the ridden frame while the horse moves (D124's finding).
        page.keyboard.down("KeyW")
        time.sleep(2.0)
        page.keyboard.up("KeyW")
        time.sleep(0.4)
        page.evaluate(
            "([y, p]) => window.__westworld.set_look(y, p)",
            [math.atan2(0.0, -1.0), -0.30],
        )
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-ridden-moving.png")
        print(f"wrote {args.out}-ridden-moving.png")

        # Leave the horse where it is: dismount so the world is as found.
        page.keyboard.press("KeyE")
        wait_for(page, "the server to dismount the player", lambda s: s["mounted"] is None, 10.0)
        browser.close()

    if errors:
        print("page errors:", file=sys.stderr)
        for e in errors[:5]:
            print(" ", e, file=sys.stderr)
    print(json.dumps(report, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())