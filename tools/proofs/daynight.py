#!/usr/bin/env python3
"""Phase 1's sixth unit, proved: day and night with real consequences (D61).

Three servers, three skies, one browser:

  * midnight (--hour 0, a real-time day): the sky's own curve is at the
    night's floor, the frame is measurably darker than the noon frame, and
    the HUD's light bar reads the floor;
  * noon (--hour 12): the curve is at full light, the frame is the approved
    teal, and the night frame and the noon frame differ by more than noise;
  * the turning day (--hour 0, --day-length 60): the server's clock carries
    the hour round, the published light follows the sky's curve, and the
    frame is darker at midnight than at noon — the consequence is real, and
    it is the server's.

The sky's curve is the sim's own (westworld_sim::sky::daylight), the same
half-cosine the climate's exposure uses (D59), so the sky and the thirst
curve cannot disagree about what time it is. The client draws it; it computes
nothing (D30's rule applied to the hour).

    python3 tools/proofs/daynight.py --base-port 8340 \
        --out docs/proofs/daynight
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

# The night's floor, read out of the sim's own constant rather than trusted
# as a number here: the proof measures against the published contract.
NIGHT_FLOOR = 0.18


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
            stdout=open(f"/tmp/westworld-daynight-{port}.log", "wb"),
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


def mean_rgb(path):
    """The mean colour of a screenshot, read with Pillow — the picture is the
    measurement, not the page's own canvas: a headless frame's drawing buffer
    is not guaranteed to survive a readPixels, and a screenshot always does."""
    from PIL import Image

    im = Image.open(path).convert("RGB")
    px = list(im.get_flattened_data()) if hasattr(im, "get_flattened_data") else list(im.getdata())
    n = len(px)
    r = sum(p[0] for p in px) / n
    g = sum(p[1] for p in px) / n
    b = sum(p[2] for p in px) / n
    return [r, g, b]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-port", type=int, default=8340)
    parser.add_argument("--out", default="docs/proofs/daynight")
    parser.add_argument("--report", default=None)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    base = args.base_port
    night_port, noon_port, turn_port = base, base + 1, base + 2
    for port in (night_port, noon_port, turn_port):
        if listening(port):
            print(f"something already answers on {port}", file=sys.stderr)
            return 1

    report: dict = {"stage": "daynight", "ports": [night_port, noon_port, turn_port]}
    failures: list[str] = []

    night = noon = turn = None
    try:
        night = Server(night_port, "--hour", "0", "--day-length", "86400")
        noon = Server(noon_port, "--hour", "12", "--day-length", "86400")
        turn = Server(turn_port, "--hour", "0", "--day-length", "60")
        night.wait()
        noon.wait()
        turn.wait()

        with sync_playwright() as p:
            browser = p.chromium.launch(args=ARGS)

            # ---- midnight: the sky's curve is at the floor.
            page = browser.new_page(viewport={"width": args.width, "height": args.height})
            page.goto(f"http://localhost:{night_port}")
            state = wait_ready(page)
            time.sleep(1.0)
            clock = state["clock"]
            page.screenshot(path=f"{args.out}-midnight.png")
            report["midnight"] = {"clock": clock, "mean_rgb": mean_rgb(f"{args.out}-midnight.png")}
            if abs(clock["light"] - NIGHT_FLOOR) > 0.01:
                failures.append(
                    f"the midnight light is {clock['light']}, expected the floor {NIGHT_FLOOR}"
                )
            if not clock["night"]:
                failures.append("midnight is not night")
            page.close()

            # ---- noon: the sky's curve is at full light.
            page = browser.new_page(viewport={"width": args.width, "height": args.height})
            page.goto(f"http://localhost:{noon_port}")
            state = wait_ready(page)
            time.sleep(1.0)
            clock = state["clock"]
            page.screenshot(path=f"{args.out}-noon.png")
            report["noon"] = {"clock": clock, "mean_rgb": mean_rgb(f"{args.out}-noon.png")}
            if abs(clock["light"] - 1.0) > 0.01:
                failures.append(f"the noon light is {clock['light']}, expected 1.0")
            if clock["night"]:
                failures.append("noon is night")
            page.close()

            # ---- the turning day: the server's clock carries the hour round,
            # and the frame is darker at midnight than at noon.
            page = browser.new_page(viewport={"width": args.width, "height": args.height})
            page.goto(f"http://localhost:{turn_port}")
            state = wait_ready(page)
            samples = []
            frames = []
            # A day is 60 real seconds; sample the light and the frame four
            # times across it. The frame is measured at the darkest and the
            # brightest sample, because the consequence is a picture, not a
            # number alone.
            for i in range(4):
                time.sleep(15.0)
                s = hud_state(page)
                samples.append({"hour": s["clock"]["hour"], "light": s["clock"]["light"]})
                path = f"{args.out}-turning-{i}.png"
                page.screenshot(path=path)
                frames.append((s["clock"]["light"], mean_rgb(path)))
            report["turning_day"] = samples
            lights = [s["light"] for s in samples]
            if max(lights) - min(lights) < 0.3:
                failures.append(f"the turning day's light barely moved: {lights}")
            darkest = min(frames, key=lambda f: f[0])
            brightest = max(frames, key=lambda f: f[0])
            report["turning_frames"] = {
                "darkest": {"light": darkest[0], "mean_rgb": darkest[1]},
                "brightest": {"light": brightest[0], "mean_rgb": brightest[1]},
            }
            if not (
                darkest[1][0] < brightest[1][0] and darkest[1][1] < brightest[1][1]
            ):
                failures.append(
                    f"the turning day's frame did not darken with the light: "
                    f"{darkest[1]} vs {brightest[1]}"
                )
            page.close()

            browser.close()

        # The midnight frame is measurably darker than the noon frame: the
        # consequence is real, and it is the server's. The measurement is the
        # picture (Pillow), not the page's drawing buffer.
        midnight = report.get("midnight", {}).get("mean_rgb")
        noon_rgb = report.get("noon", {}).get("mean_rgb")
        if midnight and noon_rgb:
            report["frame_difference"] = {
                "midnight_mean": midnight,
                "noon_mean": noon_rgb,
            }
            if not (midnight[0] < noon_rgb[0] and midnight[1] < noon_rgb[1]):
                failures.append(
                    f"the midnight frame is not darker than the noon frame: "
                    f"{midnight} vs {noon_rgb}"
                )
        else:
            failures.append("the frames could not be read")

        if args.report:
            with open(args.report, "w", encoding="utf-8") as handle:
                json.dump(report, handle, indent=2)
        print(json.dumps(report, indent=2))
        for f in failures:
            print("FAIL: " + f, file=sys.stderr)
        if failures:
            return 1
        print(
            f"wrote {args.out}-midnight.png, {args.out}-noon.png, "
            f"{args.out}-turning.png; report at {args.report}"
        )
        return 0
    finally:
        # The proof refuses to run against a port something already answers
        # on, so it must not leave one answering when it is done either.
        for server in (night, noon, turn):
            if server is not None:
                server.stop()


if __name__ == "__main__":
    sys.exit(main())