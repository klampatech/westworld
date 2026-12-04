#!/usr/bin/env python3
"""The headless proof that the server owns the player (D30).

The server is started with `--desync 3`: it simulates the body honestly and
then *publishes* a position three blocks east of the truth. The simulation is
not touched, so anything that moves the client is the client's own
reconciliation.

Two browsers are opened against that one server:

  * one with reconciliation on  — the client must follow the server's answer,
    its measured error must fall to nothing, and it must end up three blocks
    from where its own simulation would have put it;
  * one with `?reconcile=0`     — the same lie, and the client must stay where
    its own simulation put it, with the error still measured.

    python3 tools/proofs/predict.py --port 8124
"""

import argparse
import json
import subprocess
import sys
import time
import urllib.request

from playwright.sync_api import sync_playwright

ARGS = [
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--ignore-gpu-blocklist",
    "--enable-webgl",
]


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


def check_our_server(port: int, process: subprocess.Popen) -> None:
    """A long-lived server holds the code it was started with, and an old one
    on the same port answers instead of the new one. This proof is about the
    server's own behaviour, so it refuses to run against a stranger."""
    if process.poll() is not None:
        raise SystemExit(
            f"the server this proof started died (exit {process.returncode}) — "
            f"is something already listening on port {port}?"
        )
    try:
        with urllib.request.urlopen(f"http://localhost:{port}/players") as r:
            if r.status != 200:
                raise SystemExit(f"/players answered {r.status}")
    except urllib.error.HTTPError as e:
        raise SystemExit(
            f"/players answered {e.code}: the server on port {port} is not the "
            "one this proof started"
        )


def server_truth(port: int, client: str):
    """Where the server's own simulation has this client's body."""
    with urllib.request.urlopen(f"http://localhost:{port}/players") as r:
        players = json.loads(r.read())["players"]
    for player in players:
        if player["client"] == client:
            return player["position"]
    return None


def open_client(p, url: str, errors: list[str]):
    browser = p.chromium.launch(args=ARGS)
    page = browser.new_page(viewport={"width": 1280, "height": 720})
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.goto(url)
    deadline = time.time() + 30
    while time.time() < deadline:
        if page.evaluate("() => window.__westworld && window.__westworld.ready"):
            break
        time.sleep(0.2)
    else:
        raise SystemExit("the client never became ready")
    return browser, page


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=8124)
    parser.add_argument("--server", default="./target/release/westworld-server")
    parser.add_argument("--out", default="docs/proofs")
    parser.add_argument("--desync", type=float, default=3.0)
    parser.add_argument("--walk", type=float, default=3.0)
    args = parser.parse_args()
    url = f"http://localhost:{args.port}"

    # `--no-world` keeps the proof out of the real world's edit log: this
    # proof changes nothing, so it must leave nothing behind.
    server = subprocess.Popen(
        [args.server, "--port", str(args.port), "--desync", str(args.desync), "--no-world"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        start_new_session=True,
    )
    wait_for_server(args.port)
    check_our_server(args.port, server)
    failures: list[str] = []

    try:
        with sync_playwright() as p:
            errors: list[str] = []

            # ---- the client that reconciles -------------------------------
            browser, page = open_client(p, url, errors)
            page.evaluate("() => window.__westworld.set_look(0.6, -0.1)")
            time.sleep(4.0)
            start = page.evaluate("() => window.__westworld.state()")
            client = start["client"]
            page.keyboard.down("KeyW")
            time.sleep(args.walk)
            page.keyboard.up("KeyW")
            time.sleep(3.0)
            state = page.evaluate("() => window.__westworld.state()")
            truth = server_truth(args.port, client)
            page.screenshot(path=f"{args.out}/predict-reconciled.png")
            browser.close()

            print("--- reconciliation on ---")
            print(f"client {client}")
            print(f"start position      {start['position']}")
            print(f"end position        {state['position']}")
            print(f"server's own truth  {truth}")
            print(f"measured error      {state['error']:.4f} blocks")
            print(f"corrections applied {state['corrections']}")
            print(f"inputs acked        {state['acked']}  ({state['input_batches']} batches)")
            walked = abs(state["position"][2] - start["position"][2]) + abs(
                state["position"][0] - start["position"][0]
            )
            print(f"walked              {walked:.2f} blocks")

            if state["corrections"] == 0:
                failures.append("no correction was ever applied")
            if state["error"] > 0.25:
                failures.append(f"the error did not come back down: {state['error']}")
            if truth is None:
                failures.append("the server has no player for this client")
            else:
                offset = state["position"][0] - truth[0]
                print(f"client minus truth  {offset:.3f} blocks in x (the lie is {args.desync})")
                if abs(offset - args.desync) > 0.5:
                    failures.append(f"the client did not follow the lie: {offset}")
            if walked < 1.0:
                failures.append(f"the client did not walk: {walked}")

            # ---- the negative control: the same lie, no correction -------
            browser, page = open_client(p, f"{url}/?reconcile=0", errors)
            page.evaluate("() => window.__westworld.set_look(0.6, -0.1)")
            time.sleep(4.0)
            start_off = page.evaluate("() => window.__westworld.state()")
            page.keyboard.down("KeyW")
            time.sleep(args.walk)
            page.keyboard.up("KeyW")
            time.sleep(3.0)
            off = page.evaluate("() => window.__westworld.state()")
            truth_off = server_truth(args.port, off["client"])
            page.screenshot(path=f"{args.out}/predict-not-reconciled.png")
            browser.close()

            print("--- reconciliation off (?reconcile=0) ---")
            print(f"end position        {off['position']}")
            print(f"server's own truth  {truth_off}")
            print(f"measured error      {off['error']:.4f} blocks")
            print(f"corrections applied {off['corrections']}")
            if off["reconcile"]:
                failures.append("the switch did not turn reconciliation off")
            if off["corrections"] != 0:
                failures.append("a correction was applied with the switch off")
            if off["error"] < args.desync - 1.0:
                failures.append(f"the lie was not measured: {off['error']}")
            if truth_off is not None:
                offset = off["position"][0] - truth_off[0]
                print(f"client minus truth  {offset:.3f} blocks in x")
                if abs(offset - args.desync) < 1.0:
                    failures.append("the client followed the lie with the switch off")

            if errors:
                print("page errors:", file=sys.stderr)
                print("\n".join(errors), file=sys.stderr)
                failures.append(f"{len(errors)} page error(s)")
    finally:
        server.terminate()
        server.wait(timeout=10)

    if failures:
        print("FAILED:", file=sys.stderr)
        for failure in failures:
            print(f"  - {failure}", file=sys.stderr)
        return 1
    print("the server owns the player, and the client follows it")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
