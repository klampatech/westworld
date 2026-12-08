#!/usr/bin/env python3
"""Ride a horse: walk up to it, mount it, ride the street, get off it.

The horse is an entity the **server** owns (D30): this script never places a
horse and never decides that it may mount one. It presses the same keys a
person presses — `W` to walk, `E` to mount and to dismount — and the server
answers. The camera is pointed with `set_look`, because a headless browser
cannot lock a pointer.

    python3 tools/proofs/horse.py --url http://localhost:8170 \
        --out docs/proofs/horse --yaw 3.14159265

With `--expect-horses 0` it is the negative control: the same keys against a
server started with `--no-horse`, where pressing `E` must do nothing at all.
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
        # The page is still loading: the client's own answer to that is
        # "not ready", and so is this one.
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
    parser.add_argument("--url", default="http://localhost:8170")
    parser.add_argument("--out", required=True, help="prefix for the pictures")
    parser.add_argument("--yaw", type=float, default=math.pi)
    parser.add_argument("--pitch", type=float, default=-0.12)
    parser.add_argument("--settle", type=float, default=8.0)
    parser.add_argument("--ride", type=float, default=3.0)
    parser.add_argument("--expect-horses", type=int, default=4)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    report = {"url": args.url, "expect_horses": args.expect_horses}

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        page = browser.new_page(viewport={"width": args.width, "height": args.height})
        errors: list[str] = []
        page.on("pageerror", lambda e: errors.append(str(e)))

        def console(m):
            # The proof *asks* for refusals: the body is asked to get off a
            # horse it is not riding, and the browser logs every 400 the
            # server sends as a console error. Those are the measurements,
            # not defects. Anything else is.
            if m.type == "error" and "400" not in m.text:
                errors.append(m.text)

        page.on("console", console)
        page.goto(args.url)

        wait_for(page, "the client to become ready", lambda s: s.get("ready"), 60.0)
        page.evaluate(
            "([y, p]) => window.__westworld.set_look(y, p)", [args.yaw, args.pitch]
        )
        time.sleep(args.settle)

        before = state(page)
        report["horses"] = before["horses"]
        report["entity_triangles"] = before["entity_triangles"]
        report["start"] = before["position"]

        if args.expect_horses == 0:
            # The negative control: no horse, so `E` has nothing to mount and
            # the picture must show a street with no horse in it.
            page.screenshot(path=f"{args.out}-no-horse.png")
            page.keyboard.press("KeyE")
            time.sleep(1.5)
            after = state(page)
            report["mounted_after_pressing_e"] = after["mounted"]
            report["refusal"] = after["mount_refusal"]
            report["entity_triangles_after"] = after["entity_triangles"]
            browser.close()
            print(json.dumps(report, indent=2))
            if after["mounted"] is not None:
                print("the control mounted a horse that does not exist", file=sys.stderr)
                return 1
            if after["horses"] != 0 or after["entity_triangles"] != 0:
                print("the control drew a horse", file=sys.stderr)
                return 1
            print(f"wrote {args.out}-no-horse.png")
            return 0

        horses = json.loads(page.evaluate("() => window.__westworld.horses()"))
        report["published_horses"] = horses
        if not horses:
            print("the server published no horses", file=sys.stderr)
            return 1
        target = min(
            horses,
            key=lambda h: sum(
                (h["position"][i] - before["position"][i]) ** 2 for i in range(3)
            ),
        )
        report["target"] = target

        # 1 — the horse at its rail, seen from where the player starts.
        face(page, before["position"], target["position"], -0.15)
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-at-the-rail.png")

        # 2 — walk to it with the key a person presses.
        walk_from = state(page)["position"]
        page.keyboard.down("KeyW")
        reached = wait_for(
            page,
            "the player to walk within reach of the horse",
            lambda s: s["nearest_horse"] is not None
            and s["nearest_horse"]["distance"] < 2.6,
            20.0,
        )
        page.keyboard.up("KeyW")
        time.sleep(0.5)
        walked = state(page)
        report["walk"] = {
            "from": walk_from,
            "to": walked["position"],
            "blocks": math.dist(walk_from, walked["position"]),
            "nearest": walked["nearest_horse"],
        }

        # 3 — mount. The server decides; the client asks.
        page.keyboard.press("KeyE")
        mounted = wait_for(
            page, "the server to mount the player", lambda s: s["mounted"] is not None, 10.0
        )
        time.sleep(0.5)
        mounted = state(page)
        report["mounted"] = {
            "id": mounted["mounted"],
            "riding": mounted["riding"],
            "position": mounted["position"],
            "refusal": mounted["mount_refusal"],
        }
        page.evaluate(
            "([y, p]) => window.__westworld.set_look(y, p)", [args.yaw, -0.25]
        )
        time.sleep(0.5)
        page.screenshot(path=f"{args.out}-mounted.png")

        # 4 — ride: the same `W`, plus shift for the gallop. The speed is
        # measured from samples taken **while the keys are held**: a
        # screenshot inside the window would add its own seconds to the clock
        # and the number would be the screenshot's, not the horse's.
        page.keyboard.down("KeyW")
        page.keyboard.down("ShiftLeft")
        samples = []
        started = time.time()
        while time.time() - started < args.ride:
            samples.append((time.time(), state(page)["position"]))
            time.sleep(0.2)
        page.screenshot(path=f"{args.out}-riding.png")
        page.keyboard.up("ShiftLeft")
        page.keyboard.up("KeyW")
        time.sleep(0.4)
        first, last = samples[0], samples[-1]
        seconds = last[0] - first[0]
        blocks = math.dist(first[1], last[1])
        report["ride"] = {
            "samples": len(samples),
            "from": first[1],
            "to": last[1],
            "seconds": seconds,
            "blocks": blocks,
            "blocks_per_second": blocks / seconds if seconds > 0 else 0.0,
            "still_mounted": state(page)["mounted"],
        }

        # 5 — get off. The server picks the spot.
        page.keyboard.press("KeyE")
        off = wait_for(
            page, "the server to dismount the player", lambda s: s["mounted"] is None, 10.0
        )
        time.sleep(0.6)
        off = state(page)
        report["dismount"] = {
            "position": off["position"],
            "grounded": off["grounded"],
            "refusal": off["mount_refusal"],
        }
        # Look back at the horse that was left behind.
        after_horses = json.loads(page.evaluate("() => window.__westworld.horses()"))
        left = next((h for h in after_horses if h["id"] == report["mounted"]["id"]), None)
        report["horse_after_dismount"] = left
        if left:
            face(page, off["position"], left["position"], -0.2)
            time.sleep(0.6)
        page.screenshot(path=f"{args.out}-dismounted.png")

        report["final"] = state(page)
        browser.close()

    print(json.dumps(report, indent=2))
    if errors:
        print("page errors:", file=sys.stderr)
        print("\n".join(errors), file=sys.stderr)
    print(f"wrote {args.out}-*.png")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
