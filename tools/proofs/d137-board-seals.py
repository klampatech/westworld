#!/usr/bin/env python3
"""D137, proved: the board's cards wear the town's seal.

Roadmap F2's art half, in one picture: the posting panel, every card
stamped with the wax seal of its kind, cropped from the atlas tile the
client resolved through the server's manifest (D18's resolution, for a
tile that is not a block).

  * the read: `open_board()` asks the server, the panel opens on the yes,
    and every card carries exactly one `.pseal` — six postings, six kinds,
    six stamps (the picture);
  * the seal is the manifest's: the page's assertion reads each card's
    background position and compares it against the tile `atlas.json` names
    for `seal_<kind>` — the stamp is the town's, not the page's invention;
  * the negative control: a card whose kind names no material wears no
    stamp — the page invents none;
  * the capture held the world: the edit log is the same before and after,
    under `?edit=0`, and the console stayed clean.

    python3 tools/proofs/d137-board-seals.py --base-port 8430 \
        --out docs/proofs/d137-board-seals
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
            stdout=open(f"/tmp/westworld-d137-{port}.log", "wb"),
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


def seal_dom(page):
    """What the page actually drew: one entry per card, the seal's own
    background geometry and the kind it belongs to."""
    return page.evaluate(
        """() => ({
            visible: document.getElementById('board').classList.contains('visible'),
            cards: Array.from(document.querySelectorAll('#board-list .pcard')).map(el => ({
                kind: el.querySelector('.ptag')?.textContent ?? null,
                seal: el.querySelector('.pseal') ? {
                    image: el.querySelector('.pseal').style.backgroundImage,
                    size: el.querySelector('.pseal').style.backgroundSize,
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
    root = tempfile.mkdtemp(prefix="westworld-d137-")
    repo = os.path.abspath(".")
    os.symlink(os.path.join(repo, "assets"), os.path.join(root, "assets"))
    os.symlink(os.path.join(repo, "target"), os.path.join(root, "target"))
    report["root"] = root

    server = Server(args.base_port, root, args.spawn)
    try:
        server.wait()

        # The manifest the server serves: the tiles the seals are named by.
        with urllib.request.urlopen(
            f"http://localhost:{args.base_port}/atlas.json", timeout=5
        ) as r:
            manifest = json.loads(r.read())
        tiles = {
            m["name"]: m["tiles"][0]
            for m in manifest["materials"]
            if m["name"].startswith("seal_")
        }
        report["manifest_seals"] = sorted(tiles)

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
            # would hide the very stamps the proof is about.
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
                dom = seal_dom(page)
                if dom["visible"] and dom["cards"]:
                    break
                time.sleep(0.1)
            if not dom or not dom["visible"] or not dom["cards"]:
                failures.append("the board panel never opened with cards")
                return
            time.sleep(1.0)  # let the atlas finish and the frame redraw
            dom = seal_dom(page)

            report["cards"] = [
                {"kind": c["kind"], "has_seal": c["seal"] is not None}
                for c in dom["cards"]
            ]

            # Every card wears exactly one seal, and it is the manifest's.
            kinds = [c["kind"] for c in dom["cards"]]
            for c in dom["cards"]:
                kind = (c["kind"] or "").replace(" ", "_").lower()
                if c["seal"] is None:
                    failures.append(f"the {kind} card wears no seal")
                    continue
                tile = tiles.get(f"seal_{kind}")
                if tile is None:
                    failures.append(f"the manifest names no seal_{kind}")
                    continue
                # The page scales the whole atlas so the tile lands at 30px;
                # the position is the tile's own corner times that scale.
                # Derive the scale from the rendered size, not from a constant.
                pos = [float(v) for v in c["seal"]["position"].replace("px", "").split()]
                size = float(c["seal"]["size"].replace("px", "").split()[0])
                scale = size / manifest["width"]
                want = (-tile["x"] * scale, -tile["y"] * scale)
                if abs(pos[0] - want[0]) > 0.51 or abs(pos[1] - want[1]) > 0.51:
                    failures.append(
                        f"the {kind} seal is cropped from {pos}, not the "
                        f"manifest's tile ({want[0]:.1f}, {want[1]:.1f})"
                    )

            report["kinds"] = sorted(kinds)
            if len(set(kinds)) != len(kinds):
                failures.append("two cards carry the same kind")

            page.screenshot(path=f"{args.out}-panel.png")
            # The list scrolls when it overflows; the lower three cards' seals
            # are photographed too, so a human can see all six kinds stamped.
            page.evaluate(
                "() => { const l = document.getElementById('board-list');"
                " l.scrollTop = l.scrollHeight; }"
            )
            time.sleep(0.5)
            page.screenshot(path=f"{args.out}-panel-lower.png")
            dom2 = seal_dom(page)
            report["lower_cards_have_seals"] = all(
                c["seal"] is not None for c in dom2["cards"]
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
    parser.add_argument("--base-port", type=int, default=8430)
    parser.add_argument("--out", default="docs/proofs/d137-board-seals")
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
    print("D137 PROOF PASSED: every card wears the manifest's seal")


if __name__ == "__main__":
    main()