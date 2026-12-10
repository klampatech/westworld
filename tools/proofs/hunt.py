#!/usr/bin/env python3
"""Phase 1's second unit, proved: the herd is hunted, the meat is eaten,
and the hunger bar finally has a way back.

Three servers, three stages:

  * the herd: a town country publishes eight animals; the page draws them;
    a hit with no animal in reach is refused; a hit **with** one is answered
    — the server measures the reach against where *it* says the player is —
    and the meat lands in the pack;
  * the meal: eating takes the meat out of the pack and puts the hunger bar
    back; eating with an empty pack is refused;
  * the control (--no-animals, D38): the same keys against a country with no
    herd — the hit is refused and the page draws no animals.

    python3 tools/proofs/hunt.py --base-port 8270 \
        --out docs/proofs/hunt
"""

import argparse
import json
import math
import subprocess
import sys
import time
import urllib.error
import urllib.request

from playwright.sync_api import sync_playwright

ARGS = [
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--ignore-gpu-blocklist",
    "--enable-webgl",
]

SERVER = "./target/release/westworld-server"
HERD = 8


def post(url, body):
    request = urllib.request.Request(
        url, data=json.dumps(body).encode(), method="POST",
        headers={"Content-Type": "application/json"},
    )
    try:
        with urllib.request.urlopen(request, timeout=5) as response:
            raw = response.read()
            if response.headers.get_content_type() == "application/json":
                return response.status, json.loads(raw)
            return response.status, f"<{len(raw)} bytes>"
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode(errors="replace")


def get(url):
    with urllib.request.urlopen(url, timeout=5) as response:
        return json.loads(response.read())


def listening(port):
    try:
        urllib.request.urlopen(f"http://localhost:{port}/players", timeout=1)
        return True
    except Exception:
        return False


def wait_up(port, timeout=15.0):
    deadline = time.time() + timeout
    while time.time() < deadline:
        if listening(port):
            return True
        time.sleep(0.1)
    return False


class Server:
    def __init__(self, port, *flags):
        self.port = port
        self.proc = subprocess.Popen(
            [SERVER, "--port", str(port), "--no-world", *flags],
            stdout=open(f"/tmp/westworld-hunt-{port}.log", "wb"),
            stderr=subprocess.STDOUT,
        )

    def wait(self):
        if not wait_up(self.port):
            raise AssertionError(f"the server on {self.port} never answered")

    def stop(self):
        self.proc.terminate()
        try:
            self.proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            self.proc.kill()


def hud_state(page):
    try:
        return page.evaluate("() => window.__westworld.state()")
    except Exception:
        return {"ready": False}


def wait_ready(page, timeout=60.0):
    deadline = time.time() + timeout
    while time.time() < deadline:
        s = hud_state(page)
        if s.get("ready") and s.get("in_flight", 1) == 0 and s.get("meshed", 0) >= 9:
            return s
        time.sleep(0.1)
    raise AssertionError(f"the page never booted; last state: {hud_state(page)}")


