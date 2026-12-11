#!/usr/bin/env python3
"""Roadmap F6, proved: the saloon's swinging doors — D112's mechanism in
the town's instance, two clients and a body that walks.

The acceptance sentence D112 specced, played in a browser:

  * the doors exist where the town says they are: two leaves on the
    saloon's jambs, published by the server at the hinge's position with
    the server's own angle (the read-back);
  * **pushed, not clicked**: a body walks through the doorway on held W —
    no click, no script on the door — and the leaves swing toward the room;
  * **both ways**: the same body turns and walks back out, and the leaves
    swing toward the street — the sign of the angle is the server's;
  * the spring carries them home: with the body away, the leaves settle at
    zero and stay there;
  * the squeak tracks the flap: the watching client's own audio record
    holds `door_squeak` — a headless browser has no ears, so the panner's
    count is the proof (D65's rule, applied to a hinge);
  * the negative control (D38): a country with no town publishes no doors;
  * the capture held the world: `?edit=0` throughout, and the console
    stayed clean.

A note on the two clients, learned the hard way. The eye is a browser: the
watcher page renders the room, the door and the walking body, and its own
audio record is the ear. The hand is an HTTP client driving `/input` at
the game's own sixty-batches-a-second rate: the server's body moves one
tick's worth of motion per batch it consumes, and a headless browser's
frame rate feeds its body only ~18 irregular batches a second — the
server's side of a browser walker stalls in the doorway, and a stalled
body in the doorway holds the leaf ajar on its own side (the mechanism
working as specced) instead of flapping it. The HTTP walker is a client
in every way the server cares about — it joins, it has an id, it sends
real input, and the server cannot tell it from a browser — and the server's
body is the one the doors answer. The trace below records the server's own
view every quarter second so the picture and the numbers are the same fact.

    python3 tools/proofs/saloon.py --base-port 8410 \
        --out docs/proofs/d142-doors
"""

import argparse
import itertools
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request

from playwright.sync_api import sync_playwright

ARGS = [
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--ignore-gpu-blocklist",
    "--enable-webgl",
]

SERVER = "./target/release/westworld-server"

# The boardwalk in front of the saloon's door: the door plane is at x 24.5,
# the boardwalk runs x 28..31, and the walker spawns a few blocks east of
# the jamb with the door straight ahead at yaw +π/2 (which looks down -x).
DEFAULT_SPAWN = "29,24"
# The watcher's camera: inside the room, south-east of the table, looking
# north-west at the door. The body stays on the boardwalk — reconcile is off
# for the camera only, and the body is five blocks out of the leaves' reach.
WATCH_CAMERA = (22.8, 64.0, 27.0)
WATCH_YAW = -0.72
# The bar shot's camera, for the picture that carries the interior kit.
BAR_YAW = 0.69
BAR_PITCH = -0.05
# The walk lengths, seconds of input: at the server's own 3.4 blocks a
# second, five blocks carry the body from the boardwalk to the middle of
# the room, and the same back out again.
WALK_IN_SECONDS = 2.3
WALK_OUT_SECONDS = 2.7


def get(url):
    with urllib.request.urlopen(url, timeout=5) as response:
        return json.loads(response.read())


