#!/usr/bin/env python3
"""Phase 1c, unit 2, proved: the wire — the telegraph carries postings and
state between the town and the railhead, and a rumour travels at the speed
of the wire.

The board (unit 1) is the delivery mechanism; this is the traffic on it.
One town, one body at the board, the whole sentence played in a browser:

  * the wire is seeded: `.world/wire.json` holds two messages — a price
    that has moved and a rumour that is travelling — in flight, with the
    times that own their journey (sent now, landing six hours later);
  * the board before the wire: eight postings, the town's own, and no card
    from the railhead — the picture;
  * the world keeps running: the server's clock advances (a fast day, so
    the six hours are minutes of real time), and the wire's arrival is the
    server's event, not the client's;
  * the landing: a board read after the arrival hour lands both messages
    on the board — ten postings, two of them carrying "the railhead" as
    their place — the price moved (three bits, up from two) and the rumour
    arrived, and both files are written down before the answer (D35);
  * the memory: the server restarts, and the landing is not posted twice —
    the delivered flag is the wire's memory (the picture);
  * the negative control (D38): a country with no town answers "this
    country has no town board", and its server prints "wire none".

    python3 tools/proofs/wire.py --base-port 8410 \
        --out docs/proofs/wire
"""

import argparse
import json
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

# The cell in front of the board's face, as board.py proves: the body
# spawns two blocks from the face, inside the reach `board.rs` measures.
DEFAULT_SPAWN = "31,21"
# A day of 600 real seconds makes an hour twenty-five seconds, so the
# wire's six hours are two and a half minutes of real time — longer than
# the browser's boot, which is what makes the "before" picture honest —
# and the shot still stands in daylight (the arrival lands at hour 17,
# before night at 18).
DAY_LENGTH = "600"
# The hour the wire's messages land: sent at 11, six hours of travel.
ARRIVAL_HOUR = 17.0


def get(url):
    with urllib.request.urlopen(url, timeout=5) as response:
        return json.loads(response.read())


