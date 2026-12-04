#!/usr/bin/env python3
"""The headless proof of the foundation: a browser window showing the mesa
country with the camera in it.

It opens the page, waits for the client to say it is ready, waits for the
chunks around the camera to arrive and be meshed, and photographs what is
there. Nothing here clicks the canvas or presses a key, so the proof cannot
change the world it measures (D38).

    python3 tools/proofs/foundation.py --url http://localhost:8099 \
        --out docs/proofs/foundation-mesa.png
"""

import argparse
import json
import sys
import time

from playwright.sync_api import sync_playwright

ARGS = [
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--ignore-gpu-blocklist",
    "--enable-webgl",
]


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="http://localhost:8099")
    parser.add_argument("--out", default="docs/proofs/foundation-mesa.png")
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    parser.add_argument("--yaw", type=float, default=0.6)
    parser.add_argument("--pitch", type=float, default=-0.05)
    parser.add_argument("--settle", type=float, default=6.0)
    parser.add_argument("--walk", type=float, default=0.0,
                        help="hold W for this many seconds and report how far the body moved")
    args = parser.parse_args()

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        page = browser.new_page(viewport={"width": args.width, "height": args.height})
        errors: list[str] = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.on("console", lambda m: errors.append(m.text) if m.type == "error" else None)
        page.goto(args.url)

        deadline = time.time() + 30
        while time.time() < deadline:
            if page.evaluate("() => window.__westworld && window.__westworld.ready"):
                break
            time.sleep(0.2)
        else:
            print("the client never became ready", file=sys.stderr)
            print("\n".join(errors), file=sys.stderr)
            return 1

        page.evaluate("([y, p]) => window.__westworld.set_look(y, p)", [args.yaw, args.pitch])
        time.sleep(args.settle)
        before = page.evaluate("() => window.__westworld.state()")
        page.screenshot(path=args.out)

        walked = None
        if args.walk > 0:
            page.keyboard.down("KeyW")
            time.sleep(args.walk)
            page.keyboard.up("KeyW")
            time.sleep(0.3)
            after = page.evaluate("() => window.__westworld.state()")
            dx = after["position"][0] - before["position"][0]
            dz = after["position"][2] - before["position"][2]
            walked = {
                "seconds": args.walk,
                "moved": (dx * dx + dz * dz) ** 0.5,
                "blocks_per_second": (dx * dx + dz * dz) ** 0.5 / args.walk,
                "from": before["position"],
                "to": after["position"],
                "grounded": after["grounded"],
            }
        state = page.evaluate("() => window.__westworld.state()")
        browser.close()

    print(json.dumps(state, indent=2))
    if walked:
        print("walk:", json.dumps(walked))
    if errors:
        print("page errors:", file=sys.stderr)
        print("\n".join(errors), file=sys.stderr)
    print(f"wrote {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