def post(url, body):
    request = urllib.request.Request(
        url, data=json.dumps(body).encode(), method="POST",
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(request, timeout=5) as response:
        return json.loads(response.read())


def port_free(port):
    """True when nothing is listening on the port (board.py's bind probe)."""
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as probe:
        probe.settimeout(0.5)
        return probe.connect_ex(("127.0.0.1", port)) != 0


def wait_up(port, timeout=15.0):
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            urllib.request.urlopen(f"http://localhost:{port}/players", timeout=1)
            return True
        except Exception:
            time.sleep(0.1)
    return False


class Server:
    def __init__(self, port, root, spawn, *flags):
        if not port_free(port):
            raise SystemExit(
                f"port {port} is already in use — refusing to test a "
                f"stranger's server; pass a different --base-port"
            )
        self.port = port
        self.proc = subprocess.Popen(
            [SERVER, "--port", str(port), "--root", str(root),
             "--spawn", spawn, "--hour", "11", "--day-length", "86400",
             *flags],
            stdout=open(f"/tmp/westworld-saloon-{port}.log", "wb"),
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


def doors_of(port):
    """The server's own door record, read straight off /entities."""
    answer = get(f"http://localhost:{port}/entities")
    return answer.get("doors", [])


def server_view_of(port, watcher_client, walker_client):
    """The server's own view: the door angle and the walker's server-side
    position — the two facts the proof measures, read off the server's
    answers and nothing else."""
    answer = get(f"http://localhost:{port}/entities")
    doors = answer.get("doors", [])
    players = get(f"http://localhost:{port}/players?client={watcher_client}")
    walker = [p for p in players.get("players", []) if p.get("client") == walker_client]
    return {
        "angle": round(doors[0]["angle"], 3) if doors else None,
        "walker": [round(v, 2) for v in walker[0]["position"]] if walker else None,
    }


def walk(port, client, yaw, seconds, stop):
    """The walker's hand: `/input` at the game's own rate — one batch per
    consumption, sixty a second — until the walk's seconds are up. The
    server cannot tell this hand from a browser's; the body is the same
    body, and the doors answer the body."""
    seqs = itertools.count(1)
    t0 = time.time()
    while time.time() - t0 < seconds and not stop.is_set():
        try:
            post(
                f"http://localhost:{port}/input",
                {
                    "client": client,
                    "inputs": [
                        {
                            "seq": next(seqs),
                            "yaw": yaw,
                            "forward": 1.0,
                            "strafe": 0.0,
                            "jump": False,
                            "sprint": False,
                        }
                    ],
                },
            )
        except Exception:
            break


def run(args, report, failures):
    root = tempfile.mkdtemp(prefix="westworld-saloon-")
    repo = os.path.abspath(".")
    os.symlink(os.path.join(repo, "assets"), os.path.join(root, "assets"))
    os.symlink(os.path.join(repo, "target"), os.path.join(root, "target"))
    report["root"] = root

    port = args.base_port
    server = Server(port, root, args.spawn)
    servers = [server]
    try:
        server.wait()

        # The GLB route serves the leaf, and the town publishes its doors.
        with urllib.request.urlopen(
            f"http://localhost:{port}/models/saloon-door/saloon-door-rigged.glb",
            timeout=5,
        ) as response:
            glb = response.read()
        report["door_glb"] = {"status": response.status, "bytes": len(glb)}
        if len(glb) < 1000:
            failures.append("the saloon door GLB did not serve")
        initial = doors_of(port)
        report["doors_at_rest"] = initial
        if len(initial) != 2:
            failures.append(
                f"the town published {len(initial)} door leaves, not two"
            )
        if any(d["angle"] != 0.0 for d in initial):
            failures.append("the doors do not start closed")

        with sync_playwright() as p:
            browser = p.chromium.launch(args=ARGS)
            console: list[str] = []

            def watch(page):
                page.on(
                    "console",
                    lambda m: console.append(m.text)
                    if m.type == "error" and "400" not in m.text
                    else None,
                )

            # ---- the watcher: inside the room, camera on the door. The body
            # stays on the boardwalk, out of the leaves' reach.
            watcher = browser.new_page(
                viewport={"width": args.width, "height": args.height}
            )
            watch(watcher)
            watcher.goto(f"http://localhost:{port}/?edit=0&reconcile=0")
            wait_ready(watcher)
            watcher.click("#play")
            time.sleep(0.3)
            watcher.evaluate(
                "() => window.__westworld.teleport(%f, %f, %f)" % WATCH_CAMERA
            )
            watcher.evaluate(
                "([y, pt]) => window.__westworld.set_look(y, pt)",
                [WATCH_YAW, 0.0],
            )
            time.sleep(0.8)
            watcher.evaluate(
                "([y, pt]) => window.__westworld.set_look(y, pt)",
                [WATCH_YAW, 0.0],
            )
            time.sleep(0.4)
            watcher.screenshot(path=f"{args.out}-00-closed.png")
            report["watcher_eye"] = watcher.evaluate("() => window.__westworld.eye()")
            watcher_client = hud_state(watcher)["client"]

            # ---- the walker joins as its own client: the two-client proof
            # D112 asked for, the second client's hand on the input.
            joined = post(f"http://localhost:{port}/join", {})
            walker_client = joined["client"]
            report["walker_spawn"] = joined["position"]

            # ---- pushed, not clicked: the walk in. The hand walks at the
            # game's own rate while the eye watches the server's record and
            # photographs the flap.
            trace: list = []
            stop_in = threading.Event()
            hand = threading.Thread(
                target=walk, args=(port, walker_client, 1.5708, WALK_IN_SECONDS, stop_in)
            )
            hand.start()
            t0 = time.time()
            peak_in = 0.0
            last_trace = 0.0
            while time.time() - t0 < WALK_IN_SECONDS + 1.5:
                time.sleep(0.05)
                now = time.time() - t0
                if now - last_trace > 0.25:
                    last_trace = now
                    view = server_view_of(port, watcher_client, walker_client)
                    view["t"] = round(now, 2)
                    trace.append(view)
                angle = doors_of(port)[0]["angle"]
                if angle > peak_in:
                    peak_in = angle
                if angle > 0.5 and not report.get("swing_in_shot"):
                    watcher.screenshot(path=f"{args.out}-01-swing-in.png")
                    report["swing_in_shot"] = True
                    report["swing_in_angle"] = round(angle, 3)
            stop_in.set()
            hand.join(timeout=5)
            report["walk_in_trace"] = trace
            report["swing_in_peak"] = round(peak_in, 3)
            if peak_in <= 0.5:
                failures.append(
                    f"a body walking in only swung the leaves {peak_in:.2} rad"
                )

            # ---- the spring carries them home: the body is through and the
            # hand is still, and the leaves settle at zero.
            time.sleep(2.5)
            settled = doors_of(port)
            report["settled_after_walk_in"] = settled
            if any(abs(d["angle"]) > 0.05 for d in settled):
                failures.append(
                    f"the leaves did not settle: {[d['angle'] for d in settled]}"
                )
            watcher.screenshot(path=f"{args.out}-02-settled.png")

            # ---- both ways: the body turns and walks back out, and the
            # leaves swing toward the street — the other sign.
            trace_out: list = []
            stop_out = threading.Event()
            hand = threading.Thread(
                target=walk, args=(port, walker_client, -1.5708, WALK_OUT_SECONDS, stop_out)
            )
            hand.start()
            t0 = time.time()
            peak_out = 0.0
            last_trace = 0.0
            while time.time() - t0 < WALK_OUT_SECONDS + 1.5:
                time.sleep(0.05)
                now = time.time() - t0
                if now - last_trace > 0.25:
                    last_trace = now
                    view = server_view_of(port, watcher_client, walker_client)
                    view["t"] = round(now, 2)
                    trace_out.append(view)
                angle = doors_of(port)[0]["angle"]
                if angle < peak_out:
                    peak_out = angle
                if angle < -0.5 and not report.get("swing_out_shot"):
                    watcher.screenshot(path=f"{args.out}-03-swing-out.png")
                    report["swing_out_shot"] = True
                    report["swing_out_angle"] = round(angle, 3)
            stop_out.set()
            hand.join(timeout=5)
            report["walk_out_trace"] = trace_out
            report["swing_out_peak"] = round(peak_out, 3)
            if peak_out >= -0.5:
                failures.append(
                    f"the leaves swung {peak_out:.2} rad on the way out — "
                    f"they did not swing the other way"
                )
            time.sleep(2.0)
            report["settled_after_walk_out"] = doors_of(port)

            # ---- the squeak: the watcher's own ear record holds the hinge's
            # complaint. A headless browser has no ears; the panner's count is
            # the proof (D65's rule).
            stats = hud_state(watcher).get("audio") or {}
            played = {e["name"]: e["count"] for e in stats.get("played", [])}
            report["watcher_audio_played"] = played
            if played.get("door_squeak", 0) < 1:
                failures.append(
                    "the watcher never heard the hinge squeak: "
                    f"{played.get('door_squeak', 0)} squeaks"
                )

            # ---- the bar shot: the room the doors open into, for the
            # picture that carries the interior kit.
            watcher.evaluate(
                "([y, pt]) => window.__westworld.set_look(y, pt)",
                [BAR_YAW, BAR_PITCH],
            )
            watcher.evaluate(
                "() => window.__westworld.teleport(22.5, 64.0, 26.5)"
            )
            time.sleep(0.8)
            watcher.evaluate(
                "([y, pt]) => window.__westworld.set_look(y, pt)",
                [BAR_YAW, BAR_PITCH],
            )
            time.sleep(0.4)
            watcher.screenshot(path=f"{args.out}-04-bar.png")
            watcher.close()
            browser.close()

        # ---- the negative control (D38): no town, no doors.
        bare = Server(port + 1, root, args.spawn, "--no-world", "--no-town")
        servers.append(bare)
        bare.wait()
        report["no_town_doors"] = doors_of(bare.port)
        if report["no_town_doors"]:
            failures.append("a country with no town published doors")
        bare.stop()

        report["console_errors"] = console
        if console:
            failures.append(f"console errors: {console[:3]}")
    finally:
        for s in servers:
            try:
                s.stop()
            except Exception:
                pass
        shutil.rmtree(root, ignore_errors=True)
    return 0


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-port", type=int, default=8410)
    parser.add_argument("--out", default="docs/proofs/d142-doors")
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    parser.add_argument("--spawn", default=DEFAULT_SPAWN)
    args = parser.parse_args()

    port = args.base_port
    if not port_free(port):
        print(f"something already answers on {port}", file=sys.stderr)
        return 1

    report: dict = {"stage": "saloon-doors", "port": port, "spawn": args.spawn}
    failures: list[str] = []
    rc = None
    try:
        rc = run(args, report, failures)
    except Exception as exc:
        failures.append(f"the proof crashed: {exc!r}")
        rc = 1

    report["failures"] = failures
    text = json.dumps(report, indent=2)
    if failures:
        print(text, file=sys.stderr)
        for f in failures:
            print("FAIL: " + f, file=sys.stderr)
        return 1
    print(text)
    print(
        "OK: the doors swing on a walking body, both ways, and the spring "
        "carries them home"
    )
    return rc


if __name__ == "__main__":
    sys.exit(main())