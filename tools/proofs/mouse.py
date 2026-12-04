#!/usr/bin/env python3
"""The mouse: click to lock, look around, left click to break, right click to place.

The first proof in this repo driven by a real pointer rather than `set_look`.
Pointer lock is what was broken: `pointerlockchange` is fired **at the
document** and it does **not bubble**, so the listener that used to sit on
the window in the bubble phase never ran once — the client stayed "unlocked"
forever, ignored every mouse event, and the game looked like it was ignoring
the mouse. Measured 2026-12-04 in Chromium (new headless): the event's target
is `document`, `bubbles` is `false`, and headless Chromium **can** lock a
pointer, so this can be proved end to end.

Three headless limits, stated honestly:

* injected mouse moves carry no `movementX/Y` delta under pointer lock, so
  the look step dispatches a synthetic `MouseEvent` with an explicit delta —
  the same handler a real mouse reaches;
* when the pointer locks, Chromium warps the cursor and may synthesize a
  mousemove carrying the warp as a movement delta, and whether that lands
  is racy in headless. A trusted click after the lock can therefore inject
  a spurious delta into the camera. Under a lock the coordinates of a click
  mean nothing — the handler reads the button — so the post-lock clicks are
  dispatched as same-shaped events on the canvas: the code path under test
  is the one a real click reaches, minus the cursor bookkeeping the harness
  cannot model;
* the browser-level Escape-to-unlock gesture cannot be injected, so the
  release step uses `document.exitPointerLock()`, which fires the same
  `pointerlockchange` event.

The negative control (D38) is built in: the click that takes the pointer
must **not** edit anything — the block under the crosshair must survive it.

    python3 tools/proofs/mouse.py --url http://localhost:8190 \
        --out docs/proofs/mouse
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


def aim(page, yaw, pitch):
    page.evaluate("([y, p]) => window.__westworld.set_look(y, p)", [yaw, pitch])


def look_around(page, dx, dy):
    """A mousemove with a movement delta — the event a locked pointer gets."""
    page.evaluate(
        "([dx, dy]) => document.dispatchEvent(new MouseEvent('mousemove', "
        "{movementX: dx, movementY: dy, bubbles: true}))",
        [dx, dy],
    )


def click_button(page, button):
    """A click the way a locked pointer delivers it: a mousedown on the
    canvas carrying the button, nothing else. Under a lock the coordinates
    mean nothing — see the module docstring."""
    page.evaluate(
        "([button]) => {"
        "  const c = document.getElementById('view');"
        "  c.dispatchEvent(new MouseEvent('mousedown', {button, bubbles: true}));"
        "  c.dispatchEvent(new MouseEvent('mouseup', {button, bubbles: true}));"
        "}",
        [button],
    )


def hint_hidden(page):
    return page.evaluate(
        "() => document.getElementById('click').classList.contains('hidden')"
    )


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="http://localhost:8190")
    parser.add_argument("--out", required=True, help="prefix for the pictures")
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    report = {"url": args.url}
    failures: list[str] = []

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        page = browser.new_page(viewport={"width": args.width, "height": args.height})
        console: list[str] = []
        page.on("pageerror", lambda e: console.append(str(e)))
        page.on(
            "console",
            lambda m: console.append(m.text) if m.type in ("error", "warning") else None,
        )
        page.goto(args.url)

        wait_for(page, "the client to become ready", lambda s: s.get("ready"), 60.0)

        # Aim at the town pad two blocks ahead so there is a block under the
        # crosshair: the street at the spawn point is flat ground at y=63.
        aim(page, math.pi, -0.6)
        time.sleep(1.0)
        s = state(page)
        target0 = s.get("target")
        if not target0:
            print("no block under the crosshair at the spawn point", file=sys.stderr)
            browser.close()
            return 1
        bx, by, bz = target0["block"]
        report["target_before_lock"] = target0["block"]
        solid_before = page.evaluate(f"() => window.__westworld.block_at({bx},{by},{bz})")
        report["target_block_before_lock"] = solid_before
        if solid_before == 0:
            print("the crosshair targets air", file=sys.stderr)
            browser.close()
            return 1
        page.screenshot(path=f"{args.out}-00-unlocked.png")

        # The click that takes the pointer: one real, trusted click on the
        # canvas, exactly what a person does.
        cx, cy = args.width // 2, args.height // 2
        page.mouse.click(cx, cy)
        try:
            s = wait_for(page, "the pointer to lock", lambda s: s.get("locked"), 10.0)
        except AssertionError as e:
            print(f"the click did not lock the pointer: {e}", file=sys.stderr)
            page.screenshot(path=f"{args.out}-FAIL-nolock.png")
            browser.close()
            return 1
        locked_element = page.evaluate(
            "() => document.pointerLockElement ? document.pointerLockElement.id : null"
        )
        report["pointer_lock_element"] = locked_element
        if locked_element != "view":
            failures.append(f"pointerLockElement is {locked_element}, not the canvas")
        deadline = time.time() + 5.0
        while time.time() < deadline and not hint_hidden(page):
            time.sleep(0.1)
        if not hint_hidden(page):
            failures.append("the click-to-look hint is still showing while locked")

        # Let the lock's cursor warp settle before measuring anything.
        time.sleep(1.0)

        # The negative control: the locking click is not an edit. The warp
        # may have moved the camera — it may not edit anything.
        block_after_lock = page.evaluate(f"() => window.__westworld.block_at({bx},{by},{bz})")
        report["target_block_after_lock_click"] = block_after_lock
        if block_after_lock != solid_before:
            failures.append("the click that locked the pointer broke a block")

        # Look around: the camera turns by exactly sensitivity x the delta.
        aim(page, math.pi, -0.6)
        time.sleep(0.3)
        before = state(page)
        yaw0, pitch0 = before["yaw"], before["pitch"]
        sensitivity = 0.0025  # the client's default, radians per pixel
        look_around(page, 120, -60)
        time.sleep(0.4)
        after = state(page)
        report["yaw_before_look"] = yaw0
        report["yaw_after_look"] = after["yaw"]
        report["pitch_after_look"] = after["pitch"]
        if abs((after["yaw"] - yaw0) - (-120 * sensitivity)) > 1e-3:
            failures.append(
                f"moving the mouse 120px right turned the head {after['yaw'] - yaw0:.4f} rad, "
                f"not {-120 * sensitivity:.4f}"
            )
        if abs((after["pitch"] - pitch0) - (60 * sensitivity)) > 1e-3:
            failures.append(
                f"moving the mouse 60px down turned the head {after['pitch'] - pitch0:.4f} rad, "
                f"not {60 * sensitivity:.4f}"
            )
        page.screenshot(path=f"{args.out}-01-locked-and-looked.png")

        # Left click under lock: break the block under the crosshair.
        aim(page, math.pi, -0.6)
        time.sleep(0.5)
        target = state(page)["target"]
        if not target:
            print("no block under the crosshair to break", file=sys.stderr)
            browser.close()
            return 1
        bx, by, bz = target["block"]
        report["breaking"] = target["block"]
        click_button(page, 0)
        broke = 0
        for _ in range(50):
            time.sleep(0.1)
            broke = page.evaluate(f"() => window.__westworld.block_at({bx},{by},{bz})")
            if broke == 0:
                break
        report["block_after_left_click"] = broke
        if broke != 0:
            failures.append(f"the left click did not break block {target['block']}")
        page.screenshot(path=f"{args.out}-02-after-left-click.png")

        # Right click under lock: place the selected block against the face
        # the crosshair now finds (in the hole the left click just made).
        time.sleep(0.5)
        target = state(page)["target"]
        if not target:
            print("no face to place against", file=sys.stderr)
            browser.close()
            return 1
        px, py, pz = target["place"]
        report["placing_at"] = target["place"]
        placed_before = page.evaluate(f"() => window.__westworld.block_at({px},{py},{pz})")
        click_button(page, 2)
        placed = placed_before
        for _ in range(50):
            time.sleep(0.1)
            placed = page.evaluate(f"() => window.__westworld.block_at({px},{py},{pz})")
            if placed != 0:
                break
        report["block_after_right_click"] = placed
        if placed == 0:
            failures.append(f"the right click did not place a block at {target['place']}")
        page.screenshot(path=f"{args.out}-03-after-right-click.png")

        # Release: the same `pointerlockchange` event Escape raises on a real
        # desktop, delivered here by `exitPointerLock` because headless
        # Chromium cannot inject the browser-level gesture.
        page.evaluate("() => document.exitPointerLock()")
        try:
            wait_for(page, "the pointer to unlock", lambda s: not s.get("locked"), 10.0)
            deadline = time.time() + 5.0
            while time.time() < deadline and hint_hidden(page):
                time.sleep(0.1)
            if hint_hidden(page):
                failures.append("the click-to-look hint did not come back after unlocking")
        except AssertionError as e:
            failures.append(f"the pointer did not unlock: {e}")
        report["locked_after_release"] = state(page)["locked"]

        report["console_errors_or_warnings"] = console
        for line in console:
            if "pointer lock refused" in line or "pointerlockerror" in line:
                failures.append(f"the browser refused the pointer lock: {line}")

        browser.close()

    print(json.dumps(report, indent=2))
    if failures:
        for f in failures:
            print("FAIL: " + f, file=sys.stderr)
        return 1
    print(
        f"locked by a click, looked around, broke a block with the left click, "
        f"placed one with the right click; pictures: {args.out}-*.png"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())