def port_free(port):
    """True when nothing is listening on the port. A bind probe, not an
    HTTP probe: a stranger's server answers HTTP too, and a proof that
    trusted it once tested another session's server instead of its own.
    Refuse to run on a taken port instead."""
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as probe:
        probe.settimeout(0.5)
        return probe.connect_ex(("127.0.0.1", port)) != 0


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
    """One westworld server on a throwaway root of symlinks, so every run
    seeds a fresh board and wire and the proof can read both files."""

    def __init__(self, port, root, spawn, *flags):
        if not port_free(port):
            raise SystemExit(
                f"port {port} is already in use — refusing to test a "
                f"stranger's server; pass a different --base-port"
            )
        self.port = port
        self.root = root
        self.log = open(f"/tmp/westworld-wire-{port}.log", "wb")
        self.proc = subprocess.Popen(
            [SERVER, "--port", str(port), "--root", str(root),
             "--spawn", spawn, "--hour", "11", "--day-length", DAY_LENGTH,
             *flags],
            stdout=self.log,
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
        self.log.close()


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
    deadline = time.time() + timeout
    while time.time() < deadline:
        s = hud_state(page)
        if s.get("panel") == name:
            return s
        time.sleep(0.1)
    return hud_state(page)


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
                stamp: el.querySelector('.pstamp')?.textContent ?? null,
                hover: el.title,
            })),
        })"""
    )


def wait_board_dom(page, expect_cards, timeout=15.0):
    """Wait until the page has drawn `expect_cards` cards — the panel's
    state flips when the server's answer lands, and the frame loop draws it
    a frame or three later (D127's lesson)."""
    deadline = time.time() + timeout
    dom = board_dom(page)
    while time.time() < deadline and (not dom["visible"] or len(dom["cards"]) != expect_cards):
        time.sleep(0.1)
        dom = board_dom(page)
    return dom


def open_board_and_wait(page, expect_cards, timeout=15.0):
    page.evaluate("() => window.__westworld.open_board()")
    state = wait_panel(page, "board", timeout)
    if state.get("panel") != "board":
        return state, None
    return state, wait_board_dom(page, expect_cards, timeout)


def railhead_cards(dom):
    """The cards that came by the wire. The card's face carries the owner
    and the words; the place — "the railhead" — rides the card's hover
    title, which is where the server's `place` field lands on the page.
    (Whether the card's *face* should wear the place is decision #5's
    visibility question, Kyle's — this proof reads what is there.)"""
    return [
        c for c in dom["cards"]
        if "railhead" in (c.get("hover") or "")
        or "railhead" in (c["meta"] or "")
        or "railhead" in (c["body"] or "")
    ]


def run(args, report, failures):
    root = tempfile.mkdtemp(prefix="westworld-wire-")
    repo = os.path.abspath(".")
    os.symlink(os.path.join(repo, "assets"), os.path.join(root, "assets"))
    os.symlink(os.path.join(repo, "target"), os.path.join(root, "target"))
    report["root"] = root

    port = args.base_port
    server = Server(port, root, args.spawn)
    servers = [server]
    try:
        server.wait()
        wire_path = os.path.join(root, ".world", "wire.json")
        board_path = os.path.join(root, ".world", "board.json")
        if not os.path.exists(wire_path):
            failures.append("the server seeded no wire file")
            return 1
        with open(wire_path) as f:
            seeded = json.load(f)
        report["wire_file_seeded"] = {
            "messages": len(seeded["messages"]),
            "kinds": sorted(m["kind"] for m in seeded["messages"]),
            "in_flight": sum(1 for m in seeded["messages"] if not m["delivered"]),
        }
        if len(seeded["messages"]) != 2:
            failures.append(f"the wire seeded {len(seeded['messages'])} messages, not two")
        if any(m["delivered"] for m in seeded["messages"]):
            failures.append("the wire seeded a message already delivered")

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

            # ---- the body at the board's face, the board in the world.
            page = browser.new_page(viewport={"width": args.width, "height": args.height})
            watch(page)
            page.goto(f"http://localhost:{port}/?edit=0&reconcile=0")
            state = wait_ready(page)
            client = state["client"]
            report["joined"] = {"client": client, "position": state["position"]}
            edits_before = get(f"http://localhost:{port}/edits")["revision"]

            page.evaluate("() => window.__westworld.teleport(34.5, 64.0, 21.5)")
            time.sleep(0.4)
            page.click("#play")
            deadline = time.time() + 3.0
            while time.time() < deadline:
                if page.evaluate("() => document.pointerLockElement !== null"):
                    break
                time.sleep(0.05)
            page.evaluate("() => window.__westworld.set_look(1.5708, 0.0)")
            time.sleep(0.6)
            page.screenshot(path=f"{args.out}-00-world.png")

            # The wire's journey is longer than the boot: if the clock is
            # already near the arrival hour, the "before" picture would be
            # a lie. Fail fast with the number that says so.
            hour_boot = (hud_state(page).get("clock") or {}).get("hour")
            report["hour_at_boot"] = hour_boot
            if hour_boot is not None and hour_boot >= ARRIVAL_HOUR - 0.5:
                failures.append(
                    f"the browser booted at hour {hour_boot}, past the wire's "
                    f"journey — pass a longer --day-length"
                )
                return 1

            # ---- the board before the wire: the town's own eight, and no
            # card from the railhead. The read is the server's delivery
            # point, and the wire is not early.
            read_before = get(f"http://localhost:{port}/board?client={client}")
            report["board_before"] = {"postings": len(read_before["postings"])}
            if len(read_before["postings"]) != 8:
                failures.append(
                    f"the board read {len(read_before['postings'])} postings before the wire, not eight"
                )
            if any("railhead" in p["place"] for p in read_before["postings"]):
                failures.append("the wire landed early — a railhead card is up before its hour")
            state, dom = open_board_and_wait(page, 8)
            if dom is None:
                failures.append(f"the board did not open: refusal {state.get('board_refusal')!r}")
                return 1
            page.screenshot(path=f"{args.out}-01-before.png")
            report["before_cards"] = len(dom["cards"])

            # ---- the world keeps running: the clock advances while we
            # wait for the wire's six hours (a fast day: ten real seconds
            # to the hour). The wire's arrival is the server's event.
            hour_before = (hud_state(page).get("clock") or {}).get("hour")
            page.keyboard.press("Escape")
            time.sleep(0.3)
            deadline = time.time() + 240.0
            arrived = None
            while time.time() < deadline:
                read = get(f"http://localhost:{port}/board?client={client}")
                if len(read["postings"]) == 10:
                    arrived = read
                    break
                time.sleep(2.0)
            if arrived is None:
                failures.append("the wire never landed — the board still holds eight postings")
                return 1
            hour_after = (hud_state(page).get("clock") or {}).get("hour")
            report["clock_while_waiting"] = {"before": hour_before, "after": hour_after}
            if hour_before is None or hour_after is None or hour_after <= hour_before:
                failures.append(
                    f"the world's clock did not advance while the wire travelled "
                    f"({hour_before} -> {hour_after})"
                )
            report["board_after_arrival"] = {
                "postings": len(arrived["postings"]),
                "railhead": [
                    {"kind": p["kind"], "title": p["title"], "place": p["place"]}
                    for p in arrived["postings"] if p["place"] == "the railhead"
                ],
            }
            # The price moved: three bits, up from the board's own two.
            prices = [p for p in arrived["postings"] if p["kind"] == "price"]
            if not any("three bits" in p["reward"] or "three bits" in p["title"] for p in prices):
                failures.append(f"the wire's price did not move: {prices!r}")
            # Both files hold the landing, written before the answer (D35).
            with open(wire_path) as f:
                wire_disk = json.load(f)
            report["wire_file_after_landing"] = {
                "delivered": sum(1 for m in wire_disk["messages"] if m["delivered"]),
            }
            if not all(m["delivered"] for m in wire_disk["messages"]):
                failures.append("the wire's file does not hold the landing")
            with open(board_path) as f:
                board_disk = json.load(f)
            if len(board_disk["postings"]) != 10:
                failures.append(
                    f"the board's file holds {len(board_disk['postings'])} postings, not ten"
                )

            # ---- the landing on the page: ten cards, two from the
            # railhead, every word the server's.
            page.keyboard.press("n")
            state, dom = open_board_and_wait(page, 10)
            if dom is None:
                failures.append(f"the board did not reopen: refusal {state.get('board_refusal')!r}")
                return 1
            rail = railhead_cards(dom)
            report["arrived_cards"] = {
                "cards": len(dom["cards"]),
                "railhead": [c["title"] for c in rail],
            }
            if len(rail) != 2:
                failures.append(
                    f"{len(rail)} of 10 cards carry the railhead, not two"
                )
            titles = [c["title"] for c in rail]
            if not any("three bits" in t for t in titles):
                failures.append(f"the moved price is not on the board: {titles!r}")
            if not any("scrip" in t for t in titles):
                failures.append(f"the rumour is not on the board: {titles!r}")
            # The panel's list scrolls when it overflows, and the wire's
            # cards land at the end of it — the picture has to show the
            # landing, so the last card is scrolled into view before the
            # shot (a screenshot of the fixed state proves nothing: the
            # cards above are the town's own six).
            page.evaluate(
                "() => { const l = document.getElementById('board-list');"
                " l.scrollTop = l.scrollHeight; }"
            )
            time.sleep(0.4)
            page.screenshot(path=f"{args.out}-02-arrived.png")

            # ---- the memory: the server restarts, and the landing is not
            # posted twice — the delivered flag is the wire's memory.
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
            _, dom3 = open_board_and_wait(page3, 10)
            if dom3 is None or len(dom3["cards"]) != 10:
                got = len(dom3["cards"]) if dom3 else "no panel"
                failures.append(
                    f"the board after the restart holds {got} cards — the landing was "
                    f"posted twice or lost"
                )
            page3.evaluate(
                "() => { const l = document.getElementById('board-list');"
                " l.scrollTop = l.scrollHeight; }"
            )
            time.sleep(0.4)
            page3.screenshot(path=f"{args.out}-03-persistent.png")
            page3.close()
            browser.close()

        # ---- the negative control (D38): no town, no board, no wire.
        bare = Server(port + 1, repo, args.spawn, "--no-world", "--no-town")
        servers.append(bare)
        bare.wait()
        request = urllib.request.Request(
            f"http://localhost:{port + 1}/join", data=b"{}", method="POST",
            headers={"Content-Type": "application/json"},
        )
        with urllib.request.urlopen(request, timeout=5) as response:
            client2 = json.loads(response.read())["client"]
        try:
            get(f"http://localhost:{port + 1}/board?client={client2}")
            failures.append("a country with no town answered a board")
        except urllib.error.HTTPError as e:
            report["no_town"] = {
                "status": e.code,
                "why": e.read().decode(errors="replace")[:120],
            }
            if e.code != 400 or "no town board" not in report["no_town"]["why"]:
                failures.append(f"the no-town country refused wrongly: {report['no_town']}")
        bare.stop()
        with open(f"/tmp/westworld-wire-{port + 1}.log") as f:
            bare_log = f.read()
        report["no_town_wire"] = "wire         none" in bare_log
        if "wire         none" not in bare_log:
            failures.append("the no-town server did not print 'wire none'")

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
    parser.add_argument("--base-port", type=int, default=8410)
    parser.add_argument("--out", default="docs/proofs/wire")
    parser.add_argument("--report", default=None)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    parser.add_argument("--spawn", default=DEFAULT_SPAWN)
    args = parser.parse_args()

    port = args.base_port
    if listening(port):
        print(f"something already answers on {port}", file=sys.stderr)
        return 1

    report: dict = {"stage": "wire", "port": port, "spawn": args.spawn}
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
        "OK: the wire carried a price and a rumour to the town's board, "
        "the files remember the landing, and the restart did not post it twice"
    )
    return rc


if __name__ == "__main__":
    sys.exit(main())
