#!/usr/bin/env python3
"""Phase 1's first unit, proved: hunger, thirst and stamina run on the
server's clock, water is drunk where there is water, and neglect kills.

Three servers, three stages, one browser:

  * the control (--no-survival, D38): the stats are full and stay full,
    however the body sprints — the negative control every stage below is
    measured against;
  * the curves (--survival-scale 60): hunger and thirst run down on their
    own; sprinting empties the stamina bar and the gated body walks; a drink
    is refused where there is no water, and answered where the proof places
    a water block through the server's own edit endpoint;
  * the grave (--survival-scale 1000): a body left to itself dies of thirst,
    the death is counted, and the respawn feeds it.

    python3 tools/proofs/survival.py --base-port 8230 \
        --out docs/proofs/survival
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


def post(url, body):
    """POST JSON; returns (status, parsed-or-text).

    The answer is JSON for every endpoint except `/edit`, which answers with
    the changed chunk in the wire format — binary, and not something to parse.
    """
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
             "--no-horse", "--no-npc", *flags],
            stdout=open(f"/tmp/westworld-survival-{port}.log", "wb"),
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


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-port", type=int, default=8230)
    parser.add_argument("--out", required=True)
    parser.add_argument("--report", default=None)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    report = {"stages": {}}
    failures = []
    a_port, b_port, c_port = args.base_port, args.base_port + 1, args.base_port + 2
    for port in (a_port, b_port, c_port):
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

        # ---- Stage 1: the control. --no-survival: the stats are full and
        # stay full, sprinting as hard as the page can ask.
        a = Server(a_port, "--no-survival")
        a.wait()
        control = browser.new_page(viewport={"width": args.width, "height": args.height})
        watch(control)
        control.goto(f"http://localhost:{a_port}")
        wait_ready(control)
        s = hud_state(control)
        report["stages"]["control_before"] = s.get("survival")
        if not s.get("survival"):
            failures.append("the control's page has no survival stats at all")
        else:
            if s["survival"]["scale"] != 0:
                failures.append(f"the control's scale is {s['survival']['scale']}, not 0")
            if s["survival"]["hunger"] != 1.0 or s["survival"]["thirst"] != 1.0:
                failures.append(f"the control started hungry: {s['survival']}")
        control.keyboard.down("ShiftLeft")
        control.keyboard.down("KeyW")
        time.sleep(2.0)
        control.keyboard.up("KeyW")
        control.keyboard.up("ShiftLeft")
        time.sleep(0.5)
        s = hud_state(control)
        report["stages"]["control_after_sprinting"] = s.get("survival")
        if s.get("survival"):
            if s["survival"]["hunger"] != 1.0 or s["survival"]["thirst"] != 1.0:
                failures.append(f"the control's stats moved while sprinting: {s['survival']}")
            if s["survival"]["stamina"] != 1.0:
                failures.append(f"the control's stamina moved: {s['survival']}")
        control.screenshot(path=f"{args.out}-control.png")
        control.close()
        a.stop()

        # ---- Stage 2: the curves. Scale 60: thirst runs a tenth a second,
        # which is measurable in the few seconds a proof has.
        b = Server(b_port, "--survival-scale", "60")
        b.wait()
        page = browser.new_page(viewport={"width": args.width, "height": args.height})
        watch(page)
        page.goto(f"http://localhost:{b_port}")
        wait_ready(page)
        time.sleep(0.5)
        before = hud_state(page).get("survival")
        if not before:
            failures.append("the curves' page has no survival stats")
        else:
            time.sleep(3.0)
            after = hud_state(page).get("survival")
            report["stages"]["curves"] = {"before": before, "after": after}
            if after["thirst"] >= before["thirst"]:
                failures.append(
                    f"thirst did not run down: {before['thirst']} -> {after['thirst']}"
                )
            if after["hunger"] >= before["hunger"]:
                failures.append(
                    f"hunger did not run down: {before['hunger']} -> {after['hunger']}"
                )
            # Sprinting spends the stamina bar at scale 60 in a tenth of a
            # second, the gate holds the body to a walk while it is empty,
            # and resting fills it back — so a body sprinting hard against
            # the gate holds its bar *low*, oscillating between empty and a
            # breath of full. What is asserted is the gate working: the bar
            # stays low for as long as the keys are down, and the control's
            # bar (above) stays full forever.
            page.keyboard.down("ShiftLeft")
            page.keyboard.down("KeyW")
            time.sleep(1.5)
            sprinted = hud_state(page).get("survival")
            page.keyboard.up("KeyW")
            page.keyboard.up("ShiftLeft")
            report["stages"]["after_sprinting"] = sprinted
            if sprinted and sprinted["stamina"] > 0.5:
                failures.append(f"the sprint gate let the bar rise: {sprinted['stamina']}")

            # The drink: refused where there is no water…
            page.keyboard.press("KeyR")
            time.sleep(0.6)
            refusal = hud_state(page).get("drink_refusal")
            report["stages"]["drink_refused"] = refusal
            if not refusal:
                failures.append("the drink was not refused away from water")
            # …and answered where the proof places water through the
            # server's own edit endpoint: the server decides, so the water
            # is a real block in a real chunk before the drink is asked for.
            state = hud_state(page)
            p = state["position"]
            client = state["client"]
            placed = None
            for dy in (0, 1):
                code, body = post(
                    f"http://localhost:{b_port}/edit",
                    {"client": client, "x": int(p[0]), "y": int(p[1]) + dy,
                     "z": int(p[2]) + 1, "block": 15},
                )
                if code == 200:
                    placed = (int(p[0]), int(p[1]) + dy, int(p[2]) + 1)
                    break
            if placed is None:
                failures.append("the water block could not be placed beside the body")
            else:
                thirst_before = hud_state(page)["survival"]["thirst"]
                page.keyboard.press("KeyR")
                # The drink is a request and an answer; wait for the answer
                # rather than sleeping a fixed nap and hoping. The refusal
                # field must clear and the thirst must go up.
                drank = None
                deadline = time.time() + 15.0
                while time.time() < deadline:
                    candidate = hud_state(page)
                    if not candidate.get("drink_refusal") and (
                        candidate.get("survival") or {}).get("thirst", 0) > thirst_before:
                        drank = candidate
                        break
                    # A refusal still on the HUD may be the previous press's
                    # answer, still in flight; press again rather than wait
                    # for an answer that was never asked for.
                    if candidate.get("drink_refusal"):
                        page.keyboard.press("KeyR")
                    time.sleep(0.25)
                if drank is None:
                    drank = hud_state(page)
                report["stages"]["drink"] = {
                    "placed_at": placed,
                    "thirst_before": thirst_before,
                    "thirst_after": (drank.get("survival") or {}).get("thirst"),
                    "refusal": drank.get("drink_refusal"),
                }
                if (drank.get("survival") or {}).get("thirst", 0) <= thirst_before:
                    failures.append(
                        f"drinking did not help: {thirst_before} -> "
                        f"{(drank.get('survival') or {}).get('thirst')}"
                    )
                if drank.get("drink_refusal"):
                    failures.append(
                        f"the drink was refused at water: {drank['drink_refusal']}"
                    )
            # And the refusal path an unknown client takes.
            code, body = post(f"http://localhost:{b_port}/drink", {"client": "nope"})
            report["stages"]["unknown_client_drink"] = {"status": code, "why": body}
            if code != 400:
                failures.append(f"an unknown client's drink answered {code}")
            page.screenshot(path=f"{args.out}-hud.png")
        page.close()
        b.stop()

        # ---- Stage 3: the grave. Scale 100: thirst empties in six seconds
        # and the grace runs out half a second after that. A body left to
        # itself dies, and the death is counted. The scale is 100 and not
        # 1000 on purpose: at 1000 the meters run at a hundred a second and
        # the respawn is unobservable — by the time the proof reads them they
        # have run again, and a measurement that cannot be made is not one.
        c = Server(c_port, "--survival-scale", "100")
        c.wait()
        code, joined = post(f"http://localhost:{c_port}/join", {})
        if code != 200:
            failures.append(f"the grave's server refused the join: {code}")
        else:
            client = joined["client"]
            deaths = 0
            respawn = None
            deadline = time.time() + 15.0
            while time.time() < deadline:
                s = get(f"http://localhost:{c_port}/survival?client={client}")
                if s["deaths"] >= 1:
                    deaths = s["deaths"]
                    respawn = s
                    break
                time.sleep(0.05)
            report["stages"]["grave"] = {"deaths": deaths, "respawn": respawn}
            if deaths < 1:
                failures.append("the body never died of neglect at scale 100")
            elif respawn["hunger"] < 0.9 or respawn["thirst"] < 0.9:
                # The death was counted a moment ago; the meters were fed at
                # the respawn and have run a few hundredths since. What is
                # asserted is that the respawn fed the body — not that the
                # clock stopped at the instant of death.
                failures.append(f"the respawn did not feed the body: {respawn}")
        c.stop()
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
    print("survival: the meters run, the water answers, and neglect kills")
    return 0


if __name__ == "__main__":
    sys.exit(main())