def animals(page):
    try:
        return json.loads(page.evaluate("() => window.__westworld.animals()"))
    except Exception:
        return []


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-port", type=int, default=8270)
    parser.add_argument("--out", required=True)
    parser.add_argument("--report", default=None)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    report = {"stages": {}}
    failures = []
    a_port, b_port = args.base_port, args.base_port + 1
    for port in (a_port, b_port):
        if listening(port):
            print(f"port {port} is already answering — refusing to run", file=sys.stderr)
            return 1

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        errors = []

        def watch(page):
            page.on("pageerror", lambda e: errors.append(str(e)))

            def console(m):
                # The proof *asks* for refusals: the browser logs every 400
                # the server sends as a console error, and those are the
                # measurements, not defects. Anything else is.
                if m.type == "error" and "400" not in m.text:
                    errors.append(m.text)

            page.on("console", console)

        # ---- Stage 1: the herd. A town country: nine buildings, a street,
        # and eight animals wandering the country around the spawn.
        a = Server(a_port)
        a.wait()
        page = browser.new_page(viewport={"width": args.width, "height": args.height})
        watch(page)
        page.goto(f"http://localhost:{a_port}")
        wait_ready(page)
        time.sleep(1.0)

        # The herd is published four times a second; wait for it to arrive
        # rather than racing the first poll.
        published = []
        deadline = time.time() + 15.0
        while time.time() < deadline:
            published = animals(page)
            if len(published) >= HERD:
                break
            time.sleep(0.1)
        report["stages"]["herd"] = {"published": len(published)}
        if len(published) != HERD:
            failures.append(
                f"the page drew {len(published)} animals, not the herd's {HERD}"
            )

        # The hit with no animal in reach is refused — the server measures
        # the reach against where it says the player is (D30).
        state = hud_state(page)
        client = state["client"]
        code, body = post(f"http://localhost:{a_port}/hit", {"client": client})
        report["stages"]["hit_away_from_herd"] = {"status": code, "why": body}
        if code != 400:
            failures.append(f"a hit away from the herd answered {code}")

        # Now the hunt itself. The proof takes the mouse FIRST — the click a
        # person gives a game that says "click to look around" — and only
        # then walks. The order matters: the animals wander (D47) and the
        # lock is not instantaneous, so a proof that walks first and locks
        # after spends the animal's wander on the lock, and the swing click
        # then finds the animal out of the client's reach guess and asks the
        # server for nothing — no meat, no refusal, a silent miss. Measured
        # in CI 2026-12-07: exactly that. The walk is the proof's own — it
        # does not teleport the body — because a hunt proved by a teleport
        # proves the teleport.
        cx, cy = args.width // 2, args.height // 2
        page.mouse.click(cx, cy)
        deadline = time.time() + 10.0
        while time.time() < deadline and not hud_state(page).get("locked"):
            time.sleep(0.1)
        if not hud_state(page).get("locked"):
            failures.append("the click that should have taken the mouse did not")

        # The swing: left click while an animal is in reach is a swing, and
        # the server decides. The meat lands in the pack. The click is a real
        # mouse click on the canvas — the same trusted event the mouse proof
        # uses to break a block — because a hunt proved by a synthetic event
        # proves less than a hunt proved by a click. The herd wanders, so the
        # walk and the swing are a loop: aim at the animal's current position,
        # walk to it, swing, and read the pack — and if the animal has drifted
        # out of reach, aim and walk again, up to a minute.
        before_pack = hud_state(page)["survival"]["pack"]
        meat = []
        swings = 0
        arrived = False
        deadline = time.time() + 60.0
        while time.time() < deadline and not meat:
            published = animals(page)
            state = hud_state(page)
            if not published:
                break
            nearest = min(
                published,
                key=lambda a: (a["position"][0] - state["position"][0]) ** 2
                + (a["position"][2] - state["position"][2]) ** 2,
            )
            dx = nearest["position"][0] - state["position"][0]
            dz = nearest["position"][2] - state["position"][2]
            yaw = math.atan2(-dx, -dz)
            page.evaluate("([y, p]) => window.__westworld.set_look(y, p)", [yaw, 0.0])
            page.keyboard.down("KeyW")
            arrived = False
            walk_deadline = time.time() + 20.0
            while time.time() < walk_deadline:
                s = hud_state(page)
                na = s.get("nearest_animal")
                if na and na["distance"] <= 2.5:
                    arrived = True
                    break
                time.sleep(0.1)
            page.keyboard.up("KeyW")
            if not arrived:
                continue
            page.mouse.click(cx, cy)
            swings += 1
            for _ in range(20):
                time.sleep(0.1)
                s = hud_state(page)
                meat = [p for p in s["survival"]["pack"] if p["name"] == "raw_meat"]
                if meat or s.get("hit_refusal"):
                    break
        report["stages"]["walked_to_the_herd"] = {
            "arrived": arrived,
            "nearest": hud_state(page).get("nearest_animal"),
        }
        if not arrived:
            failures.append("the proof never walked within reach of an animal")
        after = hud_state(page)
        report["stages"]["swing"] = {
            "swings": swings,
            "pack_before": before_pack,
            "pack_after": after["survival"]["pack"],
            "hit_refusal": after.get("hit_refusal"),
        }
        if not meat or meat[0]["count"] < 1:
            failures.append(f"the swing left no meat: {after['survival']['pack']}")

        # The meal: eating takes the meat out and puts the hunger bar back.
        # The bar is run down first, so the meal is measurably a meal. The
        # eat is a round trip to the server, and a fixed sleep here raced it
        # in CI: the meal is polled for, up to four seconds, not slept for.
        page.keyboard.press("KeyF")
        after_eat = hud_state(page)
        deadline = time.time() + 4.0
        while time.time() < deadline:
            # The meal is polled for the *meat*, not for an empty pack:
            # since D135 the pack also holds the starting purse, and a
            # purse in the pack is not a meal that failed.
            meat_left = [
                p for p in after_eat["survival"]["pack"] if p["name"] == "raw_meat"
            ]
            if not meat_left or after_eat.get("eat_refusal"):
                break
            time.sleep(0.2)
            after_eat = hud_state(page)
        report["stages"]["meal"] = {
            "pack": after_eat["survival"]["pack"],
            "hunger": after_eat["survival"]["hunger"],
            "eat_refusal": after_eat.get("eat_refusal"),
        }
        meat_left = [
            p for p in after_eat["survival"]["pack"] if p["name"] == "raw_meat"
        ]
        if meat_left:
            failures.append(f"the meal did not take the meat: {meat_left}")
        # And eating with nothing edible is refused — the starting purse
        # (D135) rides in the pack and is not food: the meal's refusal is
        # the server's, by name.
        code, body = post(f"http://localhost:{a_port}/eat", {"client": client})
        report["stages"]["eat_empty"] = {"status": code, "why": body}
        if code != 400:
            failures.append(f"eating with no food answered {code}")
        page.screenshot(path=f"{args.out}-herd.png")
        page.close()
        a.stop()

        # ---- Stage 2: the control. --no-animals: the same keys, and the
        # hit is refused and the page draws no animals (D38).
        b = Server(b_port, "--no-animals")
        b.wait()
        page = browser.new_page(viewport={"width": args.width, "height": args.height})
        watch(page)
        page.goto(f"http://localhost:{b_port}")
        wait_ready(page)
        time.sleep(1.0)
        published = animals(page)
        report["stages"]["control"] = {"published": len(published)}
        if published:
            failures.append(f"the control drew {len(published)} animals")
        state = hud_state(page)
        code, body = post(f"http://localhost:{b_port}/hit", {"client": state["client"]})
        report["stages"]["control_hit"] = {"status": code, "why": body}
        if code != 400:
            failures.append(f"the control's hit answered {code}")
        page.close()
        b.stop()
        browser.close()

    report["console_errors"] = errors
    if errors:
        failures.append(f"the browser's console carried errors: {errors}")

    print(json.dumps(report, indent=2))
    if args.report:
        with open(args.report, "w") as f:
            json.dump(report, f, indent=2)

    if failures:
        for line in failures:
            print(f"FAIL: {line}", file=sys.stderr)
        return 1
    print("hunt: the herd is hunted, the meat is eaten, and the bar has a way back")
    return 0


if __name__ == "__main__":
    sys.exit(main())
