#!/usr/bin/env python3
"""What the game sounds like, measured by what it played.

A headless browser has no ears, so this does not assert that sound exists —
it records **what the page actually started**: which buffers decoded, how
often each one was played, and at what gain the two beds are running. The
client counts every play for exactly this (see `crates/westworld-client/src/
audio.rs`).

    python3 tools/proofs/audio.py --url http://localhost:8191 --out docs/proofs/audio

With `--expect-town 0` it is the negative control: the same country with the
town taken away (`--no-town`), where the server publishes no town and the
town's ambience must be silent (D38).
"""

import argparse
import json
import math
import sys
import time
import urllib.request

from playwright.sync_api import sync_playwright

ARGS = [
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--ignore-gpu-blocklist",
    "--enable-webgl",
]

# The families `sound_plan.rs` maps the block table's `sound` field onto.
FAMILY = {
    "stone": "stone",
    "metal": "stone",
    "glass": "stone",
    "wood": "wood",
    "sand": "sand",
    "water": "sand",
    "dirt": "dirt",
    "none": "dirt",
}


def state(page):
    try:
        return page.evaluate("() => window.__westworld.state()")
    except Exception:
        return {"ready": False}


def audio(page):
    return state(page).get("audio") or {}


def played(a, name):
    for entry in a.get("played", []):
        if entry["name"] == name:
            return entry["count"]
    return 0


def played_prefix(a, prefix):
    return sum(e["count"] for e in a.get("played", []) if e["name"].startswith(prefix))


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


def block_table(url):
    with urllib.request.urlopen(f"{url}/blocks.json") as f:
        return json.load(f)


