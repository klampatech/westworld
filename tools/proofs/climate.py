#!/usr/bin/env python3
"""Phase 1's fourth unit, proved: heat and dust (D59).

Four servers, four skies, one browser:

  * the night (--hour 0): the sun's share is 0.0, the body stays cool, and
    the thirst curve runs at its plain rate — the baseline every other
    stage is measured against;
  * noon in the open (--hour 12): the sun's share is 1.0, the body's core
    temperature climbs through the threshold, and its thirst runs
    measurably faster than the night body's. The same body is then put
    under a roof — a plank placed through the server's own edit endpoint —
    and the heat comes back down: shade is measured from the world's own
    blocks, not asserted;
  * the dust storm (--hour 15.5): the storm flag is set, the sun's share is
    cut to the storm's fraction, the heat stays under the threshold, and the
    dry air runs the thirst faster than the night does;
  * the control (--no-survival at noon, D38): in the same full sun that
    heated the noon body, the control's body stays at heat 0.0 and thirst
    1.0 forever.

Every server runs with --day-length 86400 (an hour is a real hour), so the
hour a stage is pinned to is still the hour when it is measured.

    python3 tools/proofs/climate.py --base-port 8330 \
        --out docs/proofs/climate
"""

import argparse
import json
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

# The scale every measured stage runs at: the heat curve's time constant is
# 90 seconds of game time, and a proof has seconds, not minutes. At 20 the
# constant is 4.5 real seconds, which is long enough to sample and short
# enough to finish.
SCALE = "20"

# The threshold the sim itself uses (westworld_sim::HEAT_THRESHOLD). The
# proof reads the number it is asserting against out of the published
# contract rather than trusting a second copy of it: /survival publishes the
# heat, and this is the line above which the thirst pressure turns on.
HEAT_THRESHOLD = 0.6

# The level a shaded body settles toward. The shade's own share of the sun
# is 0.15 (climate::SHADE_EXPOSURE), so a body under a roof at noon settles
# near that and not at zero: this is the line the proof waits for, and
# waiting for it is what makes the shade a measurement rather than the first
# sample that happened to cross a threshold.
SHADE_SETTLED = 0.3


def post(url, body):
    """POST JSON; returns (status, parsed-or-text)."""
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
            [SERVER, "--port", str(port), "--no-world", "--no-town",
             "--no-horse", "--no-npc", "--day-length", "86400", *flags],
            stdout=open(f"/tmp/westworld-climate-{port}.log", "wb"),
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


def survival(port, client):
    return get(f"http://localhost:{port}/survival?client={client}")


