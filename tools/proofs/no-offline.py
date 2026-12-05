#!/usr/bin/env python3
"""There is no offline path: the game cannot exist without its server.

This is the architecture check "single-player is a server session with one
client; no separate offline path exists in the code" (D13, D30), proved in a
headless Chromium the way every other check in this repo is proved — by
measuring, not by reading:

  1. the dead port: with nothing listening, the browser cannot even load the
     page. The page, the glue, the wasm module and the world all come from
     the game server; there is no second home for any of them, so there is
     nothing to boot.
  2. the control: the same browser against the same port once the server is
     listening boots, meshes the country and draws it. This is what makes
     stage 1 a proof and not a broken test.
  3. the dead port again, in a fresh context, after the server was killed:
     the game does not survive the loss of its server as a cached offline
     copy.

    python3 tools/proofs/no-offline.py --port 8220 \
        --out docs/proofs/no-offline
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

CLIENT_SRC = "crates/westworld-client/src"


def listening(port):
    """Is anything answering on this port?"""
    try:
        with urllib.request.urlopen(f"http://localhost:{port}/players", timeout=1) as r:
            return r.status == 200
    except Exception:
        return False


def grep(pattern):
    """The structural half: what the client's code does not contain."""
    out = subprocess.run(
        ["grep", "-rn", pattern, CLIENT_SRC],
        capture_output=True, text=True,
    )
    # grep exits 1 when it finds nothing, which is the answer we want.
    return [line for line in out.stdout.splitlines() if line.strip()]


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=8220)
    parser.add_argument("--server", default="./target/release/westworld-server")
    parser.add_argument("--out", required=True)
    parser.add_argument("--report", default=None)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    url = f"http://localhost:{args.port}"
    report = {"url": url}
    failures = []

    if listening(args.port):
        print(f"port {args.port} is already answering — refusing to run", file=sys.stderr)
        return 1

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)

        # 1 — the dead port. Nothing is listening: the page cannot load, the
        # wasm cannot fetch, the world cannot arrive.
        dead = browser.new_page(viewport={"width": args.width, "height": args.height})
        try:
            dead.goto(url, timeout=15000)
            boot = dead.evaluate("() => typeof window.__westworld")
            failures.append(
                f"the page loaded against a dead port and booted ({boot}) — "
                "there is an offline path"
            )
            report["dead_port"] = {"loaded": True}
        except Exception as e:
            report["dead_port"] = {"loaded": False, "error": str(e).splitlines()[0]}
            # D38's rule: the failure must be the expected one. A timeout or
            # a DNS error would mean the proof measured the wrong thing.
            if "ERR_CONNECTION_REFUSED" not in report["dead_port"]["error"]:
                failures.append(
                    f"the dead port failed with {report['dead_port']['error']}, "
                    "not ERR_CONNECTION_REFUSED"
                )
        dead.close()

        # 2 — the control: the same browser against the same port once the
        # game's server is listening. This is the measurement that makes
        # stage 1 mean something.
        server = subprocess.Popen(
            [args.server, "--port", str(args.port), "--no-world",
             "--spawn", "34,27", "--no-horse", "--no-npc"],
            stdout=open(f"/tmp/westworld-{args.port}.log", "wb"),
            stderr=subprocess.STDOUT,
        )
        try:
            up = False
            for _ in range(150):
                if listening(args.port):
                    up = True
                    break
                if server.poll() is not None:
                    break
                time.sleep(0.1)
            if not up:
                failures.append("the server never answered on the proof's port")
                report["control"] = {"up": False}
            else:
                live = browser.new_page(
                    viewport={"width": args.width, "height": args.height}
                )
                errors = []
                live.on("pageerror", lambda e: errors.append(str(e)))
                live.on(
                    "console",
                    lambda m: errors.append(m.text) if m.type == "error" else None,
                )
                live.goto(url)
                state = None
                deadline = time.time() + 60.0
                while time.time() < deadline:
                    try:
                        state = live.evaluate("() => window.__westworld.state()")
                    except Exception:
                        state = None
                    if state and state.get("ready") and state.get("in_flight", 1) == 0 \
                            and state.get("dirty", 1) == 0 \
                            and state.get("meshed", 0) >= 9 \
                            and state.get("triangles", 0) > 2000:
                        break
                    time.sleep(0.1)
                report["control"] = {
                    "up": True,
                    "ready": bool(state and state.get("ready")),
                    "meshed": state.get("meshed") if state else None,
                    "triangles": state.get("triangles") if state else None,
                    "console_errors": errors,
                }
                if not (state and state.get("ready") and state.get("meshed", 0) >= 9):
                    failures.append(f"the control never booted: {state}")
                if errors:
                    failures.append(f"the control's console carried errors: {errors}")
                live.screenshot(path=f"{args.out}-control.png")
                live.close()
        finally:
            server.terminate()
            server.wait(timeout=10)

        # 3 — the dead port again, in a fresh context, after the server has
        # been killed: no cached copy of the page or the module keeps the
        # game alive as an offline session.
        for _ in range(50):
            if not listening(args.port):
                break
            time.sleep(0.1)
        dead2 = browser.new_page(viewport={"width": args.width, "height": args.height})
        try:
            dead2.goto(url, timeout=15000)
            failures.append("the page loaded after the server was killed")
            report["dead_again"] = {"loaded": True}
        except Exception as e:
            report["dead_again"] = {"loaded": False, "error": str(e).splitlines()[0]}
            if "ERR_CONNECTION_REFUSED" not in report["dead_again"]["error"]:
                failures.append(
                    f"the second dead port failed with {report['dead_again']['error']}, "
                    "not ERR_CONNECTION_REFUSED"
                )
        dead2.close()
        browser.close()

    # 4 — the structural half, read out of the code: the browser client does
    # not contain a path to the world generator, nor any local store of the
    # world. (The native `mesa` example links the generator on purpose; it
    # is a development tool, not a play path.)
    structural = {
        "client_src_uses_generator": grep("westworld_world"),
        "client_src_uses_local_store": grep("localStorage|indexedDB|IndexedDB"),
    }
    report["structural"] = structural
    if structural["client_src_uses_generator"]:
        failures.append(
            f"the client's code reaches the generator crate: "
            f"{structural['client_src_uses_generator']}"
        )
    if structural["client_src_uses_local_store"]:
        failures.append(
            f"the client's code stores the world locally: "
            f"{structural['client_src_uses_local_store']}"
        )

    print(json.dumps(report, indent=2))
    if args.report:
        with open(args.report, "w") as f:
            json.dump(report, f, indent=2)

    if failures:
        for line in failures:
            print(f"FAIL: {line}", file=sys.stderr)
        return 1
    print("no-offline: the game cannot exist without its server")
    return 0


if __name__ == "__main__":
    sys.exit(main())
