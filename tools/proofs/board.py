#!/usr/bin/env python3
"""Phase 1c, unit 1, proved: the board — the postings the server owns,
read at the board, and the world changing because the server changed it.

One town, one body at the board, the whole Phase 1c acceptance sentence
played in a browser:

  * the board in the world: the bulletin board stands on the west
    boardwalk, and the body spawned at its face sees it (the picture);
  * the read: `N` — or `open_board()` — asks the server, and the panel
    opens only on the yes: eight postings — the spec's six kinds, three
    of them jobs (Phase 2, F2's menu),
    every word the server's (the picture);
  * the world keeps running: the server's clock advances while the panel
    is open, and holding W moves the body nowhere behind it — the same
    gate unit 1 proved for the pack and the bench;
  * the take: clicking "take it" asks the server, the server answers, the
    card wears the taken stamp, and the board's file on disk holds the
    change *before* the answer was reported (D35's rule);
  * the second hand: taking the same posting again is refused by name —
    "that posting is already taken";
  * the far hand: a body spawned away from town is refused — "the board is
    N blocks away — walk to it" — and the refusal is the note's, not a
    silent failure (the picture);
  * the negative control (D38): a country with no town answers "this
    country has no town board";
  * the memory: the server restarts, and the taken posting is still taken
    — the board is a file, not a memory (the picture);
  * the capture held the world: the edit log is the same records before
    and after (D38), under `?edit=0`, and the console stayed clean.

    python3 tools/proofs/board.py --base-port 8390 \
        --out docs/proofs/board
"""

import argparse
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.error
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

# The cell in front of the board's face: the boardwalk at x 31, the board
# at x 29.4 facing east. The body spawns two blocks from the face — inside
# the reach `board.rs` measures — and sees the board when it looks west.
DEFAULT_SPAWN = "31,21"
# A column far from the town: the refusal's body.
FAR_SPAWN = "-3,-57"


def get(url):
    with urllib.request.urlopen(url, timeout=5) as response:
        return json.loads(response.read())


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


def port_free(port):
    """True when nothing is listening on the port. A bind probe, not an
    HTTP probe: a stranger's server answers HTTP too, and on 2026-12-10 a
    proof that trusted `listening()` silently tested another session's
    server instead of its own — the far server's bind panicked, the HTTP
    probe was satisfied by the stranger, and the page ran the stranger's
    client. Refuse to run on a taken port instead."""
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as probe:
        probe.settimeout(0.5)
        return probe.connect_ex(("127.0.0.1", port)) != 0


def wait_up(port, timeout=15.0):
    deadline = time.time() + timeout
    while time.time() < deadline:
        if listening(port):
            return True
        time.sleep(0.1)
    return False


