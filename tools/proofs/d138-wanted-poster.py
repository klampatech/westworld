#!/usr/bin/env python3
"""D138, proved: the board's bounty wears a wanted poster.

Roadmap F3's art half, in one picture: the posting panel, the bounty card
nailed with its wanted poster, the board wearing the town's sheriff's star.

  * the read: `open_board()` asks the server, the panel opens on the yes,
    and the bounty card carries a `.pposter` — the poster is the card's
    hero, the picture a western town nails to its notice board;
  * the poster is the manifest's: the page's assertion reads the poster's
    background position and compares it against the tile `atlas.json` names
    for `poster_bounty` — the picture is the town's, not the page's
    invention;
  * the negative control: a card whose kind names no poster material wears
    no picture — the page invents none;
  * the board wears the town's star: `#board-place` carries a `.pbadge`
    cropped from the manifest's `badge_sheriff` tile;
  * the capture held the world: the edit log is the same before and after,
    under `?edit=0`, and the console stayed clean.

    python3 tools/proofs/d138-wanted-poster.py --base-port 8440 \
        --out docs/proofs/d138-wanted-poster
"""

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.request
import socket

from playwright.sync_api import sync_playwright

ARGS = [
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--ignore-gpu-blocklist",
    "--enable-webgl",
]

SERVER = "./target/release/westworld-server"

# The cell in front of the board's face (board.py's own spawn): the body
# stands within the reach `board.rs` measures, so the read is the real one.
DEFAULT_SPAWN = "31,21"


def port_free(port):
    """A bind probe, not an HTTP probe: refuse to run on a taken port
    rather than test a stranger's server (board.py's lesson)."""
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as probe:
        probe.settimeout(0.5)
        return probe.connect_ex(("127.0.0.1", port)) != 0


def listening(port):
    try:
        urllib.request.urlopen(f"http://localhost:{port}/players", timeout=1)
        return True
    except Exception:
        return False


class Server:
    def __init__(self, port, root, spawn):
        if not port_free(port):
            raise SystemExit(
                f"port {port} is already in use — refusing to test a "
                f"stranger's server; pass a different --base-port"
            )
        self.port = port
        self.proc = subprocess.Popen(
            [SERVER, "--port", str(port), "--root", str(root),
             "--spawn", spawn, "--hour", "11", "--day-length", "86400"],
            stdout=open(f"/tmp/westworld-d138-{port}.log", "wb"),
            stderr=subprocess.STDOUT,
        )

    def wait(self, timeout=15.0):
        deadline = time.time() + timeout
        while time.time() < deadline:
            if listening(self.port):
                return
            time.sleep(0.1)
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


def board_dom(page):
    """What the page actually drew: the board's badge and one entry per
    card — the kind it belongs to, its poster's own background geometry
    (null when the card wears no poster), and its seal's geometry."""
    return page.evaluate(
        """() => ({
            visible: document.getElementById('board').classList.contains('visible'),
            badge: document.querySelector('#board-place .pbadge') ? {
                image: document.querySelector('#board-place .pbadge').style.backgroundImage,
                size: document.querySelector('#board-place .pbadge').style.backgroundSize,
                position: document.querySelector('#board-place .pbadge').style.backgroundPosition,
            } : null,
            cards: Array.from(document.querySelectorAll('#board-list .pcard')).map(el => ({
                kind: el.querySelector('.ptag')?.textContent ?? null,
                poster: el.querySelector('.pposter') ? {
                    image: el.querySelector('.pposter').style.backgroundImage,
                    size: el.querySelector('.pposter').style.backgroundSize,
                    position: el.querySelector('.pposter').style.backgroundPosition,
                } : null,
                seal: el.querySelector('.pseal') ? {
                    position: el.querySelector('.pseal').style.backgroundPosition,
                } : null,
            })),
        })"""
    )


def edit_log(root):
    path = os.path.join(root, ".world", "edits.json")
    if not os.path.exists(path):
        return None
    with open(path) as f:
        return f.read()