def entities(url):
    with urllib.request.urlopen(f"{url}/entities") as f:
        return json.load(f)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="http://localhost:8191")
    parser.add_argument("--out", required=True)
    parser.add_argument("--expect-town", type=int, default=1)
    parser.add_argument("--report", default=None)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    report = {"url": args.url, "expect_town": args.expect_town}
    failures = []
    table = block_table(args.url)

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        page = browser.new_page(viewport={"width": args.width, "height": args.height})
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))

        def console(m):
            # The proof *asks* for refusals: the mount is asked for again and
            # again while the body walks to the rails, and the browser logs
            # every 400 the server sends as a console error. Those are the
            # measurements, not defects. Anything else is.
            if m.type == "error" and "400" not in m.text:
                errors.append(m.text)

        page.on("console", console)
        page.goto(args.url)
        wait_for(page, "the client to become ready", lambda s: s.get("ready"), 60.0)
        wait_for(page, "the country to finish loading", settled, 60.0)
        wait_for(
            page,
            "every sound to decode",
            lambda s: (s.get("audio") or {}).get("expected", 0) > 0
            and len((s.get("audio") or {}).get("loaded", []))
            == (s.get("audio") or {}).get("expected"),
            60.0,
        )

        a = audio(page)
        report["loaded"] = len(a["loaded"])
        report["expected"] = a["expected"]
        report["sample_rate"] = a["sample_rate"]
        report["context_before_any_key"] = a["state"]
        report["town"] = state(page).get("town")

        # 1 — walking: footsteps, and the family has to be the material under
        # the feet. The proof looks the block up in the server's table rather
        # than trusting the client's word for it.
        before = state(page)
        feet = before["position"]
        under = page.evaluate(
            "([x, y, z]) => window.__westworld.block_at(x, y, z)",
            [math.floor(feet[0]), math.floor(feet[1] - 0.1), math.floor(feet[2])],
        )
        row = next((b for b in table if b["id"] == under), None)
        family = FAMILY.get(row["sound"], "dirt") if row else "dirt"
        report["ground"] = {"block": under, "name": row["name"] if row else None, "family": family}

        page.keyboard.down("KeyW")
        time.sleep(2.5)
        page.keyboard.up("KeyW")
        time.sleep(0.4)
        a = audio(page)
        report["walk"] = {
            "steps": played_prefix(a, "step_"),
            "of_this_family": played_prefix(a, f"step_{family}"),
            "context": a["state"],
        }
        if report["walk"]["steps"] < 2:
            failures.append(f"walking played {report['walk']['steps']} footsteps")
        if report["walk"]["of_this_family"] != report["walk"]["steps"]:
            failures.append(
                f"the footsteps were not all the ground's family {family}: "
                f"{report['walk']}"
            )

        # 2 — break and place: the two sounds the server's answer earns.
        page.evaluate("() => window.__westworld.set_look(0.0, -1.2)")
        time.sleep(0.4)
        page.evaluate("() => window.__westworld.edit_at_crosshair(false)")
        time.sleep(0.8)
        a = audio(page)
        report["break"] = played_prefix(a, "break_")
        if report["break"] < 1:
            failures.append("breaking a block played no break sound")
        # The break sound is made at the block it touched (D65), so it goes
        # through the panner: a headless browser has no ears, so the proof is
        # the record — it was played positionally, and the pan is a real one.
        report["panned_after_break"] = a.get("panned", 0)
        if report["panned_after_break"] < 1:
            failures.append("the break sound was not played through the panner")
        last_pan = a.get("last_pan")
        if last_pan is None or not (-1.0 <= last_pan <= 1.0):
            failures.append(f"the last pan was {last_pan}, outside -1..1")
        page.evaluate("() => window.__westworld.edit_at_crosshair(true)")
        time.sleep(0.8)
        a = audio(page)
        report["place"] = played_prefix(a, "place_")
        if report["place"] < 1:
            failures.append("placing a block played no place sound")

        # 3 — a horse: the whinny on mounting, and hoofbeats while riding.
        # The server decides who may mount by measuring reach against its own
        # position, so the walk has to be toward the horse, not away from it:
        # point the camera at the nearest one, walk with the W a person
        # presses, and let the refusal distance be the guide (horse.py does
        # the same with a fixed yaw; here the horse is whatever is nearest).
        def aim_at_nearest_horse(page):
            # The client's own state names the nearest horse but not where it
            # is; the server's /entities does, and the proof reads the server
            # rather than trusting the client's word for it (D38).
            s = state(page)
            horses = entities(args.url).get("horses") or []
            if not horses:
                return
            px, _, pz = s["position"]
            near = min(
                horses,
                key=lambda h: math.dist((px, pz), (h["position"][0], h["position"][2])),
            )
            hx, hz = near["position"][0], near["position"][2]
            yaw = math.atan2(-(hx - px), -(hz - pz))
            page.evaluate(
                "([y, p]) => window.__westworld.set_look(y, p)", [yaw, 0.0]
            )

        # A country with no town has no hitching rails and therefore no
        # horses (the horse proof's control covers mounting); the horse
        # step only runs where there is a horse to ride.
        if entities(args.url).get("horses"):
            aim_at_nearest_horse(page)
            deadline = time.time() + 15.0
            while time.time() < deadline:
                page.keyboard.down("KeyW")
                time.sleep(1.0)
                page.keyboard.up("KeyW")
                time.sleep(0.3)
                try:
                    page.evaluate("() => window.__westworld.mount_nearest()")
                    wait_for(
                        page,
                        "the server to mount the body",
                        lambda s: s.get("mounted") is not None,
                        10.0,
                    )
                    break
                except AssertionError:
                    aim_at_nearest_horse(page)
            else:
                raise AssertionError(
                    f"could not reach a horse to mount; last refusal: "
                    f"{state(page).get('mount_refusal')}"
                )
        else:
            report["horses"] = "none: a country with no town has no rails to stand at"
        if entities(args.url).get("horses"):
            time.sleep(0.5)
            a = audio(page)
            report["whinny"] = played(a, "whinny")
            if report["whinny"] != 1:
                failures.append(f"mounting played the whinny {report['whinny']} times, not once")
            page.keyboard.down("KeyW")
            time.sleep(2.5)
            page.keyboard.up("KeyW")
            time.sleep(0.4)
            a = audio(page)
            report["hooves"] = played_prefix(a, "hoof_")
            if report["hooves"] < 3:
                failures.append(f"riding played {report['hooves']} hoofbeats")
            page.evaluate("() => window.__westworld.dismount()")
            wait_for(page, "the server to dismount", lambda s: s.get("mounted") is None, 20.0)

        # 4 — the beds. The wind is always there and rises with altitude; the
        # town is there only in a country that has one.
        a = audio(page)
        report["beds"] = a["beds"]
        report["wind_gain"] = None
        report["town_gain"] = None
        if "wind" not in a["beds"] or "town" not in a["beds"]:
            failures.append(f"the beds are not both running: {a['beds']}")
        # The gains are read back from the page's own graph, through the
        # debug export, rather than recomputed here.
        gains = page.evaluate(
            "() => { const s = window.__westworld.state(); return s.audio ? s.audio.bed_gains : null; }"
        )
        report["bed_gains"] = gains
        if gains:
            report["wind_gain"] = gains.get("wind")
            report["town_gain"] = gains.get("town")
        if args.expect_town:
            if report["town"] is None:
                failures.append("the server published no town in a country with one")
            if not gains or not gains.get("town", 0) > 0.05:
                failures.append(f"the town's ambience is silent in the street: {gains}")
        else:
            if report["town"] is not None:
                failures.append(f"a country with no town published one: {report['town']}")
            if gains and gains.get("town", 0) > 0.001:
                failures.append(f"the town's ambience is playing with no town: {gains}")

        # 5 — the UI click, and a sound that nothing in the game triggers yet.
        page.evaluate("() => window.__westworld.ui_click()")
        time.sleep(0.3)
        a = audio(page)
        report["ui_click"] = played(a, "ui_click")
        if report["ui_click"] != 1:
            failures.append(f"the UI click played {report['ui_click']} times, not once")
        gunshot = page.evaluate("() => window.__westworld.play_sound('gunshot')")
        report["gunshot_playable"] = gunshot
        if not gunshot:
            failures.append("the revolver's crack is not playable")

        a = audio(page)
        report["played"] = a["played"]
        report["context"] = a["state"]
        report["volume"] = a["volume"]
        page.screenshot(path=f"{args.out}.png")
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