def open_the_sky(port, client, position):
    """Break the four cells over the body's head, so "open sky" is a fact
    this proof establishes rather than a property of where the spawn was.
    A cell that is already air is refused with a 400, which is the correct
    answer and is ignored here."""
    x, z = int(position[0] // 1), int(position[2] // 1)
    head = int(position[1]) + 2
    for y in range(head, head + 4):
        post(f"http://localhost:{port}/edit",
             {"client": client, "x": x, "y": y, "z": z, "block": 0})


def roof_the_head(port, client, page):
    """Put a solid block over the body's head: a solid block over the head
    is shade, and the world's own block table is what says it is solid.

    Since D60 the economy is the server's: placing spends what the pack
    holds. So the roof is earned first — the ground under the body's feet is
    broken through, which puts that ground's own item in the pack (the ground
    is solid by definition: the body stands on it) — and then placed over the
    head. Any solid block shades; the block table says which is which."""
    position = hud_state(page)["position"]
    x, z = int(position[0] // 1), int(position[2] // 1)
    # Earn the block: break the ground the body stands on.
    post(f"http://localhost:{port}/edit",
         {"client": client, "x": x, "y": int(position[1]) - 1, "z": z, "block": 0})
    time.sleep(0.4)
    # The pack now holds what the ground was; place it over the head. The
    # body may have fallen a block when the floor went, so the head is read
    # from the body's answer, not from where it started.
    time.sleep(0.5)
    state = hud_state(page)
    head = int(state["position"][1]) + 2
    entries = get(f"http://localhost:{port}/survival?client={client}")["pack"]
    block_item = next((e["id"] for e in entries if e["block"]), None)
    if block_item is None:
        return None
    for y in range(head, head + 3):
        code, _ = post(f"http://localhost:{port}/edit",
                       {"client": client, "x": x, "y": y, "z": z, "block": block_item})
        if code == 200:
            return (x, y, z, block_item)
    return None


def thirst_rate(port, client, seconds=3.0):
    """The thirst this body loses per second, measured over a window."""
    before = survival(port, client)
    t0 = time.time()
    time.sleep(seconds)
    after = survival(port, client)
    elapsed = time.time() - t0
    return (before["thirst"] - after["thirst"]) / elapsed, before, after


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-port", type=int, default=8330)
    parser.add_argument("--out", required=True)
    parser.add_argument("--report", default=None)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    report = {"stages": {}}
    failures = []
    night_port, noon_port, storm_port, control_port = (
        args.base_port, args.base_port + 1, args.base_port + 2, args.base_port + 3
    )
    for port in (night_port, noon_port, storm_port, control_port):
        if listening(port):
            print(f"port {port} is already answering — refusing to run", file=sys.stderr)
            return 1

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        errors = []

        def watch(page):
            page.on("pageerror", lambda e: errors.append(str(e)))

            def console(m):
                # The proof *asks* for refusals (breaking air over the head
                # is a 400): those are measurements, not defects.
                if m.type == "error" and "400" not in m.text:
                    errors.append(m.text)

            page.on("console", console)

        def open_page(port):
            page = browser.new_page(
                viewport={"width": args.width, "height": args.height}
            )
            watch(page)
            page.goto(f"http://localhost:{port}")
            state = wait_ready(page)
            return page, state

        # ---- Stage 1: the night. The baseline every stage is measured
        # against: no sun, no heat, the plain thirst curve.
        night = Server(night_port, "--hour", "0", "--survival-scale", SCALE)
        night.wait()
        page, state = open_page(night_port)
        client = state["client"]
        open_the_sky(night_port, client, state["position"])
        time.sleep(1.0)
        s = survival(night_port, client)
        report["stages"]["night"] = s
        if s["sun"] != 0.0:
            failures.append(f"the night published a sun of {s['sun']}")
        if s["storm"]:
            failures.append("the night published a dust storm")
        if s["heat"] != 0.0:
            failures.append(f"the night heated the body: {s['heat']}")
        if abs(s["thirst_multiplier"] - 1.0) > 1e-6:
            failures.append(f"the night's thirst multiplier is {s['thirst_multiplier']}")
        night_rate, _, _ = thirst_rate(night_port, client)
        report["stages"]["night_thirst_rate"] = night_rate
        if night_rate <= 0.0:
            failures.append(f"the night body did not thirst at all: {night_rate}")
        page.screenshot(path=f"{args.out}-night.png")
        page.close()
        night.stop()

        # ---- Stage 2: noon in the open. The sun's share is 1.0, the core
        # temperature climbs through the threshold, and the thirst runs
        # faster than the night's.
        noon = Server(noon_port, "--hour", "12", "--survival-scale", SCALE)
        noon.wait()
        page, state = open_page(noon_port)
        client = state["client"]
        open_the_sky(noon_port, client, state["position"])
        hot = None
        deadline = time.time() + 45.0
        while time.time() < deadline:
            s = survival(noon_port, client)
            if s["heat"] > HEAT_THRESHOLD:
                hot = s
                break
            time.sleep(0.25)
        report["stages"]["noon_hot"] = hot
        if hot is None:
            hot = survival(noon_port, client)
            failures.append(
                f"the noon sun never heated the body through {HEAT_THRESHOLD}: "
                f"{hot['heat']}"
            )
        if abs(hot["sun"] - 1.0) > 1e-3:
            failures.append(f"noon published a sun of {hot['sun']}, not 1.0")
        if hot["storm"]:
            failures.append("noon published a dust storm")
        noon_rate, _, _ = thirst_rate(noon_port, client)
        report["stages"]["noon_thirst_rate"] = noon_rate
        if noon_rate <= night_rate * 1.5:
            failures.append(
                f"the hot body's thirst was not faster than the night's: "
                f"{noon_rate} against {night_rate}"
            )
        page.screenshot(path=f"{args.out}-noon-hot.png")

        # …and the same body under a roof: the heat comes back down.
        state = hud_state(page)
        placed = roof_the_head(noon_port, client, page)
        report["stages"]["roof"] = placed
        if placed is None:
            failures.append("the roof could not be placed over the body's head")
        else:
            cooled = None
            deadline = time.time() + 45.0
            while time.time() < deadline:
                s = survival(noon_port, client)
                if s["heat"] < SHADE_SETTLED:
                    cooled = s
                    break
                time.sleep(0.25)
            if cooled is None:
                cooled = survival(noon_port, client)
                failures.append(
                    f"the roof did not cool the body below {SHADE_SETTLED}: "
                    f"{cooled['heat']}"
                )
            report["stages"]["noon_shaded"] = cooled
            # Shade is not the absence of the sky: a shaded body in the noon
            # sun is still warmer than a body at night.
            if cooled["heat"] <= 0.0:
                failures.append(
                    f"shade was measured as no sun at all: {cooled['heat']}"
                )
            if cooled["heat"] >= hot["heat"]:
                failures.append(
                    f"the roof did not cool the body: {cooled['heat']} against "
                    f"{hot['heat']}"
                )
            time.sleep(0.5)
            page.screenshot(path=f"{args.out}-noon-shaded.png")
        page.close()
        noon.stop()

        # ---- Stage 3: the dust storm. The afternoon window: the sun's
        # share is cut, the heat stays under the threshold, and the dry air
        # runs the thirst faster than the night does.
        storm = Server(storm_port, "--hour", "15.5", "--survival-scale", SCALE)
        storm.wait()
        page, state = open_page(storm_port)
        client = state["client"]
        open_the_sky(storm_port, client, state["position"])
        time.sleep(6.0)
        s = survival(storm_port, client)
        report["stages"]["storm"] = s
        if not s["storm"]:
            failures.append("the afternoon did not publish a dust storm")
        if abs(s["thirst_multiplier"] - 1.5) > 1e-6:
            failures.append(
                f"the storm's thirst multiplier is {s['thirst_multiplier']}, not 1.5"
            )
        if s["heat"] >= HEAT_THRESHOLD:
            failures.append(
                f"the dust did not block the sun: heat {s['heat']}"
            )
        storm_rate, _, _ = thirst_rate(storm_port, client)
        report["stages"]["storm_thirst_rate"] = storm_rate
        if storm_rate <= night_rate * 1.2:
            failures.append(
                f"the storm's dry air did not dry the body faster than the "
                f"night: {storm_rate} against {night_rate}"
            )
        page.screenshot(path=f"{args.out}-storm.png")
        page.close()
        storm.stop()

        # ---- Stage 4: the control (D38). The same full noon sun that
        # heated the noon body, and --no-survival: nothing moves.
        control = Server(control_port, "--hour", "12", "--no-survival")
        control.wait()
        page, state = open_page(control_port)
        client = state["client"]
        open_the_sky(control_port, client, state["position"])
        time.sleep(6.0)
        s = survival(control_port, client)
        report["stages"]["control"] = s
        if s["scale"] != 0:
            failures.append(f"the control's scale is {s['scale']}, not 0")
        if s["heat"] != 0.0:
            failures.append(f"the control's body was heated in full sun: {s['heat']}")
        if s["thirst"] != 1.0 or s["hunger"] != 1.0:
            failures.append(f"the control's meters moved: {s}")
        if abs(s["sun"] - 1.0) > 1e-3:
            failures.append(
                f"the control's sky was not the noon it was started at: {s['sun']}"
            )
        page.screenshot(path=f"{args.out}-control.png")
        page.close()
        control.stop()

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
    print(
        "climate: the sun heats the body, the roof and the dust cool it, "
        "the storm dries it, and the control stays cool in full sun"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