def run(args, report, failures):
    root = tempfile.mkdtemp(prefix="westworld-d138-")
    repo = os.path.abspath(".")
    os.symlink(os.path.join(repo, "assets"), os.path.join(root, "assets"))
    os.symlink(os.path.join(repo, "target"), os.path.join(root, "target"))
    report["root"] = root

    server = Server(args.base_port, root, args.spawn)
    try:
        server.wait()

        # The manifest the server serves: the tiles the poster and badge are
        # named by.
        with urllib.request.urlopen(
            f"http://localhost:{args.base_port}/atlas.json", timeout=5
        ) as r:
            manifest = json.loads(r.read())
        tiles = {
            m["name"]: m["tiles"][0]
            for m in manifest["materials"]
            if m["name"] in ("poster_bounty", "badge_sheriff")
        }
        report["manifest_tiles"] = sorted(tiles)
        for want in ("poster_bounty", "badge_sheriff"):
            if want not in tiles:
                failures.append(f"the manifest names no {want}")

        edits_before = edit_log(root)

        with sync_playwright() as p:
            browser = p.chromium.launch(args=ARGS)
            page = browser.new_page(viewport={"width": 1280, "height": 720})
            errors = []
            page.on("pageerror", lambda e: errors.append(str(e)))
            page.on("console", lambda m: errors.append(m.text) if m.type == "error" else None)
            page.goto(f"http://localhost:{args.base_port}/?edit=0")

            wait_ready(page)
            # The title is up until a click says otherwise (board.py's path):
            # Play is the intended dismissal, and the title over the panel
            # would hide the very poster the proof is about.
            page.click("#play")
            deadline = time.time() + 3.0
            while time.time() < deadline:
                if page.evaluate(
                    "() => !document.getElementById('title') ||"
                    " document.getElementById('title').classList.contains('hidden')"
                ):
                    break
                time.sleep(0.05)
            time.sleep(0.5)
            page.evaluate("() => window.__westworld.open_board()")
            deadline = time.time() + 10
            dom = None
            while time.time() < deadline:
                dom = board_dom(page)
                if dom["visible"] and dom["cards"]:
                    break
                time.sleep(0.1)
            if not dom or not dom["visible"] or not dom["cards"]:
                failures.append("the board panel never opened with cards")
                return
            time.sleep(1.0)  # let the atlas finish and the frame redraw
            dom = board_dom(page)

            # The board wears the town's star, cropped from the manifest's
            # badge tile. Derive the scale from the rendered size, not a
            # constant (D137's rule).
            if dom["badge"] is None:
                failures.append("the board wears no sheriff's badge")
            elif "badge_sheriff" in tiles:
                tile = tiles["badge_sheriff"]
                pos = [float(v) for v in dom["badge"]["position"].replace("px", "").split()]
                size = float(dom["badge"]["size"].replace("px", "").split()[0])
                scale = size / manifest["width"]
                want = (-tile["x"] * scale, -tile["y"] * scale)
                if abs(pos[0] - want[0]) > 0.51 or abs(pos[1] - want[1]) > 0.51:
                    failures.append(
                        f"the badge is cropped from {pos}, not the "
                        f"manifest's tile ({want[0]:.1f}, {want[1]:.1f})"
                    )

            # Exactly one card wears a poster: the bounty's. And it is the
            # manifest's poster_bounty tile. Every other card wears none.
            poster_cards = [c for c in dom["cards"] if c["poster"] is not None]
            report["cards"] = [
                {"kind": c["kind"], "has_poster": c["poster"] is not None}
                for c in dom["cards"]
            ]
            if len(poster_cards) != 1:
                failures.append(
                    f"{len(poster_cards)} cards wear a poster, not the one bounty's"
                )
            for c in dom["cards"]:
                kind = (c["kind"] or "").replace(" ", "_").lower()
                if kind != "bounty":
                    if c["poster"] is not None:
                        failures.append(f"the {kind} card wears a poster it has no kind for")
                    continue
                if c["poster"] is None:
                    failures.append("the bounty card wears no wanted poster")
                    continue
                tile = tiles.get("poster_bounty")
                if tile is None:
                    continue
                pos = [float(v) for v in c["poster"]["position"].replace("px", "").split()]
                size = float(c["poster"]["size"].replace("px", "").split()[0])
                scale = size / manifest["width"]
                want = (-tile["x"] * scale, -tile["y"] * scale)
                if abs(pos[0] - want[0]) > 0.51 or abs(pos[1] - want[1]) > 0.51:
                    failures.append(
                        f"the bounty's poster is cropped from {pos}, not the "
                        f"manifest's tile ({want[0]:.1f}, {want[1]:.1f})"
                    )

            page.screenshot(path=f"{args.out}-board.png")
            # The list scrolls when it overflows; photograph the lower cards
            # too, so a human can see the bounty's poster is the only one.
            page.evaluate(
                "() => { const l = document.getElementById('board-list');"
                " l.scrollTop = l.scrollHeight; }"
            )
            time.sleep(0.5)
            page.screenshot(path=f"{args.out}-board-lower.png")
            dom2 = board_dom(page)
            report["lower_poster_count"] = sum(
                1 for c in dom2["cards"] if c["poster"] is not None
            )
            browser.close()

        edits_after = edit_log(root)
        report["edit_log_unchanged"] = edits_before == edits_after
        if edits_before != edits_after:
            failures.append("the capture dirtied the world's edit log")
        report["console_errors"] = errors[:5]
        if errors:
            failures.append(f"the console logged {len(errors)} errors")
    finally:
        server.stop()
        shutil.rmtree(root, ignore_errors=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-port", type=int, default=8440)
    parser.add_argument("--out", default="docs/proofs/d138-wanted-poster")
    parser.add_argument("--spawn", default=DEFAULT_SPAWN)
    args = parser.parse_args()

    report = {}
    failures = []
    try:
        run(args, report, failures)
    except AssertionError as e:
        failures.append(str(e))
    except Exception as e:
        failures.append(f"{type(e).__name__}: {e}")

    print(json.dumps(report, indent=2))
    if failures:
        print("FAILURES:", file=sys.stderr)
        for f in failures:
            print(f"  - {f}", file=sys.stderr)
        sys.exit(1)
    print("D138 PROOF PASSED: the bounty wears the manifest's wanted poster, the board the town's star")


if __name__ == "__main__":
    main()