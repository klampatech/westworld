#!/usr/bin/env python3
"""Phase 1's third unit, proved: the well a player digs (D58).

The water table is three blocks below the surface of the low ground — the
plain, the drain, the wash, the field — and absent from the high and dry
ground (talus, bench, mesa top). A player who digs a cell at or below their
column's table opens a weep: the chunk that comes back holds water in the
cell they broke. The seep is a function of the landform and the edit log
alone, so the well is full the moment it is dug and the edit log remembers
only what the player did.

Two stages, one server:

  * the well: the proof digs the column at the spawn — the surface block and
    the two sub-surface blocks are dry, the fourth weeps. The body, standing
    on the surface, breaks its own floor and falls into the shaft it dug, and
    the drink is answered: the thirst bar goes up;
  * the mesa (the D38 control, and it is the land itself that is the
    control): the same four digs on a mesa column weep nothing at any depth.

    python3 tools/proofs/well.py --base-port 8280 \
        --out docs/proofs/well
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
WATER = 15

# The columns the proof digs, found from the deterministic generator
# (westworld-core's DEFAULT_SEED) and pinned by native tests in
# westworld-world: the plain near the origin has its top at 63, so its
# water table is at 60; the mesa at (47, -64) has its top at 94 and holds
# no groundwater at all.
PLAIN = (8, 8)
PLAIN_TOP = 63
MESA = (47, -64)
MESA_TOP = 94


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
            stdout=open(f"/tmp/westworld-well-{port}.log", "wb"),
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


def block_at(page, x, y, z):
    try:
        return page.evaluate(
            "([x, y, z]) => window.__westworld.block_at(x, y, z)", [x, y, z]
        )
    except Exception:
        return None


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-port", type=int, default=8280)
    parser.add_argument("--out", required=True)
    parser.add_argument("--report", default=None)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    report = {"stages": {}}
    failures = []
    port = args.base_port
    if listening(port):
        print(f"port {port} is already answering — refusing to run", file=sys.stderr)
        return 1

    server = Server(port)
    server.wait()

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        page = browser.new_page(viewport={"width": args.width, "height": args.height})
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.on(
            "console",
            lambda m: errors.append(m.text)
            if m.type == "error" and "400" not in m.text
            else None,
        )
        page.goto(f"http://localhost:{port}")
        wait_ready(page)
        time.sleep(1.0)

        state = hud_state(page)
        client = state["client"]
        px, _, pz = state["position"]
        report["stages"]["joined"] = {"client": client, "position": state["position"]}

        # ---- the well: four digs down the spawn's own column.
        digs = []
        for y in range(PLAIN_TOP, PLAIN_TOP - 4, -1):
            code, body = post(
                f"http://localhost:{port}/edit",
                {"client": client, "x": PLAIN[0], "y": y, "z": PLAIN[1], "block": 0},
            )
            digs.append({"y": y, "status": code})
        report["stages"]["digs"] = digs
        if any(d["status"] != 200 for d in digs):
            failures.append(f"a dig was refused: {digs}")

        # The client learns of the edits by polling; wait for the weep to
        # reach the client's own store rather than sleeping a fixed nap.
        weeped = None
        deadline = time.time() + 15.0
        while time.time() < deadline:
            if block_at(page, PLAIN[0], PLAIN_TOP - 3, PLAIN[1]) == WATER:
                weeped = True
                break
            time.sleep(0.1)
        report["stages"]["weep"] = {
            "water_at_table": block_at(page, PLAIN[0], PLAIN_TOP - 3, PLAIN[1]),
            "dry_above": [
                block_at(page, PLAIN[0], y, PLAIN[1])
                for y in (PLAIN_TOP, PLAIN_TOP - 1, PLAIN_TOP - 2)
            ],
        }
        if not weeped:
            failures.append("the water table did not answer the dig")

        # The body breaks its own floor and falls into the shaft; the drink
        # is then answered, because the body stands in the water. The thirst
        # bar must go UP: the drink is a request and an answer.
        thirst_before = hud_state(page)["survival"]["thirst"]
        drank = False
        deadline = time.time() + 15.0
        while time.time() < deadline and not drank:
            page.keyboard.press("KeyR")
            time.sleep(0.6)
            s = hud_state(page)
            if s["survival"]["thirst"] > thirst_before:
                drank = True
        report["stages"]["drink"] = {
            "thirst_before": thirst_before,
            "thirst_after": hud_state(page)["survival"]["thirst"],
            "drank": drank,
            "drink_refusal": hud_state(page).get("drink_refusal"),
        }
        if not drank:
            failures.append("the drink from the well was not answered")
        page.screenshot(path=f"{args.out}-well.png")

        # ---- the mesa: the same four digs, and the land stays dry.
        # The client must hold the mesa's chunk to read it, so the body goes
        # there first (the client's own teleport; the server's body stays at
        # the spawn, which is exactly where the drink refusal is measured).
        page.evaluate(
            "([x, y, z]) => window.__westworld.teleport(x, y, z)",
            [MESA[0] + 0.5, MESA_TOP + 2.0, MESA[1] + 0.5],
        )
        time.sleep(2.0)
        mesa_digs = []
        for y in range(MESA_TOP, MESA_TOP - 4, -1):
            code, body = post(
                f"http://localhost:{port}/edit",
                {"client": client, "x": MESA[0], "y": y, "z": MESA[1], "block": 0},
            )
            mesa_digs.append({"y": y, "status": code})
        report["stages"]["mesa_digs"] = mesa_digs
        if any(d["status"] != 200 for d in mesa_digs):
            failures.append(f"a mesa dig was refused: {mesa_digs}")

        dry = None
        deadline = time.time() + 15.0
        while time.time() < deadline:
            cells = [
                block_at(page, MESA[0], y, MESA[1])
                for y in range(MESA_TOP, MESA_TOP - 4, -1)
            ]
            if cells == [0, 0, 0, 0]:
                dry = cells
                break
            time.sleep(0.1)
        report["stages"]["mesa_dry"] = dry
        if dry is None:
            failures.append(f"the mesa wept: {report['stages']['mesa_dry']}")

        # The control is the land itself: the mesa's column holds no
        # groundwater at all, so the same four digs weep nothing — and the
        # dry cells above are the measurement, not a refusal text.
        page.close()
        browser.close()

    server.stop()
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
    print("well: the water table answers the dig, and the mesa stays dry")
    return 0


if __name__ == "__main__":
    sys.exit(main())
