#!/usr/bin/env python3
"""One camera, one picture of the town.

The camera is placed by the **server** (`--spawn x,z`), not by the client:
the server owns the player (D30), so a client that teleports itself is
corrected straight back to where the server says it is. This script only
points the camera (`set_look`, because a headless browser cannot lock a
pointer) and photographs what is there. It clicks nothing and presses
nothing, so it cannot change the world it measures (D38).

    python3 tools/proofs/town.py --url http://localhost:8099 \
        --out docs/proofs/town-street.png --yaw 3.14159 --pitch 0.0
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
    parser.add_argument("--out", required=True)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    parser.add_argument("--yaw", type=float, default=3.14159265)
    parser.add_argument("--pitch", type=float, default=0.0)
    parser.add_argument("--settle", type=float, default=10.0)
    parser.add_argument(
        "--clean",
        action="store_true",
        help="hide the page's DOM overlays (hud, title, crosshair, bars) so "
        "the picture measures the world, not the interface. Measurement shots "
        "only: the shipped screen keeps its overlays.",
    )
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

        if args.clean:
            # The overlays are DOM elements over the canvas; the world is the
            # canvas. Hide them so a picture can be measured.
            page.evaluate(
                "() => { for (const id of ['crosshair', 'hud', 'click',"
                " 'hotbar', 'craftbar', 'note', 'status', 'title',"
                " 'inventory', 'compass', 'debug', 'pause']) {"
                " const el = document.getElementById(id);"
                " if (el) el.style.display = 'none'; } }"
            )

        page.evaluate("([y, p]) => window.__westworld.set_look(y, p)", [args.yaw, args.pitch])
        time.sleep(args.settle)
        page.evaluate("([y, p]) => window.__westworld.set_look(y, p)", [args.yaw, args.pitch])
        time.sleep(0.5)
        page.screenshot(path=args.out)
        state = page.evaluate("() => window.__westworld.state()")
        eye = page.evaluate("() => window.__westworld.eye()")
        browser.close()

    print(json.dumps({"eye": eye, "state": state}, indent=2))
    if errors:
        print("page errors:", file=sys.stderr)
        print("\n".join(errors), file=sys.stderr)
    print(f"wrote {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
