#!/usr/bin/env python3
"""Watch the townsman walk one stop of his day.

The townsman is an entity the **server** owns (D30): this script never moves
him and never decides where he goes. It watches what the server publishes and
photographs him standing at a stop, crossing the street, and standing at the
next one.

    python3 tools/proofs/npc.py --url http://localhost:8180 \
        --out docs/proofs/npc --from-stop bank --to-stop saloon

With `--expect-npcs 0` it is the negative control: the same cameras against a
server started with `--no-npc`, where the street must have nobody in it and
the frame must draw nothing extra.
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
    and a negative control taken then shows an empty sky and proves nothing —
    which is exactly what the first version of this proof did.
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


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="http://localhost:8180")
    parser.add_argument("--out", required=True, help="prefix for the pictures")
    parser.add_argument("--expect-npcs", type=int, default=1)
    parser.add_argument("--from-stop", default="bank")
    parser.add_argument("--to-stop", default="saloon")
    parser.add_argument(
        "--aim",
        default=None,
        help="world position to point the camera at, for the negative control",
    )
    parser.add_argument("--report", default=None, help="write the JSON report here too")
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    report = {
        "url": args.url,
        "expect_npcs": args.expect_npcs,
        "from_stop": args.from_stop,
        "to_stop": args.to_stop,
    }

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        page = browser.new_page(viewport={"width": args.width, "height": args.height})
        errors: list[str] = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.on("console", lambda m: errors.append(m.text) if m.type == "error" else None)
        page.goto(args.url)

        wait_for(page, "the client to become ready", lambda s: s.get("ready"), 60.0)
        wait_for(page, "the country to finish loading", settled, 60.0)
        wait_for(page, "the server to publish a townsman", lambda s: s.get("npcs", 0) > 0, 30.0) \
            if args.expect_npcs else None

        before = state(page)
        report["entity_triangles"] = before.get("entity_triangles")

        if args.expect_npcs == 0:
            # The negative control: the **same camera** the main run pointed
            # at the townsman, with the townsman taken away. A control that
            # looks somewhere else is not a control.
            me = before["position"]
            if args.aim:
                aim = [float(v) for v in args.aim.split(",")]
                face(page, me, aim, -0.02)
                report["aim"] = aim
                time.sleep(0.5)
            page.screenshot(path=f"{args.out}-no-npc.png")
            after = state(page)
            report["npcs"] = after.get("npcs")
            report["entity_triangles_after"] = after.get("entity_triangles")
            report["horses"] = after.get("horses")
            report["triangles"] = after.get("triangles")
            report["meshed"] = after.get("meshed")
            browser.close()
            print(json.dumps(report, indent=2))
            if after.get("npcs") != 0:
                print("the control has a townsman who does not exist", file=sys.stderr)
                return 1
            if after.get("entity_triangles") != before.get("entity_triangles"):
                print(
                    "the control's entity triangles changed between two frames "
                    f"of a loaded world: {before.get('entity_triangles')} then "
                    f"{after.get('entity_triangles')}",
                    file=sys.stderr,
                )
                return 1
            print(f"wrote {args.out}-no-npc.png")
            return 0

        # 1 — he is standing at the stop the clock says, and he is not
        # walking. The camera is pointed at him from where the server put the
        # player; it is not moved, because the server owns the player.
        at = npcs(page)
        if not at:
            print("the server published no townsman", file=sys.stderr)
            return 1
        report["at_start"] = at[0]
        if at[0]["walking"]:
            print(f"he was already walking at {at[0]}", file=sys.stderr)
            return 1
        if at[0]["stop"] != args.from_stop:
            print(
                f"he is at the {at[0]['stop']} and the proof expected the {args.from_stop}",
                file=sys.stderr,
            )
            return 1
        me = state(page)["position"]
        report["camera"] = me
        face(page, me, at[0]["position"], -0.02)
        time.sleep(0.5)
        page.screenshot(path=f"{args.out}-at-his-stop.png")

        # 2 — he sets off. The clock reaching the next stop's hour is the
        # server's decision, so this waits for it rather than timing it.
        wait_for(page, "the townsman to set off", lambda s: bool(npcs(page)) and npcs(page)[0]["walking"], 90.0)
        report["clock_when_he_set_off"] = state(page).get("clock")
        report["walking_towards"] = npcs(page)[0]["stop"]

        # 3 — sample the walk. The speed is measured from samples taken while
        # he is moving: a screenshot inside the window would add its own
        # seconds to the clock and the number would be the screenshot's.
        samples = []
        began = time.time()
        photographed = False
        while time.time() - began < 30.0:
            now = npcs(page)
            if not now:
                break
            n = now[0]
            samples.append((time.time(), n["position"], n["distance"], n["walking"]))
            if not n["walking"]:
                break
            # Photograph him mid-street, as close as the camera gets.
            if not photographed and abs(n["position"][0] - me[0]) < 1.5:
                face(page, me, n["position"], -0.05)
                page.screenshot(path=f"{args.out}-crossing-the-street.png")
                photographed = True
            time.sleep(0.1)
        if not photographed:
            mid = samples[len(samples) // 2][1]
            face(page, me, mid, -0.05)
            page.screenshot(path=f"{args.out}-crossing-the-street.png")

        walking = [s for s in samples if s[3]]
        if len(walking) < 2:
            print("he was never sampled walking", file=sys.stderr)
            return 1
        seconds = walking[-1][0] - walking[0][0]
        covered = walking[-1][2] - walking[0][2]
        start_pos = at[0]["position"]
        report["walk"] = {
            "samples": len(walking),
            "seconds": seconds,
            "blocks": covered,
            "blocks_per_second": covered / seconds if seconds > 0 else 0.0,
            "from": walking[0][1],
            "to": walking[-1][1],
        }

        # 4 — he arrives, at the stop the schedule says.
        wait_for(page, "the townsman to arrive", lambda s: bool(npcs(page)) and not npcs(page)[0]["walking"], 90.0)
        time.sleep(0.5)
        arrived = npcs(page)[0]
        report["arrived"] = {
            "stop": arrived["stop"],
            "hour": arrived["hour"],
            "position": arrived["position"],
            "distance": arrived["distance"],
            "clock": state(page).get("clock"),
        }
        if arrived["stop"] != args.to_stop:
            print(
                f"he arrived at the {arrived['stop']} and the proof expected the {args.to_stop}",
                file=sys.stderr,
            )
            return 1
        face(page, state(page)["position"], arrived["position"], -0.02)
        time.sleep(0.5)
        page.screenshot(path=f"{args.out}-at-the-next-stop.png")

        # How far he walked against how far apart the two doorsteps are. The
        # street has horses tied at the rails between the bank and the saloon,
        # so he walks *round* them and the walked distance is longer than the
        # straight line: that difference is the detour, measured.
        straight = math.dist(
            [start_pos[0], start_pos[2]],
            [arrived["position"][0], arrived["position"][2]],
        )
        report["route"] = {
            "walked": arrived["distance"],
            "straight_line": straight,
            "detour": arrived["distance"] - straight,
        }

        report["final"] = state(page)
        browser.close()

    print(json.dumps(report, indent=2))
    if args.report:
        with open(args.report, "w", encoding="utf-8") as handle:
            json.dump(report, handle, indent=2)
    if errors:
        print("page errors:", file=sys.stderr)
        print("\n".join(errors), file=sys.stderr)
    print(f"wrote {args.out}-*.png")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
