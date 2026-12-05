#!/usr/bin/env python3
"""A second browser tab draws the first one's body.

The server owns every player (D30): this script never moves a body and never
decides where one is. The first tab walks down the street with the `W` key a
person presses; the second tab is told where that body is, points its camera
at it and photographs it.

    python3 tools/proofs/players.py --url http://localhost:8190 \
        --out docs/proofs/players

The negative control is the **same camera in the same tab with only one tab
open** (D38): the street must be empty and the frame must draw no entity
geometry at all. A picture of a man in a street proves nothing if the same
camera shows a man when there is nobody to show.

The server is started with `--no-horse --no-npc`, so the only body that can
be in the frame is the other player's: the entity triangle count is then a
number with one possible cause.
"""

import argparse
import json
import math
import sys
import time

from PIL import Image
from playwright.sync_api import sync_playwright

ARGS = [
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--ignore-gpu-blocklist",
    "--enable-webgl",
]

# One player model is 19 parts, six quads a part, two triangles a quad.
PLAYER_TRIANGLES = 19 * 6 * 2


def state(page):
    try:
        return page.evaluate("() => window.__westworld.state()")
    except Exception:
        return {"ready": False}


def players(page):
    try:
        return json.loads(page.evaluate("() => window.__westworld.players()"))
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


def difference(a, b):
    """How many pixels differ between two pictures, and by how much."""
    first = Image.open(a).convert("RGB")
    second = Image.open(b).convert("RGB")
    if first.size != second.size:
        return {"pixels": -1, "mean": 0.0}
    pa, pb = first.load(), second.load()
    changed = 0
    total = 0
    for y in range(0, first.size[1]):
        for x in range(0, first.size[0]):
            one, two = pa[x, y], pb[x, y]
            delta = max(abs(one[i] - two[i]) for i in range(3))
            if delta > 12:
                changed += 1
                total += delta
    return {"pixels": changed, "mean": total / changed if changed else 0.0}


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="http://localhost:8190")
    parser.add_argument("--out", required=True)
    parser.add_argument("--report", default=None)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    report = {"url": args.url}
    failures = []

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        observer = browser.new_page(viewport={"width": args.width, "height": args.height})
        errors = []
        for page in (observer,):
            page.on("pageerror", lambda e: errors.append(str(e)))
            page.on("console", lambda m: errors.append(m.text) if m.type == "error" else None)
        observer.goto(args.url)

        wait_for(observer, "the observer to become ready", lambda s: s.get("ready"), 60.0)
        wait_for(observer, "the country to finish loading", settled, 60.0)

        # 1 — the control: one tab, nobody else in the country. The camera is
        # pointed where the other player will stand, so the two pictures
        # differ by the body and by nothing else.
        alone = state(observer)
        report["alone"] = {
            "position": alone["position"],
            "entity_triangles": alone.get("entity_triangles"),
            "triangles": alone.get("triangles"),
            "players": alone.get("players"),
        }
        if alone.get("entity_triangles") != 0:
            failures.append(
                f"the control drew {alone.get('entity_triangles')} entity triangles "
                "with nobody else in the country"
            )

        # 2 — the walker. A second tab, the same server, the same spawn: it
        # walks north with `W` for two and a half seconds.
        walker = browser.new_page(viewport={"width": args.width, "height": args.height})
        walker.on("pageerror", lambda e: errors.append(str(e)))
        walker.on("console", lambda m: errors.append(m.text) if m.type == "error" else None)
        walker.goto(args.url)
        wait_for(walker, "the walker to become ready", lambda s: s.get("ready"), 60.0)
        wait_for(walker, "the walker to have ground", lambda s: s.get("grounded"), 60.0)
        walker.evaluate("([y, p]) => window.__westworld.set_look(y, p)", [0.0, 0.0])
        time.sleep(0.2)
        walker.keyboard.down("KeyW")
        time.sleep(2.5)
        walker.keyboard.up("KeyW")
        time.sleep(0.6)
        walked = state(walker)
        seen_by_walker = players(walker)
        report["walker"] = {
            "client": walked.get("client"),
            "position": walked["position"],
            "grounded": walked.get("grounded"),
            "entity_triangles": walked.get("entity_triangles"),
            "players": walked.get("players"),
            "sees": [p["client"] for p in seen_by_walker],
        }
        # Two tabs, two bodies: each draws the other and neither draws
        # itself. The walker's own tab is the control for the second half of
        # that sentence.
        if [p["client"] for p in seen_by_walker] != [alone.get("client")]:
            failures.append(
                "the walker's tab sees "
                f"{[p['client'] for p in seen_by_walker]}, not the one other "
                f"player {alone.get('client')}"
            )
        if walked.get("entity_triangles") != PLAYER_TRIANGLES:
            failures.append(
                f"the walker's tab drew {walked.get('entity_triangles')} entity "
                f"triangles, not the {PLAYER_TRIANGLES} of the one other player"
            )

        # 3 — the observer is told where the body is, points at it, and
        # photographs it.
        wait_for(observer, "the server to publish the walker", lambda s: s.get("players", 0) > 0, 30.0)
        published = players(observer)
        if not published:
            print("the server published no other player", file=sys.stderr)
            browser.close()
            return 1
        body = published[0]
        report["published"] = body
        distance = math.dist(alone["position"], body["position"])
        report["distance_from_the_camera"] = distance
        if distance < 2.0:
            failures.append(
                f"the walker is only {distance:.2f} blocks from the camera: "
                "a body that close is a wall, not a figure"
            )
        face(observer, alone["position"], body["position"], -0.05)
        time.sleep(0.8)
        observer.screenshot(path=f"{args.out}-with-a-second-tab.png")
        seen = state(observer)
        report["with_a_second_tab"] = {
            "entity_triangles": seen.get("entity_triangles"),
            "triangles": seen.get("triangles"),
            "players": seen.get("players"),
        }
        if seen.get("entity_triangles") != PLAYER_TRIANGLES:
            failures.append(
                f"the observer drew {seen.get('entity_triangles')} entity triangles, "
                f"not the {PLAYER_TRIANGLES} of one player model"
            )

        # 4 — the control picture, from the same camera, taken while the
        # walker was not in the country. It is taken **now** with the walker's
        # tab closed and the server given time to forget it (D43), which is
        # both the negative control and the proof that a body that has gone
        # is not drawn for ever.
        walker.close()
        deadline = time.time() + 20.0
        while time.time() < deadline and players(observer):
            time.sleep(0.2)
        time.sleep(1.0)
        gone = state(observer)
        observer.screenshot(path=f"{args.out}-one-tab.png")
        report["after_the_walker_left"] = {
            "entity_triangles": gone.get("entity_triangles"),
            "players": gone.get("players"),
        }
        if gone.get("players") != 0 or gone.get("entity_triangles") != 0:
            failures.append(
                f"the body is still drawn after its tab closed: "
                f"{gone.get('players')} players, "
                f"{gone.get('entity_triangles')} entity triangles"
            )

        report["picture_difference"] = difference(
            f"{args.out}-with-a-second-tab.png", f"{args.out}-one-tab.png"
        )
        if report["picture_difference"]["pixels"] < 500:
            failures.append(
                "the two pictures differ by only "
                f"{report['picture_difference']['pixels']} pixels: the body is not visible"
            )
        report["console_errors"] = errors
        if errors:
            failures.append(f"the browser reported {len(errors)} console errors")
        browser.close()

    if args.report:
        with open(args.report, "w") as f:
            json.dump(report, f, indent=2)
    print(json.dumps(report, indent=2))
    for failure in failures:
        print("FAIL " + failure, file=sys.stderr)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
