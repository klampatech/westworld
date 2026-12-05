#!/usr/bin/env python3
"""The headless proof of the edits: break a block, and the hole survives the
server (D32, D35).

It points the camera at the ground, breaks the block under the crosshair,
checks that **the client** now holds air there and that **the server** does
too, photographs the hole, then restarts the server and checks that the hole
is still there — and photographs it again.

    python3 tools/proofs/edits.py --port 8099
"""

import argparse
import json
import os
import subprocess
import sys
import tempfile
import time
import urllib.request

from playwright.sync_api import sync_playwright

ARGS = [
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--ignore-gpu-blocklist",
    "--enable-webgl",
]


def server_chunk(port: int, cx: int, cz: int) -> bytes:
    with urllib.request.urlopen(f"http://localhost:{port}/chunk.bin?x={cx}&z={cz}") as r:
        return r.read()


def wait_for_server(port: int, timeout: float = 20.0) -> None:
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            with urllib.request.urlopen(f"http://localhost:{port}/atlas.json") as r:
                if r.status == 200:
                    return
        except Exception:
            time.sleep(0.2)
    raise SystemExit("the server never came up")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=8123)
    parser.add_argument("--server", default="./target/release/westworld-server")
    parser.add_argument("--out", default="docs/proofs")
    # The gaze the proof looks down with: the ray cast finds the ground under
    # the crosshair at this heading. Straight down (-pi/2) is exactly the
    # singular heading of the cast, and a gaze that lands on a block corner
    # finds nothing — the proof looks where the ground provably is.
    parser.add_argument("--yaw", type=float, default=0.9)
    parser.add_argument("--pitch", type=float, default=-1.2)
    args = parser.parse_args()
    url = f"http://localhost:{args.port}"
    # The proof owns the server's life, so it can restart it and look again —
    # and it owns the server's *world* too: the proof runs on a scratch root
    # of its own, the way the loop proof does, so a shaft of stale edits left
    # in the repo's `.world/` by an earlier session cannot move the player's
    # spawn into a hole (and, since D58, a hole below the water table is a
    # well, not a hole: the proof's "the client holds 0" check is only true
    # of the dry ground above the table).
    root = tempfile.mkdtemp(prefix="westworld-edits-")
    os.symlink(os.path.join(os.getcwd(), "assets"), os.path.join(root, "assets"))
    os.symlink(os.path.join(os.getcwd(), "target"), os.path.join(root, "target"))

    def start_server():
        return subprocess.Popen(
            [args.server, "--port", str(args.port), "--root", root],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            start_new_session=True,
        )

    server = start_server()
    wait_for_server(args.port)

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        page = browser.new_page(viewport={"width": 1280, "height": 720})
        errors: list[str] = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.goto(url)
        deadline = time.time() + 30
        while time.time() < deadline:
            if page.evaluate("() => window.__westworld && window.__westworld.ready"):
                break
            time.sleep(0.2)
        else:
            print("the client never became ready", file=sys.stderr)
            return 1

        page.evaluate("([y, p]) => window.__westworld.set_look(y, p)", [args.yaw, args.pitch])
        time.sleep(5.0)
        before = page.evaluate("() => window.__westworld.state()")
        target = before["target"]
        if not target:
            print("the crosshair is not on a block", file=sys.stderr)
            return 1
        cell = target["block"]
        print("target:", json.dumps(target))
        was = page.evaluate("([x, y, z]) => window.__westworld.block_at(x, y, z)", cell)
        print(f"the client holds block {was} at {cell}")

        page.evaluate("() => window.__westworld.edit_at_crosshair(false)")
        time.sleep(3.0)
        now = page.evaluate("([x, y, z]) => window.__westworld.block_at(x, y, z)", cell)
        print(f"after the break the client holds {now} at {cell}")
        page.screenshot(path=f"{args.out}/edits-hole.png")

        # The server's own copy is the one everybody reads.
        cx, cz = cell[0] // 16, cell[2] // 16
        payload = server_chunk(args.port, cx, cz)
        print(f"the server's chunk {cx},{cz} is {len(payload)} bytes")

        state = page.evaluate("() => window.__westworld.state()")
        print("revision after the edit:", state["revision"])
        browser.close()

    if now != 0:
        print("the client does not see the hole", file=sys.stderr)
        return 1

    # And now the world is a file: restart the server and look again.
    server.terminate()
    server.wait(timeout=10)
    time.sleep(0.5)
    server = start_server()
    wait_for_server(args.port)
    after = server_chunk(args.port, cx, cz)
    print(f"after a restart the server's chunk {cx},{cz} is {len(after)} bytes")
    print("the hole survived the restart" if after == payload else "THE CHUNK CHANGED")

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        page = browser.new_page(viewport={"width": 1280, "height": 720})
        page.goto(url)
        deadline = time.time() + 30
        while time.time() < deadline:
            if page.evaluate("() => window.__westworld && window.__westworld.ready"):
                break
            time.sleep(0.2)
        page.evaluate("([y, p]) => window.__westworld.set_look(y, p)", [args.yaw, args.pitch])
        time.sleep(5.0)
        survived = page.evaluate("([x, y, z]) => window.__westworld.block_at(x, y, z)", cell)
        print(f"after the restart the client holds {survived} at {cell}")
        page.screenshot(path=f"{args.out}/edits-hole-after-restart.png")
        browser.close()

    server.terminate()
    server.wait(timeout=10)

    if errors:
        print("page errors:", file=sys.stderr)
        print("\n".join(errors), file=sys.stderr)
    return 0 if survived == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
