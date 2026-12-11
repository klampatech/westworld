#!/usr/bin/env python3
"""Phase 2, F2, proved: jobs that pay — the board's postings become
contracts, the server tracks the objective, completing it pays money into
the purse, and the posting leaves the open board.

One town, one body, seven server phases — and the body's name is the
browser's own (localStorage), so the purse and the job ride the player
book across every restart exactly as a person's would:

  * the board's menu (phase 1, at the board): eight cards, three of them
    jobs — one per objective kind — and the take is a contract: taking the
    kill job and reaching for a second is refused **by name** ("you are
    already working ...");
  * the kill that pays (phase 2, in the country): the job survives the
    restart with its taker's name on it; the body walks the herd and lands
    two kills; the count met, the settle pays **20 coins into the purse**
    and the board file holds the completed job — written down before the
    next answer reported it (D35);
  * the paid stamp (phase 3, at the board): the kill job's card wears the
    paid stamp and its money, and the deliver job is taken;
  * the delivery that pays (phase 4, at the store): the two sides of meat
    the hunt left are sold to the smokehouse — a delivery is a hand-in at
    the town's counter — the job's count met, the settle pays **16 coins**;
  * the reach that pays (phases 5–6, the board and the tower): the reach
    job is taken at the board, and the body spawned at the water tower's
    own middle is measured by the server against where **it** says the body
    is (D32) — the settle pays **10 coins**;
  * the whole loop closed (phase 7, at the board): all three job cards wear
    the paid stamp, the purse holds every coin the town owed, the edit log
    is the same records before and after (D38), and the console stayed
    clean.

    python3 tools/proofs/jobs.py --base-port 8470 \
        --out docs/proofs/jobs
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

# The boardwalk at the board's face (the board proof's own spawn).
BOARD_SPAWN = "31,21"
# The forecourt at the store's counter (the shop proof's own spawn).
STORE_SPAWN = "26,38"
# The water tower's own middle — the reach job's place.
TOWER_SPAWN = "34,93"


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
    HTTP probe: a stranger's server answers HTTP too. Refuse to run on a
    taken port instead."""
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
    """One westworld server over a throwaway root of symlinks — every phase
    restarts it on the same `.world/`, which is the point: the player book
    and the board file carry the purse and the job across the restart the
    way they carry it across a person's day."""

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
            stdout=open(f"/tmp/westworld-jobs-{port}.log", "wb"),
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
    deadline = time.time() + timeout
    while time.time() < deadline:
        if hud_state(page).get("panel") == name:
            return hud_state(page)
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
                meta: el.querySelector('.pmeta')?.textContent ?? null,
                take: el.querySelector('.ptake')?.textContent ?? null,
                stamp: el.querySelector('.pstamp')?.textContent ?? null,
            })),
            note: document.getElementById('note').textContent,
            note_hidden: document.getElementById('note').classList.contains('hidden'),
        })"""
    )


def wait_board_dom(page, timeout=10.0):
    deadline = time.time() + timeout
    dom = board_dom(page)
    while time.time() < deadline and (not dom["visible"] or not dom["cards"]):
        time.sleep(0.1)
        dom = board_dom(page)
    return dom


def card_of(dom, title_start):
    for c in dom["cards"]:
        if (c["title"] or "").startswith(title_start):
            return c
    return None


def click_take(page, title_start):
    """Click the take button on the card whose title starts with
    `title_start` — the screen driven the way a person drives it."""
    return page.evaluate(
        """(title) => {
            const rows = Array.from(document.querySelectorAll('#board-list .pcard'));
            const card = rows.find(el =>
                (el.querySelector('.ptitle')?.textContent || '').startsWith(title));
            if (!card) return "no card";
            const btn = card.querySelector('.ptake');
            if (!btn) return "no button";
            btn.click();
            return "clicked";
        }""",
        title_start,
    )


def player_id(page):
    return page.evaluate("() => localStorage.getItem('westworld.player')")


def board_of(root):
    with open(os.path.join(root, ".world", "board.json")) as f:
        return json.load(f)


def job_of(board, title_start):
    for p in board["postings"]:
        if p["title"].startswith(title_start):
            return p
    return None


def purse_of(port, client):
    survival = get(f"http://localhost:{port}/survival?client={client}")
    for entry in survival.get("pack", []):
        if entry.get("name") == "coin":
            return entry.get("count", 0)
    return 0


def pack_of(port, client, name):
    survival = get(f"http://localhost:{port}/survival?client={client}")
    for entry in survival.get("pack", []):
        if entry.get("name") == name:
            return entry.get("count", 0)
    return 0


def wait_purse(port, client, want, timeout=15.0):
    deadline = time.time() + timeout
    got = purse_of(port, client)
    while time.time() < deadline and got != want:
        time.sleep(0.25)
        got = purse_of(port, client)
    return got


def run(args, report, failures):
    root = tempfile.mkdtemp(prefix="westworld-jobs-")
    repo = os.path.abspath(".")
    os.symlink(os.path.join(repo, "assets"), os.path.join(root, "assets"))
    os.symlink(os.path.join(repo, "target"), os.path.join(root, "target"))
    report["root"] = root

    port = args.base_port
    server = Server(port, root, BOARD_SPAWN)
    servers = [server]
    # The restart windows: the page is open across each swap, and its own
    # polls answer ERR_CONNECTION_REFUSED — or ERR_CONNECTION_RESET, the
    # other shape of the same gap, when the close lands mid-poll — for the
    # gap: by design, the 400 convention's shape. The console check fails
    # on anything the windows do not explain.
    windows: list[tuple[float, float]] = []

    try:
        server.wait()
        board_path = os.path.join(root, ".world", "board.json")
        if not os.path.exists(board_path):
            failures.append("the server seeded no board file")
            return 1

        with sync_playwright() as p:
            browser = p.chromium.launch(args=ARGS)
            console: list[tuple[float, str]] = []

            def watch(page):
                page.on(
                    "console",
                    lambda m: console.append((time.time(), m.text))
                    if m.type == "error" and "400" not in m.text
                    else None,
                )

            page = browser.new_page(viewport={"width": args.width, "height": args.height})
            watch(page)
            page.goto(f"http://localhost:{port}/?edit=0&reconcile=0")
            state = wait_ready(page)
            client = state["client"]
            pid = player_id(page)
            report["joined"] = {"client": client, "player": pid}
            if not pid:
                failures.append("the browser kept no player token — the book cannot answer")
                return 1
            edits_before = get(f"http://localhost:{port}/edits")["revision"]
            page.click("#play")
            time.sleep(0.3)

            # ---- phase 1: the board's menu, and the take is a contract.
            page.evaluate("() => window.__westworld.open_board()")
            wait_panel(page, "board")
            dom = wait_board_dom(page)
            report["phase1"] = {"cards": len(dom["cards"])}
            if len(dom["cards"]) != 8:
                failures.append(f"the board drew {len(dom['cards'])} cards, not eight")
            jobs = [c for c in dom["cards"] if c["kind"] == "job"]
            if len(jobs) != 3:
                failures.append(f"{len(jobs)} job cards, not three — one per objective kind")
            # The purse starts where F1 said it starts.
            purse0 = purse_of(port, client)
            report["phase1"]["purse"] = purse0
            if purse0 != 10:
                failures.append(f"the purse is not the starting purse: {purse0}")
            # Take the kill job.
            result = click_take(page, "The Bar-X wants two head")
            if result != "clicked":
                failures.append(f"the kill job's take button would not click: {result}")
            deadline = time.time() + 5.0
            while time.time() < deadline:
                dom = board_dom(page)
                c = card_of(dom, "The Bar-X")
                if c and c["stamp"] == "taken":
                    break
                time.sleep(0.2)
            c = card_of(dom, "The Bar-X")
            report["phase1"]["kill_job"] = {"stamp": c and c["stamp"], "meta": c and c["meta"]}
            if not c or c["stamp"] != "taken":
                failures.append(f"the kill job did not take: {c}")
            # A second job is refused by name.
            result = click_take(page, "The smokehouse")
            if result != "clicked":
                failures.append(f"the deliver job's take button would not click: {result}")
            deadline = time.time() + 5.0
            refusal = ""
            while time.time() < deadline:
                s = hud_state(page)
                if s.get("board_refusal"):
                    refusal = s["board_refusal"]
                    break
                time.sleep(0.2)
            report["phase1"]["second_job_refusal"] = refusal
            if "already working" not in refusal:
                failures.append(f"the second job was not refused by name: {refusal!r}")
            page.screenshot(path=f"{args.out}-01-taken.png")
            # The herd's first animal's cell — phase 2 spawns beside it.
            entities = get(f"http://localhost:{port}/entities")
            animals = entities.get("animals", [])
            if not animals:
                failures.append("the country published no herd")
                return 1
            a0 = animals[0]["position"]
            herd_spawn = f"{int(a0[0])},{int(a0[2])}"
            report["phase1"]["herd_spawn"] = herd_spawn

            def restart(spawn, label):
                # The reload is a new session on the server's books: the
                # page joins again and is given a new client id — the
                # player's name (the book's key) is the browser's own and
                # does not change, which is the whole point. The proof
                # carries the new client id forward, the way a person's
                # tab does.
                nonlocal server, client
                windows.append((time.time(), 0.0))
                server.stop()
                server = Server(port, root, spawn)
                servers.append(server)
                server.wait()
                windows[-1] = (windows[-1][0], time.time())
                page.reload()
                state = wait_ready(page)
                client = state["client"]
                page.click("#play")
                time.sleep(0.3)
                report.setdefault("phases", {})[label] = {
                    "spawn": spawn, "client": client}

            # ---- phase 2: the kill that pays.
            restart(herd_spawn, "phase2_herd")
            board = board_of(root)
            kill_job = job_of(board, "The Bar-X")
            report["phases"]["phase2_herd"]["job_after_restart"] = {
                "status": kill_job["status"],
                "taken_by": kill_job["taken_by"],
                "progress": kill_job["progress"],
            }
            if kill_job["status"] != "taken" or kill_job["taken_by"] != pid:
                failures.append(
                    f"the job did not ride the restart: {kill_job['status']} by {kill_job['taken_by']}"
                )
            # Walk the herd and land two kills — the walk is the proof's
            # own (hunt.py's loop): aim at the nearest animal, walk to it,
            # and let the server decide the swing.
            page.mouse.click(args.width // 2, args.height // 2)
            deadline = time.time() + 10.0
            while time.time() < deadline and not hud_state(page).get("locked"):
                time.sleep(0.1)
            kills = 0
            deadline = time.time() + 120.0
            last_nearest = None
            while time.time() < deadline and kills < 2:
                published = json.loads(page.evaluate("() => window.__westworld.animals()"))
                if not published:
                    break
                s = hud_state(page)
                nearest = min(
                    published,
                    key=lambda a: (a["position"][0] - s["position"][0]) ** 2
                    + (a["position"][2] - s["position"][2]) ** 2,
                )
                last_nearest = nearest
                dx = nearest["position"][0] - s["position"][0]
                dz = nearest["position"][2] - s["position"][2]
                yaw = math.atan2(-dx, -dz)
                page.evaluate("([y, pt]) => window.__westworld.set_look(y, pt)", [yaw, 0.0])
                page.keyboard.down("KeyW")
                arrived = False
                walk_deadline = time.time() + 20.0
                while time.time() < walk_deadline:
                    st = hud_state(page)
                    na = st.get("nearest_animal")
                    if na and na["distance"] <= 2.5:
                        arrived = True
                        break
                    time.sleep(0.1)
                page.keyboard.up("KeyW")
                if not arrived:
                    continue
                code, body = post(f"http://localhost:{port}/hit", {"client": client})
                if code == 200:
                    kills += 1
                else:
                    report["phases"]["phase2_herd"].setdefault(
                        "hit_refusals", []
                    ).append({"code": code, "why": body})
                time.sleep(0.3)
            report["phases"]["phase2_herd"]["kills"] = kills
            report["phases"]["phase2_herd"]["last_nearest"] = last_nearest
            if kills < 2:
                failures.append(f"only {kills} kills landed — the job needs two")
            # The settle pays: the purse holds 20 more, the board holds the
            # completed job — written down before the next answer (D35).
            purse1 = wait_purse(port, client, 30)
            report["phases"]["phase2_herd"]["purse"] = purse1
            if purse1 != 30:
                failures.append(f"the kill job did not pay: purse {purse1}, not 30")
            board = board_of(root)
            kill_job = job_of(board, "The Bar-X")
            report["phases"]["phase2_herd"]["job"] = {
                "status": kill_job["status"],
                "progress": kill_job["progress"],
            }
            if kill_job["status"] != "completed" or kill_job["progress"] != 2:
                failures.append(f"the kill job is not completed on the board: {kill_job}")
            if pack_of(port, client, "raw_meat") != 2:
                failures.append("the hunt left no meat for the delivery")
            page.screenshot(path=f"{args.out}-02-hunt.png")

            # ---- phase 3: the paid stamp, and the deliver job is taken.
            restart(BOARD_SPAWN, "phase3_board")
            page.evaluate("() => window.__westworld.open_board()")
            wait_panel(page, "board")
            dom = wait_board_dom(page)
            c = card_of(dom, "The Bar-X")
            report["phases"]["phase3_board"]["kill_card"] = {
                "stamp": c and c["stamp"], "meta": c and c["meta"]}
            if not c or c["stamp"] != "paid" or "paid 20 coins" not in (c["meta"] or ""):
                failures.append(f"the kill job's card does not wear the paid stamp: {c}")
            result = click_take(page, "The smokehouse")
            if result != "clicked":
                failures.append(f"the deliver job's take button would not click: {result}")
            deadline = time.time() + 5.0
            while time.time() < deadline:
                dom = board_dom(page)
                c = card_of(dom, "The smokehouse")
                if c and c["stamp"] == "taken":
                    break
                time.sleep(0.2)
            c = card_of(dom, "The smokehouse")
            if not c or c["stamp"] != "taken":
                failures.append(f"the deliver job did not take: {c}")
            page.screenshot(path=f"{args.out}-03-paid.png")

            # ---- phase 4: the delivery that pays.
            restart(STORE_SPAWN, "phase4_store")
            if pack_of(port, client, "raw_meat") != 2:
                failures.append("the meat did not ride the restart into the store")
            page.evaluate("() => window.__westworld.open_shop()")
            wait_panel(page, "shop")
            deadline = time.time() + 5.0
            while time.time() < deadline:
                purse_el = page.evaluate(
                    "() => document.getElementById('shop-purse').textContent")
                if "30" in purse_el:
                    break
                time.sleep(0.2)
            # The store's own buying price for meat, read from the list.
            shop = get(f"http://localhost:{port}/shop?client={client}")
            meat_row = next((r for r in shop["rows"] if r["name"] == "raw_meat"), None)
            if not meat_row:
                failures.append("the store does not buy meat")
                return 1
            buy = meat_row["buy"]
            # Sell both sides — the screen driven the way a person drives it.
            for i in range(2):
                result = page.evaluate(
                    """() => {
                        const rows = Array.from(document.querySelectorAll('#shop-list .srow'));
                        const row = rows.find(r =>
                            (r.querySelector('.sname')?.textContent || '') === 'raw meat');
                        if (!row) return "no row";
                        const btn = Array.from(row.querySelectorAll('.sbtn'))
                            .find(b => b.textContent === 'sell');
                        if (!btn) return "no button";
                        if (btn.disabled) return "disabled";
                        btn.click();
                        return "clicked";
                    }"""
                )
                if result != "clicked":
                    # The pack arrives in the next survival poll; wait for
                    # the button, as the shop proof does.
                    deadline = time.time() + 8.0
                    while time.time() < deadline and result != "clicked":
                        time.sleep(0.25)
                        result = page.evaluate(
                            """() => {
                                const rows = Array.from(document.querySelectorAll('#shop-list .srow'));
                                const row = rows.find(r =>
                                    (r.querySelector('.sname')?.textContent || '') === 'raw meat');
                                if (!row) return "no row";
                                const btn = Array.from(row.querySelectorAll('.sbtn'))
                                    .find(b => b.textContent === 'sell');
                                if (!btn) return "no button";
                                if (btn.disabled) return "disabled";
                                btn.click();
                                return "clicked";
                            }"""
                        )
                    if result != "clicked":
                        failures.append(f"the meat would not sell: {result}")
                        break
                time.sleep(0.8)
            # The settle pays the job's wage on top of the store's price.
            want = 30 + 2 * buy + 16
            purse2 = wait_purse(port, client, want)
            report["phases"]["phase4_store"] = {
                "buy_price": buy, "purse": purse2, "want": want}
            if purse2 != want:
                failures.append(f"the delivery did not pay: purse {purse2}, not {want}")
            board = board_of(root)
            deliver_job = job_of(board, "The smokehouse")
            if deliver_job["status"] != "completed" or deliver_job["progress"] != 2:
                failures.append(f"the deliver job is not completed: {deliver_job}")
            page.screenshot(path=f"{args.out}-04-store.png")

            # ---- phase 5: the reach job is taken at the board.
            restart(BOARD_SPAWN, "phase5_board")
            page.evaluate("() => window.__westworld.open_board()")
            wait_panel(page, "board")
            dom = wait_board_dom(page)
            c = card_of(dom, "The smokehouse")
            if not c or c["stamp"] != "paid":
                failures.append(f"the deliver job's card does not wear the paid stamp: {c}")
            result = click_take(page, "The tower's tank")
            if result != "clicked":
                failures.append(f"the reach job's take button would not click: {result}")
            deadline = time.time() + 5.0
            while time.time() < deadline:
                dom = board_dom(page)
                c = card_of(dom, "The tower's tank")
                if c and c["stamp"] == "taken":
                    break
                time.sleep(0.2)
            c = card_of(dom, "The tower's tank")
            if not c or c["stamp"] != "taken":
                failures.append(f"the reach job did not take: {c}")

            # ---- phase 6: the reach that pays — the server measures the
            # body against where it says the body is (D32).
            restart(TOWER_SPAWN, "phase6_tower")
            page.evaluate("() => window.__westworld.set_look(1.5708, 0.5)")
            time.sleep(0.5)
            want = 30 + 2 * buy + 16 + 10
            purse3 = wait_purse(port, client, want)
            report["phases"]["phase6_tower"] = {"purse": purse3, "want": want}
            if purse3 != want:
                failures.append(f"the reach job did not pay: purse {purse3}, not {want}")
            board = board_of(root)
            reach_job = job_of(board, "The tower's tank")
            if reach_job["status"] != "completed" or reach_job["progress"] != 1:
                failures.append(f"the reach job is not completed: {reach_job}")
            page.screenshot(path=f"{args.out}-05-tower.png")

            # ---- phase 7: the whole loop closed, at the board.
            restart(BOARD_SPAWN, "phase7_board")
            page.evaluate("() => window.__westworld.open_board()")
            wait_panel(page, "board")
            dom = wait_board_dom(page)
            stamps = {}
            for title in ("The Bar-X", "The smokehouse", "The tower's tank"):
                c = card_of(dom, title)
                stamps[title] = {"stamp": c and c["stamp"], "meta": c and c["meta"]}
            report["phase7"] = {"stamps": stamps, "purse": purse_of(port, client)}
            for title, s in stamps.items():
                if s["stamp"] != "paid":
                    failures.append(f"{title}'s card does not wear the paid stamp: {s}")
            if report["phase7"]["purse"] != want:
                failures.append(
                    f"the purse is not the whole town's debt: {report['phase7']['purse']} != {want}"
                )
            page.screenshot(path=f"{args.out}-06-all-paid.png")

            # The capture held the world, and the console stayed clean.
            edits_after = get(f"http://localhost:{port}/edits")["revision"]
            report["edits"] = {"before": edits_before, "after": edits_after}
            if edits_before != edits_after:
                failures.append(
                    f"the proof changed the world: {edits_before} -> {edits_after}")
            real_errors = [
                text for (t, text) in console
                if not any(
                    any(
                        shape in text
                        for shape in ("ERR_CONNECTION_REFUSED", "ERR_CONNECTION_RESET")
                    )
                    and t0 - 1.0 <= t <= t1 + 2.0
                    for (t0, t1) in windows
                )
            ]
            report["console_errors"] = [text for (_, text) in console]
            if real_errors:
                failures.append(f"the console carried errors: {real_errors[:3]}")
            browser.close()
    finally:
        for s in servers:
            try:
                s.stop()
            except Exception:
                pass
        shutil.rmtree(root, ignore_errors=True)
    return 1 if failures else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base-port", type=int, default=8470)
    parser.add_argument("--out", default="docs/proofs/jobs")
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    parser.add_argument("--report", default="/tmp/westworld-jobs.json")
    args = parser.parse_args()

    os.makedirs(os.path.dirname(args.out) or ".", exist_ok=True)
    report: dict = {}
    failures: list[str] = []
    code = run(args, report, failures)
    report["failures"] = failures
    with open(args.report, "w") as f:
        json.dump(report, f, indent=2)
    print(json.dumps(report, indent=2))
    if failures:
        print(f"\nFAILED: {len(failures)}", file=sys.stderr)
        for f_ in failures:
            print(f"  - {f_}", file=sys.stderr)
    else:
        print("\nall checks passed", file=sys.stderr)
    return code


if __name__ == "__main__":
    sys.exit(main())
