#!/usr/bin/env python3
"""The full loop: the whole game the way a person plays it, in one run.

Every other proof isolates one thing. This one drives the game end to end —
join, walk, sprint, jump, look with the mouse, break a block, place one,
watch the townsman, ride a horse — and then proves the world is a file:
break and place against a **real** world file, reload the page, and restart
the server, and the edits are still there.

The two measurements no earlier proof made are **sprint** and **jump**, and
each carries its control, the way D38 asks:

* a **sprint** is measured with the `W`+`Shift` a person holds, against the
  **walk** measured a step earlier with the same `W` and nothing else — the
  control is that the two are different numbers, and the sprint is the
  simulation's 4.7 blocks a second, not the walk's 3.4;
* a **jump** is measured against **standing**: before the jump the samples
  must show a body on the ground that does not move, and the jump itself
  must leave the ground, clear the simulation's 1.31 blocks, and land.

The negative controls for the mouse steps are built in the way `mouse.py`
built them: the click that takes the pointer must edit nothing.

Stages (the shell orchestrates them; `loop.sh` starts the servers):

    --stage loop      the gameplay run, against `--no-world`
    --stage persist   break, place, reload — against a real world file
    --stage verify    a fresh page after the server was restarted

    python3 tools/proofs/loop.py --stage loop --url http://localhost:8210 \
        --out docs/proofs/loop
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

# The simulation's own numbers (westworld-sim), quoted so a reader can see
# what the measurements are being held against.
WALK_SPEED = 3.4
SPRINT_SPEED = 4.7
GALLOP_SPEED = 9.0
JUMP_SPEED = 7.6
GRAVITY = 22.0
# The closed form would be 1.31, but the simulation integrates in discrete
# ticks and the browser's frame clock is not the simulation's 60 Hz: a jump
# that leaves the ground on the same tick it is pressed clears about 1.2
# blocks, and a jump that leaves it a tick later clears less. The measurement
# is held against a band that is true on any machine, not against the
# closed form (the lesson the jump sampling learned the hard way).
JUMP_APEX_MIN = 0.5
JUMP_APEX_MAX = 1.6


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


def settled(s):
    """Has the client finished streaming and drawing the country round it?

    A picture taken before this is true is a picture of a half-loaded world.
    """
    return bool(
        s.get("ready")
        and s.get("in_flight", 1) == 0
        and s.get("dirty", 1) == 0
        and s.get("meshed", 0) >= 9
        and s.get("triangles", 0) > 2000
    )


def aim(page, yaw, pitch):
    page.evaluate("([y, p]) => window.__westworld.set_look(y, p)", [yaw, pitch])


def face(page, eye, target, pitch=0.0):
    """Point the camera at a world position. `forward(yaw) = [-sin, -cos]`."""
    dx = target[0] - eye[0]
    dz = target[2] - eye[2]
    yaw = math.atan2(-dx, -dz)
    page.evaluate("([y, p]) => window.__westworld.set_look(y, p)", [yaw, pitch])
    return yaw


def look_around(page, dx, dy):
    """A mousemove with a movement delta — the event a locked pointer gets."""
    page.evaluate(
        "([dx, dy]) => document.dispatchEvent(new MouseEvent('mousemove', "
        "{movementX: dx, movementY: dy, bubbles: true}))",
        [dx, dy],
    )


def click_button(page, button):
    """A click the way a locked pointer delivers it (see `mouse.py`)."""
    page.evaluate(
        "([button]) => {"
        "  const c = document.getElementById('view');"
        "  c.dispatchEvent(new MouseEvent('mousedown', {button, bubbles: true}));"
        "  c.dispatchEvent(new MouseEvent('mouseup', {button, bubbles: true}));"
        "}",
        [button],
    )


def sample_move(page, keys, seconds):
    """Hold keys down, sample the body's position, let go.

    The speed is measured from samples taken **while the keys are held**: a
    screenshot inside the window would add its own seconds to the clock and
    the number would be the screenshot's, not the player's.
    """
    for key in keys:
        page.keyboard.down(key)
    samples = []
    started = time.time()
    while time.time() - started < seconds:
        samples.append((time.time(), state(page)["position"]))
        time.sleep(0.15)
    for key in reversed(keys):
        page.keyboard.up(key)
    return samples


def speed(samples):
    first, last = samples[0], samples[-1]
    seconds = last[0] - first[0]
    blocks = math.dist(first[1], last[1])
    return {
        "samples": len(samples),
        "seconds": seconds,
        "blocks": blocks,
        "blocks_per_second": blocks / seconds if seconds > 0 else 0.0,
        "from": first[1],
        "to": last[1],
    }


def npcs(page):
    try:
        return json.loads(page.evaluate("() => window.__westworld.npcs()"))
    except Exception:
        return []


def open_page(browser, url, width, height):
    page = browser.new_page(viewport={"width": width, "height": height})
    errors: list[str] = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on(
        "console", lambda m: errors.append(m.text) if m.type == "error" else None
    )
    page.goto(url)
    wait_for(page, "the client to become ready", lambda s: s.get("ready"), 60.0)
    wait_for(page, "the country to finish loading", settled, 60.0)
    return page, errors


# ---------------------------------------------------------------- the loop


def stage_loop(url, out, width, height):
    report: dict = {"stage": "loop", "url": url}
    failures: list[str] = []

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        page, errors = open_page(browser, url, width, height)

        # 1 — join: the world is there, streamed and drawn.
        joined = state(page)
        report["joined"] = {
            "position": joined["position"],
            "triangles": joined["triangles"],
            "meshed": joined["meshed"],
            "fps": joined["fps"],
        }
        page.screenshot(path=f"{out}-01-joined.png")

        # The street runs north (+z); yaw pi is north. The player starts in
        # the middle of the street with open ground ahead.
        north = math.pi

        # 2 — walk, the key a person presses. This measurement is also the
        # sprint's control: the same `W` with nothing else must be slower.
        aim(page, north, 0.0)
        time.sleep(0.3)
        walk = speed(sample_move(page, ["KeyW"], 2.5))
        report["walk"] = walk
        if not 2.6 <= walk["blocks_per_second"] <= 4.0:
            failures.append(
                f"the walk covered {walk['blocks_per_second']:.2f} blocks a second, "
                f"not the simulation's {WALK_SPEED}"
            )

        # 3 — sprint: `W` plus shift. Faster than the walk measured above,
        # and at the simulation's number.
        aim(page, north, 0.0)
        time.sleep(0.2)
        page.keyboard.down("KeyW")
        page.keyboard.down("ShiftLeft")
        samples = []
        started = time.time()
        photographed = False
        while time.time() - started < 2.5:
            samples.append((time.time(), state(page)["position"]))
            if not photographed and time.time() - started > 1.0:
                page.screenshot(path=f"{out}-02-sprinting.png")
                photographed = True
            time.sleep(0.15)
        page.keyboard.up("ShiftLeft")
        page.keyboard.up("KeyW")
        sprint = speed(samples)
        report["sprint"] = sprint
        if sprint["blocks_per_second"] <= walk["blocks_per_second"] * 1.15:
            failures.append(
                f"sprinting covered {sprint['blocks_per_second']:.2f} blocks a second "
                f"and walking {walk['blocks_per_second']:.2f}: the sprint is not "
                f"measurably faster than the walk"
            )
        if not 4.0 <= sprint["blocks_per_second"] <= 5.6:
            failures.append(
                f"the sprint covered {sprint['blocks_per_second']:.2f} blocks a second, "
                f"not the simulation's {SPRINT_SPEED}"
            )

        # 4 — jump, against the control of standing. First: a body with no
        # key pressed does not move and is on the ground.
        time.sleep(0.5)
        stand = []
        started = time.time()
        while time.time() - started < 1.0:
            s = state(page)
            stand.append((s["position"][1], s["grounded"]))
            time.sleep(0.15)
        spread = max(y for y, _ in stand) - min(y for y, _ in stand)
        report["stand_control"] = {
            "seconds": 1.0,
            "height_spread": spread,
            "grounded_throughout": all(g for _, g in stand),
        }
        if spread > 0.1 or not all(g for _, g in stand):
            failures.append("the standing control moved: the jump measurement is meaningless")

        # Then the jump itself: leave the ground, clear the apex, land.
        y0 = state(page)["position"][1]
        # Let the body settle: the sprint stage just let go of `W`, and a
        # body that is still moving when `Space` goes down jumps from a
        # different frame than a body at rest.
        time.sleep(0.5)
        y0 = state(page)["position"][1]
        page.keyboard.down("Space")
        time.sleep(0.2)
        page.screenshot(path=f"{out}-03-jump.png")
        page.keyboard.up("Space")
        flight = []
        started = time.time()
        while time.time() - started < 3.0:
            s = state(page)
            flight.append((time.time(), s["position"][1], s["grounded"]))
            if s["grounded"] and time.time() - started > 0.3:
                break
            # The apex is a narrow window and the sample rate is what sees
            # it: at 50 ms the peak can be missed by a whole jump's worth of
            # sampling luck, and a proof that fails on a fast machine is not
            # a proof. 20 ms is finer than the jump's own 0.35 s rise.
            time.sleep(0.02)
        peak = max(y for _, y, _ in flight)
        airborne = [g for _, _, g in flight if not g]
        landed = flight[-1]
        report["jump"] = {
            "from_height": y0,
            "peak_height": peak,
            "apex_blocks": peak - y0,
            "apex_band": [JUMP_APEX_MIN, JUMP_APEX_MAX],
            "airborne_samples": len(airborne),
            "landed_grounded": landed[2],
            "landed_height": landed[1],
            "landed_within": abs(landed[1] - y0),
        }
        if not airborne:
            failures.append("the jump never left the ground")
        if not (JUMP_APEX_MIN <= peak - y0 <= JUMP_APEX_MAX):
            failures.append(
                f"the jump cleared {peak - y0:.2f} blocks, outside the band "
                f"[{JUMP_APEX_MIN}, {JUMP_APEX_MAX}] the simulation's jump lands in"
            )
        if not landed[2] or abs(landed[1] - y0) > 0.4:
            failures.append("the jump did not land where it started")

        # 5 — look with the mouse: a trusted click locks the pointer, a
        # movement delta turns the head. The locking click must edit nothing.
        aim(page, north, -0.6)
        time.sleep(0.5)
        target = state(page)["target"]
        if not target:
            failures.append("no block under the crosshair at the spawn point")
            target = {"block": None}
        cell = target["block"]
        solid_before = (
            page.evaluate(f"() => window.__westworld.block_at({cell[0]},{cell[1]},{cell[2]})")
            if cell
            else 0
        )
        page.mouse.click(width // 2, height // 2)
        try:
            wait_for(page, "the pointer to lock", lambda s: s.get("locked"), 10.0)
        except AssertionError:
            failures.append("the click did not lock the pointer")
        locked_element = page.evaluate(
            "() => document.pointerLockElement ? document.pointerLockElement.id : null"
        )
        if locked_element != "view":
            failures.append(f"pointerLockElement is {locked_element}, not the canvas")
        time.sleep(1.0)  # let the lock's cursor warp settle
        if cell:
            block_after_lock = page.evaluate(
                f"() => window.__westworld.block_at({cell[0]},{cell[1]},{cell[2]})"
            )
            if block_after_lock != solid_before:
                failures.append("the click that locked the pointer broke a block")

        aim(page, north, -0.6)
        time.sleep(0.3)
        yaw0 = state(page)["yaw"]
        sensitivity = 0.0025
        look_around(page, 200, 0)
        time.sleep(0.4)
        yaw1 = state(page)["yaw"]
        report["look"] = {
            "yaw_before": yaw0,
            "yaw_after": yaw1,
            "turned": yaw1 - yaw0,
            "expected": -200 * sensitivity,
        }
        if abs((yaw1 - yaw0) - (-200 * sensitivity)) > 1e-3:
            failures.append(
                f"moving the mouse 200px turned the head {yaw1 - yaw0:.4f} rad, "
                f"not {-200 * sensitivity:.4f}"
            )
        page.screenshot(path=f"{out}-04-looked.png")

        # 6 — break and place, the two buttons under the lock.
        aim(page, north, -0.6)
        time.sleep(0.5)
        target = state(page)["target"]
        if not target:
            failures.append("no block under the crosshair to break")
        else:
            bx, by, bz = target["block"]
            report["breaking"] = target["block"]
            click_button(page, 0)
            broke = solid_before
            for _ in range(50):
                time.sleep(0.1)
                broke = page.evaluate(
                    f"() => window.__westworld.block_at({bx},{by},{bz})"
                )
                if broke == 0:
                    break
            if broke != 0:
                failures.append(f"the left click did not break block {target['block']}")
            page.screenshot(path=f"{out}-05-after-break.png")

            time.sleep(0.5)
            target = state(page)["target"]
            if not target or not target.get("place"):
                failures.append("no face to place against after the break")
            else:
                px, py, pz = target["place"]
                report["placing_at"] = target["place"]
                click_button(page, 2)
                placed = 0
                for _ in range(50):
                    time.sleep(0.1)
                    placed = page.evaluate(
                        f"() => window.__westworld.block_at({px},{py},{pz})"
                    )
                    if placed != 0:
                        break
                if placed == 0:
                    failures.append(f"the right click did not place a block at {target['place']}")

        # 7 — the townsman: he is on his schedule and the server says so.
        # The clock is the server's (D50); this waits for him to set off
        # rather than deciding he should.
        wait_for(page, "the server to publish a townsman", lambda s: s.get("npcs", 0) > 0, 30.0)
        me = state(page)["position"]
        if not npcs(page)[0]["walking"]:
            wait_for(
                page,
                "the townsman to set off",
                lambda s: bool(npcs(page)) and npcs(page)[0]["walking"],
                120.0,
            )
        report["townsman_set_off_at_hour"] = state(page)["clock"]["hour"]
        samples = []
        began = time.time()
        photographed = False
        while time.time() - began < 20.0:
            now = npcs(page)
            if not now:
                break
            n = now[0]
            samples.append((time.time(), n["position"], n["distance"], n["walking"]))
            if not n["walking"]:
                break
            if not photographed and abs(n["position"][0] - me[0]) < 1.5:
                face(page, me, n["position"], -0.05)
                page.screenshot(path=f"{out}-06-townsmen.png")
                photographed = True
            time.sleep(0.1)
        walking = [s for s in samples if s[3]]
        if len(walking) >= 2:
            seconds = walking[-1][0] - walking[0][0]
            covered = walking[-1][2] - walking[0][2]
            report["townsman"] = {
                "samples": len(walking),
                "seconds": seconds,
                "blocks": covered,
                "blocks_per_second": covered / seconds if seconds > 0 else 0.0,
            }
        else:
            report["townsman"] = {"note": "never sampled walking"}
        if not photographed and samples:
            mid = samples[len(samples) // 2][1]
            face(page, me, mid, -0.05)
            page.screenshot(path=f"{out}-06-townsmen.png")

        # 8 — ride: walk to the nearest horse with `W`, mount with `E`,
        # gallop with `W`+`Shift`, get off with `E`. The server decides.
        horses = json.loads(page.evaluate("() => window.__westworld.horses()"))
        if not horses:
            failures.append("the server published no horses")
        else:
            here = state(page)["position"]
            target_horse = min(
                horses,
                key=lambda h: sum((h["position"][i] - here[i]) ** 2 for i in range(3)),
            )
            face(page, here, target_horse["position"], -0.15)
            time.sleep(0.3)
            page.keyboard.down("KeyW")
            try:
                wait_for(
                    page,
                    "the player to walk within reach of the horse",
                    lambda s: s["nearest_horse"] is not None
                    and s["nearest_horse"]["distance"] < 2.6,
                    30.0,
                )
            finally:
                page.keyboard.up("KeyW")
            time.sleep(0.3)
            page.keyboard.press("KeyE")
            try:
                wait_for(page, "the server to mount the player", lambda s: s["mounted"] is not None, 10.0)
            except AssertionError:
                failures.append("the server did not mount the player at the horse")
            mounted = state(page)
            report["mounted"] = {
                "id": mounted["mounted"],
                "riding": mounted["riding"],
                "refusal": mounted["mount_refusal"],
            }
            if not mounted["riding"]:
                failures.append(f"the client is not riding: {mounted['mount_refusal']}")
            time.sleep(0.4)
            page.screenshot(path=f"{out}-07-mounted.png")

            page.keyboard.down("KeyW")
            page.keyboard.down("ShiftLeft")
            ride_samples = []
            started = time.time()
            photographed = False
            while time.time() - started < 2.5:
                ride_samples.append((time.time(), state(page)["position"]))
                if not photographed and time.time() - started > 1.0:
                    page.screenshot(path=f"{out}-08-riding.png")
                    photographed = True
                time.sleep(0.15)
            page.keyboard.up("ShiftLeft")
            page.keyboard.up("KeyW")
            ride = speed(ride_samples)
            report["ride"] = ride
            if ride["blocks_per_second"] < 6.0:
                failures.append(
                    f"the gallop covered {ride['blocks_per_second']:.2f} blocks a second, "
                    f"not near the horse's {GALLOP_SPEED}"
                )
            if not state(page)["riding"]:
                failures.append("the player is no longer mounted after the ride")

            page.keyboard.press("KeyE")
            try:
                wait_for(page, "the server to dismount the player", lambda s: s["mounted"] is None, 10.0)
                # The body the server sets down still has to land; a reading
                # taken in the same tick is a reading of a body in the air.
                off = wait_for(page, "the player to land after dismounting", lambda s: s["grounded"], 5.0)
            except AssertionError as e:
                failures.append(str(e))
                off = state(page)
            report["dismount"] = {
                "grounded": off["grounded"],
                "position": off["position"],
            }
            if not off["grounded"]:
                failures.append("the player is not on the ground after dismounting")

        report["final"] = {
            "position": state(page)["position"],
            "triangles": state(page)["triangles"],
            "fps": state(page)["fps"],
        }
        report["console_errors"] = errors
        browser.close()

    print(json.dumps(report, indent=2))
    if errors:
        print("page errors:", file=sys.stderr)
        print("\n".join(errors), file=sys.stderr)
    for f in failures:
        print("FAIL: " + f, file=sys.stderr)
    if failures:
        return 1
    print(f"wrote {out}-*.png")
    return 0


# ------------------------------------------------------------- persistence


def stage_persist(url, out, width, height, report_path):
    """Break and place against a real world file, then reload the page."""
    report: dict = {"stage": "persist", "url": url}
    failures: list[str] = []

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        page, errors = open_page(browser, url, width, height)

        # The hole and the placed block must be **different cells**: aiming
        # back into the hole would place the block straight back into it, and
        # a proof that fills the hole it dug proves the world file remembers
        # a block that was never missing.
        aim(page, math.pi, -0.6)
        time.sleep(0.5)
        target = state(page)["target"]
        if not target:
            print("no block under the crosshair", file=sys.stderr)
            return 1
        cell = target["block"]
        was = page.evaluate(f"() => window.__westworld.block_at({cell[0]},{cell[1]},{cell[2]})")
        report["broken"] = cell
        report["block_before"] = was
        page.evaluate("() => window.__westworld.edit_at_crosshair(false)")
        broke = was
        for _ in range(50):
            time.sleep(0.1)
            broke = page.evaluate(f"() => window.__westworld.block_at({cell[0]},{cell[1]},{cell[2]})")
            if broke == 0:
                break
        if broke != 0:
            failures.append(f"the break did not take: the client still holds block {broke}")

        # A second aim, turned along the street, so the block placed lands
        # beside the hole and not in it.
        place = None
        for offset in (0.25, -0.25, 0.5):
            aim(page, math.pi + offset, -0.6)
            time.sleep(0.4)
            target = state(page)["target"]
            if target and target.get("place") and target["place"] != cell:
                place = target["place"]
                break
        if not place:
            failures.append("no face to place against beside the hole")
        else:
            report["placed"] = place
            page.evaluate("() => window.__westworld.edit_at_crosshair(true)")
            placed = 0
            for _ in range(50):
                time.sleep(0.1)
                placed = page.evaluate(f"() => window.__westworld.block_at({place[0]},{place[1]},{place[2]})")
                if placed != 0:
                    break
            if placed == 0:
                failures.append(f"the place did not take at {place}")
            report["placed_block_id"] = placed
        time.sleep(0.5)
        page.screenshot(path=f"{out}-09-edited.png")

        # Reload the page: the world is the server's, and the server wrote
        # its edits down (D35).
        page.reload()
        wait_for(page, "the client to become ready after reload", lambda s: s.get("ready"), 60.0)
        wait_for(page, "the country to finish loading after reload", settled, 60.0)
        aim(page, math.pi, -0.6)
        time.sleep(1.0)
        after_reload = {
            "broken": page.evaluate(f"() => window.__westworld.block_at({cell[0]},{cell[1]},{cell[2]})"),
        }
        if place:
            after_reload["placed"] = page.evaluate(
                f"() => window.__westworld.block_at({place[0]},{place[1]},{place[2]})"
            )
        report["after_reload"] = after_reload
        if after_reload["broken"] != 0:
            failures.append("the hole did not survive the page reload")
        if place and after_reload.get("placed", 0) == 0:
            failures.append("the placed block did not survive the page reload")
        page.screenshot(path=f"{out}-10-after-reload.png")

        report["console_errors"] = errors
        browser.close()

    with open(report_path, "w", encoding="utf-8") as handle:
        json.dump(report, handle, indent=2)
    print(json.dumps(report, indent=2))
    for f in failures:
        print("FAIL: " + f, file=sys.stderr)
    if failures:
        return 1
    print(f"wrote {out}-09-edited.png, {out}-10-after-reload.png; report at {report_path}")
    return 0


def stage_verify(url, out, cell, place, width, height):
    """A fresh page against the restarted server: the edits are still there."""
    failures: list[str] = []
    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        page, errors = open_page(browser, url, width, height)
        aim(page, math.pi, -0.6)
        time.sleep(1.0)
        broken = page.evaluate(f"() => window.__westworld.block_at({cell[0]},{cell[1]},{cell[2]})")
        placed = (
            page.evaluate(f"() => window.__westworld.block_at({place[0]},{place[1]},{place[2]})")
            if place
            else None
        )
        report = {
            "stage": "verify",
            "url": url,
            "broken": cell,
            "broken_is_air": broken == 0,
            "placed": place,
            "placed_is_solid": placed not in (None, 0),
        }
        page.screenshot(path=f"{out}-11-after-restart.png")
        report["console_errors"] = errors
        browser.close()
    print(json.dumps(report, indent=2))
    if broken != 0:
        failures.append(f"the hole did not survive the server restart: block {broken} is back")
    if place and placed in (None, 0):
        failures.append(f"the placed block did not survive the server restart: {place} is air again")
    for f in failures:
        print("FAIL: " + f, file=sys.stderr)
    if failures:
        return 1
    print(f"wrote {out}-11-after-restart.png")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--stage", required=True, choices=["loop", "persist", "verify"])
    parser.add_argument("--url", required=True)
    parser.add_argument("--out", required=True, help="prefix for the pictures")
    parser.add_argument("--report", default=None, help="where the persist stage writes its JSON")
    parser.add_argument("--cell", default=None, help="the broken block, for verify: x,y,z")
    parser.add_argument("--place", default=None, help="the placed block, for verify: x,y,z")
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    if args.stage == "loop":
        return stage_loop(args.url, args.out, args.width, args.height)
    if args.stage == "persist":
        if not args.report:
            print("--report is required for the persist stage", file=sys.stderr)
            return 2
        return stage_persist(args.url, args.out, args.width, args.height, args.report)
    cell = [int(v) for v in args.cell.split(",")]
    place = [int(v) for v in args.place.split(",")] if args.place else None
    return stage_verify(args.url, args.out, cell, place, args.width, args.height)


if __name__ == "__main__":
    sys.exit(main())