class Server:
    """One westworld server. `root` is the directory the server serves
    assets from and writes `.world/` under; the board proof gives it a
    throwaway root of symlinks, so every run seeds a fresh board and the
    proof can read the board's file directly."""

    def __init__(self, port, root, spawn, *flags):
        if not port_free(port):
            raise SystemExit(
                f"port {port} is already in use — refusing to test a "
                f"stranger's server; pass a different --base-port"
            )
        self.port = port
        self.root = root
        self.proc = subprocess.Popen(
            [SERVER, "--port", str(port), "--root", str(root),
             "--spawn", spawn, "--hour", "11", "--day-length", "86400",
             *flags],
            stdout=open(f"/tmp/westworld-board-{port}.log", "wb"),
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


def wait_panel(page, name, timeout=10.0):
    """Wait until the HUD says which panel is open."""
    deadline = time.time() + timeout
    while time.time() < deadline:
        s = hud_state(page)
        if s.get("panel") == name:
            return s
        time.sleep(0.1)
    return hud_state(page)


def wait_board_dom(page, timeout=10.0):
    """Wait until the page has actually drawn the board — the panel's state
    flips the moment the server's answer lands, and the frame loop draws it
    a frame or three later (a loaded box delays the first frame by more than
    one). The proof waits on the DOM it is about to assert on, not on a
    wall clock (D127's lesson)."""
    deadline = time.time() + timeout
    dom = board_dom(page)
    while time.time() < deadline and (not dom["visible"] or not dom["cards"]):
        time.sleep(0.1)
        dom = board_dom(page)
    return dom


def board_dom(page):
    return page.evaluate(
        """() => ({
            visible: document.getElementById('board').classList.contains('visible'),
            place: document.getElementById('board-place').textContent,
            cards: Array.from(document.querySelectorAll('#board-list .pcard')).map(el => ({
                kind: el.querySelector('.ptag')?.textContent ?? null,
                title: el.querySelector('.ptitle')?.textContent ?? null,
                body: el.querySelector('.pbody')?.textContent ?? null,
                meta: el.querySelector('.pmeta')?.textContent ?? null,
                take: el.querySelector('.ptake')?.textContent ?? null,
                stamp: el.querySelector('.pstamp')?.textContent ?? null,
                done: el.classList.contains('done'),
            })),
            note: document.getElementById('note').textContent,
            note_hidden: document.getElementById('note').classList.contains('hidden'),
        })"""
    )


def open_board_and_wait(page, timeout=10.0):
    page.evaluate("() => window.__westworld.open_board()")
    return wait_panel(page, "board", timeout)


def run(args, report, failures):
    # The throwaway root: symlinks to the repo's assets and build output,
    # so the server serves the real client and writes `.world/` — and the
    # board's file — under a directory this run owns.
    root = tempfile.mkdtemp(prefix="westworld-board-")
    repo = os.path.abspath(".")
    os.symlink(os.path.join(repo, "assets"), os.path.join(root, "assets"))
    os.symlink(os.path.join(repo, "target"), os.path.join(root, "target"))
    report["root"] = root

    port = args.base_port
    server = Server(port, root, args.spawn)
    servers = [server]
    try:
        server.wait()
        board_path = os.path.join(root, ".world", "board.json")
        if not os.path.exists(board_path):
            failures.append("the server seeded no board file")
            return 1
        with open(board_path) as f:
            seeded = json.load(f)
        report["board_file_seeded"] = {
            "postings": len(seeded["postings"]),
            "kinds": sorted(p["kind"] for p in seeded["postings"]),
        }
        if len(seeded["postings"]) != 8:
            failures.append(
                f"the board seeded {len(seeded['postings'])} postings, not the eight (six kinds, three jobs)"
            )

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

            # ---- the body at the board's face, and the board in the world.
            page = browser.new_page(viewport={"width": args.width, "height": args.height})
            watch(page)
            # `?reconcile=0`: the camera moves for the picture without the
            # server's position following it — the server still measures the
            # reach against where *it* says the player is (D32), and the
            # board's answer is still the server's.
            page.goto(f"http://localhost:{port}/?edit=0&reconcile=0")
            state = wait_ready(page)
            client = state["client"]
            report["joined"] = {"client": client, "position": state["position"]}
            edits_before = get(f"http://localhost:{port}/edits")["revision"]
            # The browser's own player token (Phase 2, F2): the board takes
            # under the player's name on the server's book, not the page's
            # client id — the job and its progress outlive the session, the
            # way the purse does (D35). The read carries the server's own
            # answer to "whose hand is this?" (`reader`).
            player = page.evaluate("() => localStorage.getItem('westworld.player')")
            report["joined"]["player"] = player
            if not player:
                failures.append(
                    "the browser kept no player token — the book cannot answer"
                )

            page.evaluate("() => window.__westworld.teleport(34.5, 64.0, 21.5)")
            time.sleep(0.4)

            # The title is up until a click says otherwise: Play is the
            # intended path, and it takes the pointer lock with it — which
            # is what makes the next assertion meaningful. The panel must
            # take the mouse back when it opens (the modal's contract,
            # WESTERN-LAYER § 2.1).
            page.click("#play")
            deadline = time.time() + 3.0
            while time.time() < deadline:
                if page.evaluate("() => document.pointerLockElement !== null"):
                    break
                time.sleep(0.05)
            report["locked_before_board"] = page.evaluate(
                "() => document.pointerLockElement !== null"
            )

            # The board stands west of the spawn; yaw +π/2 looks down -x.
            page.evaluate("() => window.__westworld.set_look(1.5708, 0.0)")
            time.sleep(0.6)
            page.screenshot(path=f"{args.out}-00-world.png")
            report["world_shot_position"] = hud_state(page)["position"]

            # ---- the read: the server answers, and the panel opens on the
            # yes. Six postings, one of each kind, every word the server's.
            state = open_board_and_wait(page)
            if state.get("panel") != "board":
                failures.append(
                    f"the board did not open at the board: refusal "
                    f"{state.get('board_refusal')!r}"
                )
                return 1
            dom = wait_board_dom(page)
            report["board_panel"] = dom
            if not dom["visible"]:
                failures.append("the board panel is not visible")
            # The panel took the mouse: the lock is gone, and the world
            # keeps running behind it (the clock check below proves the
            # running half).
            report["lock_released_by_panel"] = page.evaluate(
                "() => document.pointerLockElement === null"
            )
            if not report["lock_released_by_panel"]:
                failures.append("the board opened without taking the mouse back")
            if len(dom["cards"]) != 8:
                failures.append(
                    f"the board drew {len(dom['cards'])} cards, not the server's eight"
                )
            kinds = sorted(c["kind"] for c in dom["cards"])
            report["board_kinds"] = kinds
            if kinds != sorted(["job", "job", "job", "bounty", "lost herd", "notice", "price", "rumour"]):
                failures.append(f"the board's kinds are not the spec's (three jobs, one per objective kind): {kinds}")
            if "day 1" not in dom["place"]:
                failures.append(f"the board's place line does not carry the day: {dom['place']!r}")
            takes = [c for c in dom["cards"] if c["take"]]
            if len(takes) != 8:
                failures.append(f"{len(takes)} of 8 cards offer a hand to take them")
            page.screenshot(path=f"{args.out}-01-panel.png")

            # ---- the world keeps running: the clock advances, and holding W
            # moves the body nowhere behind the open panel.
            hour_before = (state.get("clock") or {}).get("hour")
            pos_before = state["position"]
            page.keyboard.down("w")
            time.sleep(1.0)
            page.keyboard.up("w")
            time.sleep(0.3)
            gated = hud_state(page)
            moved = max(abs(a - b) for a, b in zip(pos_before, gated["position"]))
            hour_after = (gated.get("clock") or {}).get("hour")
            report["input_gate"] = {"before": pos_before, "after": gated["position"], "moved": moved}
            report["clock_under_board"] = {"before": hour_before, "after": hour_after}
            if moved > 0.5:
                failures.append(
                    f"the body moved {moved:.2f} blocks while the board was open — the gate leaks"
                )
            if hour_before is None or hour_after is None or hour_after <= hour_before:
                failures.append(
                    f"the world's clock did not advance while the board was open "
                    f"({hour_before} -> {hour_after})"
                )

            # ---- the take: the server answers, the card wears the stamp,
            # and the file holds the change before the answer was reported.
            page.evaluate("() => document.querySelector('#board-list .pcard .ptake').click()")
            deadline = time.time() + 10.0
            dom = board_dom(page)
            while time.time() < deadline and not dom["cards"][0]["stamp"]:
                time.sleep(0.1)
                dom = board_dom(page)
            report["after_take"] = dom["cards"][0]
            if dom["cards"][0]["stamp"] != "taken":
                failures.append(
                    f"the taken card does not wear the stamp: {dom['cards'][0]!r}"
                )
            if "taken by you" not in (dom["cards"][0]["meta"] or ""):
                failures.append(
                    f"the taken card does not say whose hand took it: {dom['cards'][0]['meta']!r}"
                )
            page.screenshot(path=f"{args.out}-02-accepted.png")

            # The server's own answer, read back: taken, by this player, on
            # this day — and the read says whose hand it is. And the file on
            # disk holds it, written before the answer was reported (D35's
            # rule).
            read_back = get(f"http://localhost:{port}/board?client={client}")
            first = read_back["postings"][0]
            report["read_back"] = {
                "status": first["status"],
                "taken_by": first["taken_by"],
                "taken_day": first["taken_day"],
                "day": read_back["day"],
                "reader": read_back.get("reader"),
            }
            if read_back.get("reader") != player:
                failures.append(
                    f"the board's read does not name the reader's hand: {read_back.get('reader')!r} != {player!r}"
                )
            if first["status"] != "taken" or first["taken_by"] != player:
                failures.append(f"the server's board does not hold the take: {first!r}")
            with open(board_path) as f:
                on_disk = json.load(f)
            disk_first = on_disk["postings"][0]
            report["board_file_after_take"] = {
                "status": disk_first["status"],
                "taken_by": disk_first["taken_by"],
            }
            if disk_first["status"] != "taken" or disk_first["taken_by"] != player:
                failures.append(
                    f"the board's file does not hold the take: {disk_first!r}"
                )

            # ---- the second hand: the same posting is refused by name.
            # The id is the taken posting's own — the board's ids are the
            # server's, and the proof reads them back rather than guessing.
            code, why = post(
                f"http://localhost:{port}/board/accept",
                {"client": client, "posting": first["id"]},
            )
            report["second_take"] = {"status": code, "why": why}
            if code != 400 or "already taken" not in why:
                failures.append(f"the second take was answered {code}: {why}")

            # ---- the far hand: a body away from town is refused, and the
            # refusal is the note's.
            far = Server(port + 1, repo, args.far_spawn, "--no-world")
            servers.append(far)
            far.wait()
            page2 = browser.new_page(viewport={"width": args.width, "height": args.height})
            watch(page2)
            page2.goto(f"http://localhost:{port + 1}/?edit=0")
            wait_ready(page2)
            # The title goes away with the click that starts the game; the
            # refusal's picture must not carry it.
            page2.click("#play")
            time.sleep(0.2)
            page2.evaluate("() => window.__westworld.open_board()")
            deadline = time.time() + 10.0
            far_state = hud_state(page2)
            while time.time() < deadline and not far_state.get("board_refusal"):
                time.sleep(0.1)
                far_state = hud_state(page2)
            report["far_refusal"] = {
                "panel": far_state.get("panel"),
                "refusal": far_state.get("board_refusal"),
            }
            if far_state.get("panel") == "board":
                failures.append("the board opened for a body away from town")
            refusal = far_state.get("board_refusal") or ""
            if "blocks away" not in refusal:
                failures.append(
                    f"the far hand was refused without a distance: {refusal!r}"
                )
            time.sleep(0.3)
            page2.screenshot(path=f"{args.out}-03-refusal.png")
            page2.close()
            far.stop()

            # ---- the negative control (D38): no town, no board.
            bare = Server(port + 2, repo, args.spawn, "--no-world", "--no-town")
            servers.append(bare)
            bare.wait()
            joined = post(f"http://localhost:{port + 2}/join", {})
            try:
                answer = get(f"http://localhost:{port + 2}/board?client={joined[1]['client']}")
                report["no_town"] = {"status": 200, "why": str(answer)[:120]}
                failures.append("a country with no town answered a board")
            except urllib.error.HTTPError as e:
                report["no_town"] = {"status": e.code, "why": e.read().decode(errors="replace")}
                if e.code != 400 or "no town board" not in report["no_town"]["why"]:
                    failures.append(
                        f"the no-town country refused wrongly: {report['no_town']}"
                    )
            bare.stop()

            # ---- the memory: the server restarts, and the take survives.
            page.close()
            server.stop()
            restarted = Server(port, root, args.spawn)
            servers[-1] = restarted
            restarted.wait()
            page3 = browser.new_page(viewport={"width": args.width, "height": args.height})
            watch(page3)
            page3.goto(f"http://localhost:{port}/?edit=0")
            state3 = wait_ready(page3)
            page3.click("#play")
            time.sleep(0.2)
            open_board_and_wait(page3)
            dom3 = wait_board_dom(page3)
            report["after_restart"] = {
                "client": state3["client"],
                "first_card": dom3["cards"][0] if dom3["cards"] else None,
            }
            if not dom3["cards"] or dom3["cards"][0]["stamp"] != "taken":
                failures.append(
                    f"the take did not survive the restart: {dom3['cards'][0] if dom3['cards'] else None!r}"
                )
            page3.screenshot(path=f"{args.out}-04-persistent.png")
            page3.close()
            browser.close()

        # ---- the capture held the world: the edit log is the same records
        # before and after (D38).
        edits_after = get(f"http://localhost:{port}/edits")["revision"]
        report["edit_log"] = {"before": edits_before, "after": edits_after}
        if edits_before != edits_after:
            failures.append(
                f"the captures changed the world: the edit log went {edits_before} -> {edits_after}"
            )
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
    parser.add_argument("--base-port", type=int, default=8390)
    parser.add_argument("--out", default="docs/proofs/board")
    parser.add_argument("--report", default=None)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    parser.add_argument("--spawn", default=DEFAULT_SPAWN)
    parser.add_argument("--far-spawn", default=FAR_SPAWN)
    args = parser.parse_args()

    port = args.base_port
    if listening(port):
        print(f"something already answers on {port}", file=sys.stderr)
        return 1

    report: dict = {"stage": "board", "port": port, "spawn": args.spawn}
    failures: list[str] = []
    rc = None
    try:
        rc = run(args, report, failures)
    except Exception as exc:
        failures.append(f"the proof crashed: {exc!r}")
        rc = 1

    report["failures"] = failures
    text = json.dumps(report, indent=2)
    if args.report:
        with open(args.report, "w") as f:
            f.write(text + "\n")
    if failures:
        print(text, file=sys.stderr)
        for f in failures:
            print("FAIL: " + f, file=sys.stderr)
        return 1
    print(json.dumps(report, indent=2))
    print(
        "OK: the board reads at the board, the take is the server's, the "
        "file remembers it, and the world kept running underneath"
    )
    return rc


if __name__ == "__main__":
    sys.exit(main())
