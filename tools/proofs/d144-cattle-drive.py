#!/usr/bin/env python3
"""The cattle-drive proof (D144, roadmap F8): the drive's dust, the cattle
dog and the trail markers — through somebody else's eyes, before and after,
at the same cameras.

The dogs are entities the **server** owns (D30): this script never moves them
and never decides where they go. It reads where the server published them
(`window.__westworld.dogs()`), walks the player toward the nearest the way a
person walks (W, re-facing as the gap closes), and photographs:

  -dog     the nearest dog the server published, close enough to read its
            gait: the after run draws the rigged GLB herding dog; the before
            run's client has never heard of a dog and draws the drive empty
  -drive   the dog with the herd behind it: the drive at work, dust and all —
            the herd wanders and the dogs trot, and both kick the road's own
            dust up (the dust puff tile, D144)
  -trail   the drive's trail: the trail-marker block the server laid from the
            town's west gate through the spawn into the open country. The
            after run's block table knows the marker and its atlas wears the
            blaze; the before run's client renders the block as air — the
            negative control, not a missing feature

The trail marker is found with the client's own eyes (`window.__westworld.
block_at`), scanned in a window round the player: the player spawns near the
trail's own line, and the scan is one round-trip, not thousands.

It presses the same keys a person presses (W) and clicks nothing but the Play
button; with a `--no-world` server it cannot dirty a world file (D38).

    python3 tools/proofs/d144-cattle-drive.py --url http://localhost:8462 \
        --out docs/proofs/d144-cattle-drive-after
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

# The observer's eye, over the player's feet (westworld-sim's EYE_HEIGHT):
# the pitch of a shot is the angle from THIS, not from the feet — a proof that
# aims from the feet looks up at the dog's belly.
EYE_HEIGHT = 1.62
# The dog's own frame: the withers sit 0.55 m over its feet (the spec's
# shoulder), and the shot aims at the middle of the body, not at the head.
DOG_HEIGHT = 0.35
# The herd's frame: the ox's barrel centre, the way the herd shots aim.
HERD_HEIGHT = 0.78
# The trail marker is a full block; the shot aims at its middle.
MARKER_HEIGHT = 0.5


def state(page):
    try:
        return page.evaluate("() => window.__westworld.state()")
    except Exception:
        return {"ready": False}


def dogs(page):
    try:
        return json.loads(page.evaluate("() => window.__westworld.dogs()"))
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
    plus EYE_HEIGHT — down to that height, and the yaw still faces it."""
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


def find_marker(page, lo_x, hi_x, lo_z, hi_z):
    """The trail marker nearest the scan window, found with the client's own
    eyes: one round-trip that scans a window of columns for block 47 sitting
    on the ground. `None` when the window holds no marker — the before run's
    client renders the block as air, and this returns None there too."""
    script = """
    ([loX, hiX, loZ, hiZ]) => {
      const W = window.__westworld;
      let best = null;
      let bestD = 1e9;
      const me = W.state().position;
      for (let x = loX; x <= hiX; x++) {
        for (let z = loZ; z <= hiZ; z++) {
          for (let y = 75; y >= 40; y--) {
            if (W.block_at(x, y, z) === 47) {
              const d = (x - me[0]) ** 2 + (z - me[2]) ** 2;
              if (d < bestD) { bestD = d; best = [x, y, z]; }
              break;
            }
          }
        }
      }
      return best;
    }
    """
    try:
        return page.evaluate(script, [lo_x, hi_x, lo_z, hi_z])
    except Exception:
        return None


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="http://localhost:8462")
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

        me = state(page)["position"]
        report["camera_start"] = me

        # 1 — the trail, first: the marker stands beside the player's own
        # spawn (the trail runs from the town's west gate through the spawn),
        # so the scan window is a few blocks round the start.
        marker = find_marker(page, 4, 20, 10, 30)
        report["trail_marker"] = marker
        if marker is None:
            print("no trail marker in the window round the spawn", file=sys.stderr)
            report["trail_error"] = "no marker found"
        else:
            # Walk to it the way a person walks: face it, hold W, re-face.
            target = [marker[0] + 0.5, marker[1] + 0.0, marker[2] + 0.5]
            end = time.time() + 30.0
            page.keyboard.down("KeyW")
            try:
                while time.time() < end:
                    s = state(page)
                    d = dist(s["position"], target)
                    face_height(page, s["position"], target, MARKER_HEIGHT)
                    if d < 3.0:
                        break
                    time.sleep(0.3)
            finally:
                page.keyboard.up("KeyW")
            s = state(page)
            d = dist(s["position"], target)
            report["trail_distance"] = d
            face_height(page, s["position"], target, MARKER_HEIGHT)
            time.sleep(0.6)
            page.screenshot(path=f"{args.out}-trail.png")
            print(f"wrote {args.out}-trail.png at {d:.1f} m from the marker")

        # 2 — the dog: walk to the nearest the server published. The dogs work
        # the herd's centre, so this walk carries the player to the herd too.
        deadline = time.time() + 30.0
        while time.time() < deadline and not dogs(page):
            time.sleep(0.2)
        drive = dogs(page)
        report["dogs_published"] = len(drive)
        if not drive:
            # The before run's client has never heard of a dog: the drive is
            # empty, and that is the picture.
            print("no dogs published — the drive is empty in this run", file=sys.stderr)
            report["dog_error"] = "no dogs published"
        else:
            end = time.time() + 60.0
            page.keyboard.down("KeyW")
            near = 0
            try:
                while time.time() < end:
                    now = dogs(page)
                    s = state(page)
                    if not now:
                        break
                    near = min(
                        range(len(now)),
                        key=lambda i: dist(s["position"], now[i]["position"]),
                    )
                    d = dist(s["position"], now[near]["position"])
                    face(page, s["position"], now[near]["position"], -0.02)
                    if d < 3.5:
                        break
                    time.sleep(0.3)
            finally:
                page.keyboard.up("KeyW")
            now = dogs(page)
            s = state(page)
            if now:
                near = min(
                    range(len(now)),
                    key=lambda i: dist(s["position"], now[i]["position"]),
                )
                d = dist(s["position"], now[near]["position"])
                report["dog_distance"] = d
                report["dog"] = {
                    "id": now[near]["id"],
                    "position": now[near]["position"],
                    "distance": now[near]["distance"],
                }
                face_height(page, s["position"], now[near]["position"], DOG_HEIGHT)
                time.sleep(0.6)
                page.screenshot(path=f"{args.out}-dog.png")
                print(f"wrote {args.out}-dog.png at {d:.1f} m from dog #{now[near]['id']}")

                # 3 — the drive at work: from where the dog shot stands, face
                # the herd's centre — the dog between the camera and the herd,
                # the herd wandering and kicking its own dust up.
                herd = animals(page)
                if herd:
                    cx = sum(a["position"][0] for a in herd) / len(herd)
                    cz = sum(a["position"][2] for a in herd) / len(herd)
                    face_height(
                        page,
                        state(page)["position"],
                        [cx, 0.0, cz],
                        HERD_HEIGHT,
                    )
                    time.sleep(0.6)
                    page.screenshot(path=f"{args.out}-drive.png")
                    print(f"wrote {args.out}-drive.png facing the herd's centre")
                report["entity_triangles"] = state(page).get("entity_triangles")

    report["errors"] = errors
    print(json.dumps(report, indent=2))
    if errors:
        print("the page threw:", file=sys.stderr)
        for e in errors:
            print("  " + e, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())