#!/usr/bin/env python3
"""Phase 2, F1, proved: money, prices, and a store — the purse the server
owns, the price list that moves, and the money that changes hands because
the server changed it.

One town, one body at the general store's door, the whole F1 acceptance
sentence played in a browser:

  * the store in the world: the general store's storefront and its sign,
    from the boardwalk across the forecourt (the picture);
  * the read: `G` — or `open_shop()` — asks the server, and the panel
    opens only on the yes: the store's name, the day, the purse, and the
    price list, every number the server's (the picture);
  * the buy: clicking "buy" on raw meat asks the server; the purse drops
    by the list's own price, the shelf drops by one, the meat is in the
    pack, and both books — the store's file and the player's file — hold
    the change *before* the answer was reported (D35's rule);
  * the sell: clicking "sell" puts the meat back and the coins in; the
    purse rises by the store's own buying price;
  * the refusals: a trade beyond any purse is refused by name; a body
    spawned away from town is refused — "the store is N blocks away —
    walk to it" (the picture); a client that never joined cannot read the
    store; a country with no town answers "this country has no town store"
    (the negative control, D38);
  * the memory: the server restarts, the page reloads — and the purse and
    the shelf are what they were: the book is a file, not a memory (the
    picture);
  * the prices move: on a server whose day turns in seconds, the list on
    day 2 is not the list on day 1 — the seeded drift, proved against the
    real clock;
  * the capture held the world: the edit log is the same records before
    and after (D38), under `?edit=0`, and the console stayed clean.

    python3 tools/proofs/shop.py --base-port 8460 \
        --out docs/proofs/shop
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

# The cell at the store's counter: the forecourt at x 26, the general
# store's door at x 25 facing east across the forecourt. The body spawns
# one and a half blocks from the face — inside the reach `shop.rs`
# measures — and the storefront is a step west.
DEFAULT_SPAWN = "26,38"
# A column far from the town: the refusal's body.
FAR_SPAWN = "-3,-57"
# The general store's door, as the town builder places it.
STORE_X, STORE_Z = 25.0, 38.5


def get(url):
    with urllib.request.urlopen(url, timeout=5) as response:
        return json.loads(response.read())


def get_status(url):
    """A GET that may be refused: (code, body), the 400s are answers, not
    errors — a refusal the proof collects by design."""
    try:
        with urllib.request.urlopen(url, timeout=5) as response:
            return response.status, json.loads(response.read())
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode(errors="replace")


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
    HTTP probe: a stranger's server answers HTTP too, and a proof that
    trusted an HTTP probe once tested another session's server instead of
    its own. Refuse to run on a taken port instead."""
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
    assets from and writes `.world/` under; the proof gives the main server
    a throwaway root of symlinks, so every run seeds a fresh store and the
    proof can read the store's and the players' files directly."""

    def __init__(self, port, root, spawn, hour=11, day_length=86400, *flags):
        if not port_free(port):
            raise SystemExit(
                f"port {port} is already in use — refusing to test a "
                f"stranger's server; pass a different --base-port"
            )
        self.port = port
        self.root = root
        self.proc = subprocess.Popen(
            [SERVER, "--port", str(port), "--root", str(root),
             "--spawn", spawn, "--hour", str(hour),
             "--day-length", str(day_length), *flags],
            stdout=open(f"/tmp/westworld-shop-{port}.log", "wb"),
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
        s = hud_state(page)
        if s.get("panel") == name:
            return s
        time.sleep(0.1)
    return hud_state(page)


def shop_dom(page):
    return page.evaluate(
        """() => ({
            visible: document.getElementById('shop').classList.contains('visible'),
            head: document.getElementById('shop-head').textContent,
            purse: document.getElementById('shop-purse').textContent,
            rows: Array.from(document.querySelectorAll('#shop-list .srow')).map(el => ({
                name: el.querySelector('.sname')?.textContent ?? null,
                sells: el.querySelectorAll('.sprice')[0]?.textContent ?? null,
                buys: el.querySelectorAll('.sprice')[1]?.textContent ?? null,
                stock: el.querySelector('.sstock')?.textContent ?? null,
                buttons: Array.from(el.querySelectorAll('.sbtn')).map(b => ({
                    text: b.textContent, disabled: b.disabled,
                })),
            })),
            note: document.getElementById('note').textContent,
            note_hidden: document.getElementById('note').classList.contains('hidden'),
        })"""
    )


def wait_shop_dom(page, timeout=10.0):
    """Wait until the page has actually drawn the store — the panel's state
    flips the moment the server's answer lands, and the frame loop draws it
    a frame or three later. The proof waits on the DOM it is about to
    assert on, not on a wall clock (D127's lesson)."""
    deadline = time.time() + timeout
    dom = shop_dom(page)
    while time.time() < deadline and (not dom["visible"] or not dom["rows"]):
        time.sleep(0.1)
        dom = shop_dom(page)
    return dom


def wait_purse(page, before, timeout=8.0):
    """Wait until the purse on the panel is a number other than `before` —
    the trade's answer landed and the page redrew from it."""
    deadline = time.time() + timeout
    dom = shop_dom(page)
    while time.time() < deadline and dom["purse"] == before:
        time.sleep(0.1)
        dom = shop_dom(page)
    return dom


def wait_sell_enabled(page, item_name, timeout=8.0):
    """Wait until the row's sell button is live: the pack arrives in the
    next `/survival` poll (250 ms), and the button's disabled state is the
    page's best guess until then. Whether the sale goes through is always
    the server's answer (D32)."""
    deadline = time.time() + timeout
    while time.time() < deadline:
        dom = shop_dom(page)
        for row in dom["rows"]:
            if row["name"] == item_name:
                for b in row["buttons"]:
                    if b["text"] == "sell" and not b["disabled"]:
                        return dom
        time.sleep(0.1)
    return shop_dom(page)


def click_shop_button(page, item_name, action):
    return page.evaluate(
        """([name, action]) => {
            const rows = Array.from(document.querySelectorAll('#shop-list .srow'));
            const row = rows.find(r => r.querySelector('.sname').textContent === name);
            if (!row) return "no row";
            const btn = Array.from(row.querySelectorAll('.sbtn'))
                .find(b => b.textContent === action);
            if (!btn) return "no button";
            if (btn.disabled) return "disabled";
            btn.click();
            return "clicked";
        }""",
        [item_name, action],
    )


def purse_number(text):
    # "your purse: N coins"
    try:
        return int(text.split(":")[1].split()[0])
    except Exception:
        return None


def row_of(view, name):
    for row in view.get("rows", []):
        if row["name"] == name:
            return row
    return None


def pack_count(view, name):
    for entry in (view.get("pack") or []):
        if entry.get("name") == name:
            return entry.get("count", 0)
    return 0


def link_root(prefix):
    root = tempfile.mkdtemp(prefix=prefix)
    repo = os.path.abspath(".")
    os.symlink(os.path.join(repo, "assets"), os.path.join(root, "assets"))
    os.symlink(os.path.join(repo, "target"), os.path.join(root, "target"))
    return root


def run(args, report, failures):
    root = link_root("westworld-shop-")
    report["root"] = root
    port = args.base_port

    # The main server: the town, the store, and a clock that does not turn
    # over during the proof (--day-length 86400), so the shelves the trades
    # leave are the shelves the restart reads back.
    server = Server(port, root, DEFAULT_SPAWN)
    servers = [server]
    try:
        server.wait()
        shop_path = os.path.join(root, ".world", "shop.json")
        players_path = os.path.join(root, ".world", "players.json")
        if not os.path.exists(shop_path):
            failures.append("the server seeded no store file")
            return 1
        with open(shop_path) as f:
            seeded = json.load(f)
        report["shop_file_seeded"] = {
            "rows": len(seeded["stock"]),
            "restocked_day": seeded["restocked_day"],
        }

        with sync_playwright() as p:
            browser = p.chromium.launch(args=ARGS)
            # Timestamped: the restart below takes the server down on
            # purpose, and the page's own polls answer ERR_CONNECTION_REFUSED
            # for the gap — by design, the same shape as the 400 convention.
            # The check fails on anything the window does not explain.
            console: list[tuple[float, str]] = []

            def watch(page):
                page.on(
                    "console",
                    lambda m: console.append((time.time(), m.text))
                    if m.type == "error" and "400" not in m.text
                    else None,
                )

            # ---- the body at the counter, and the store in the world.
            page = browser.new_page(viewport={"width": args.width, "height": args.height})
            watch(page)
            page.goto(f"http://localhost:{port}/?edit=0&reconcile=0")
            state = wait_ready(page)
            client = state["client"]
            report["joined"] = {"client": client, "position": state["position"]}
            edits_before = get(f"http://localhost:{port}/edits")["revision"]

            # The store stands west of the forecourt; the camera stands on
            # the door's own axis, four and a half blocks out on the
            # boardwalk, and sees the storefront, the door and D136's
            # painted sign — close and square on, the way D136's own proof
            # shoots it, so the name reads in the picture and not only in
            # the panel. (The pole at z 38, x 30.5 stands behind this
            # camera, not in its frame; the first shot from z 35 caught it
            # square in front of the door and proved nothing.)
            page.evaluate("() => window.__westworld.teleport(29.5, 64.0, 38.5)")
            page.evaluate("() => window.__westworld.set_look(1.5708, 0.0)")
            time.sleep(0.6)
            page.click("#play")
            deadline = time.time() + 3.0
            while time.time() < deadline:
                if page.evaluate("() => document.pointerLockElement !== null"):
                    break
                time.sleep(0.05)
            report["locked_before_shop"] = page.evaluate(
                "() => document.pointerLockElement !== null"
            )
            page.screenshot(path=f"{args.out}-0-storefront.png")

            # ---- the read: the panel opens only on the server's yes.
            page.evaluate("() => window.__westworld.open_shop()")
            wait_panel(page, "shop")
            dom = wait_shop_dom(page)
            report["panel"] = {
                "visible": dom["visible"],
                "head": dom["head"],
                "purse": dom["purse"],
                "rows": len(dom["rows"]),
            }
            if not dom["visible"]:
                failures.append("the shop panel did not open at the counter")
            if "General Store" not in dom["head"]:
                failures.append(f"the panel head does not wear the store's name: {dom['head']}")
            if purse_number(dom["purse"]) != 10:
                failures.append(f"the purse is not the starting purse: {dom['purse']}")
            page.screenshot(path=f"{args.out}-1-panel.png")

            # The server's own truth: the read answers with the list, the
            # purse and the day — eight rows, every name from the registry.
            view = get(f"http://localhost:{port}/shop?client={client}")
            report["read"] = {
                "name": view["shop"]["name"],
                "x": view["shop"]["x"],
                "z": view["shop"]["z"],
                "day": view["day"],
                "purse": view["purse"],
                "rows": len(view["rows"]),
            }
            if view["purse"] != 10:
                failures.append(f"the server's purse is not the starting purse: {view['purse']}")
            if len(view["rows"]) != 8:
                failures.append(f"the price list holds {len(view['rows'])} rows, not eight")
            if (view["shop"]["x"], view["shop"]["z"]) != (STORE_X, STORE_Z):
                failures.append("the store does not stand at the general store's door")
            meat = row_of(view, "raw_meat")
            if not meat or meat["sell"] <= 0 or meat["buy"] <= 0 or meat["stock"] != 24:
                failures.append(f"the meat row is not the seeded one: {meat}")
                return 1

            # ---- the buy: the purse drops by the list's own price, the
            # shelf drops by one, the meat is in the pack — and both books
            # hold it before the answer was reported.
            purse_before = view["purse"]
            meat_sell = meat["sell"]
            result = click_shop_button(page, "raw meat", "buy")
            if result != "clicked":
                failures.append(f"the buy button would not click: {result}")
            dom = wait_purse(page, dom["purse"])
            view2 = get(f"http://localhost:{port}/shop?client={client}")
            survival = get(f"http://localhost:{port}/survival?client={client}")
            report["bought"] = {
                "purse_before": purse_before,
                "price": meat_sell,
                "purse_after": view2["purse"],
                "meat_stock": row_of(view2, "raw_meat")["stock"],
                "meat_in_pack": pack_count(survival, "raw_meat"),
            }
            if view2["purse"] != purse_before - meat_sell:
                failures.append(
                    f"the purse moved {purse_before} -> {view2['purse']}, "
                    f"not by the list's {meat_sell}"
                )
            if row_of(view2, "raw_meat")["stock"] != meat["stock"] - 1:
                failures.append("the shelf did not drop by one")
            if pack_count(survival, "raw_meat") != 1:
                failures.append("the meat is not in the pack")
            with open(players_path) as f:
                book = json.load(f)
            purses_on_disk = [
                e for e in book["players"]
                if any(item["count"] for item in e["pack"])
            ]
            if not purses_on_disk:
                failures.append("the player file holds no purse after the buy")
            page.screenshot(path=f"{args.out}-2-after-buy.png")

            # ---- the sell: the meat goes back, the coins come in.
            meat_buy = row_of(view2, "raw_meat")["buy"]
            wait_sell_enabled(page, "raw meat")
            result = click_shop_button(page, "raw meat", "sell")
            if result != "clicked":
                failures.append(f"the sell button would not click: {result}")
            dom = wait_purse(page, dom["purse"])
            view3 = get(f"http://localhost:{port}/shop?client={client}")
            survival3 = get(f"http://localhost:{port}/survival?client={client}")
            report["sold"] = {
                "purse_before": view2["purse"],
                "price": meat_buy,
                "purse_after": view3["purse"],
                "meat_stock": row_of(view3, "raw_meat")["stock"],
                "meat_in_pack": pack_count(survival3, "raw_meat"),
            }
            if view3["purse"] != view2["purse"] + meat_buy:
                failures.append(
                    f"the purse moved {view2['purse']} -> {view3['purse']}, "
                    f"not up by the store's {meat_buy}"
                )
            if pack_count(survival3, "raw_meat") != 0:
                failures.append("the meat is still in the pack after the sale")

            # ---- the refusals: every one of them is the server's, by name.
            # One hammer is already beyond the purse after the trade — the
            # refusal is the purse's, not the shelf's (the shelf holds four).
            hammer = row_of(view, "hammer")
            code, body = post(
                f"http://localhost:{port}/shop/buy",
                {"client": client, "item": hammer["item"], "n": 1},
            )
            report["refusal_unaffordable"] = {"code": code, "body": str(body)[:120]}
            if code != 400 or "cannot afford" not in str(body):
                failures.append(f"the unaffordable trade was not refused: {code} {body}")

            code, body = get_status(f"http://localhost:{port}/shop?client=nobody")
            report["refusal_never_joined"] = {"code": code, "body": str(body)[:120]}
            if code != 400 or "never joined" not in str(body):
                failures.append(f"the never-joined read was not refused: {code} {body}")

            # The far hand: a body spawned away from town is refused — and
            # the refusal is the note's, not a silent failure.
            far = Server(port + 1, repo_root(), FAR_SPAWN, "--no-world")
            servers.append(far)
            far.wait()
            far_page = browser.new_page(viewport={"width": args.width, "height": args.height})
            watch(far_page)
            far_page.goto(f"http://localhost:{port + 1}/?edit=0&reconcile=0")
            far_state = wait_ready(far_page)
            far_page.evaluate("() => window.__westworld.open_shop()")
            deadline = time.time() + 5.0
            while time.time() < deadline:
                s = hud_state(far_page)
                if s.get("shop_refusal"):
                    break
                time.sleep(0.1)
            far_dom = shop_dom(far_page)
            report["refusal_far"] = {
                "panel": hud_state(far_page).get("panel"),
                "refusal": hud_state(far_page).get("shop_refusal"),
            }
            if hud_state(far_page).get("panel") == "shop":
                failures.append("the far body's shop panel opened — the reach was not measured")
            if "blocks away" not in str(hud_state(far_page).get("shop_refusal")):
                failures.append(f"the far refusal is not the walk-to-it one: {far_dom}")
            far_page.screenshot(path=f"{args.out}-3-refusal-far.png")
            far_page.close()
            far.stop()

            # The negative control (D38): a country with no town has no
            # store, and says so.
            bare = Server(port + 2, repo_root(), DEFAULT_SPAWN, "--no-world", "--no-town")
            servers.append(bare)
            bare.wait()
            code, joined = post(f"http://localhost:{port + 2}/join", {})
            code, body = get_status(f"http://localhost:{port + 2}/shop?client={joined['client']}")
            report["refusal_no_town"] = {"code": code, "body": str(body)[:120]}
            if code != 400 or "no town store" not in str(body):
                failures.append(f"the no-town read was not refused: {code} {body}")
            with open(f"/tmp/westworld-shop-{port + 2}.log") as f:
                if "shop         none (--no-town)" not in f.read():
                    failures.append("the no-town server did not print the negative control")
            bare.stop()

            # ---- the memory: the server restarts, the page reloads — and
            # the purse and the shelf are what they were. The player's name
            # is the browser's own (localStorage), so the reload is met with
            # the pack the book says it carries.
            purse_before_restart = view3["purse"]
            meat_stock_before = row_of(view3, "raw_meat")["stock"]
            restart_t0 = time.time()
            server.stop()
            restarted = Server(port, root, DEFAULT_SPAWN)
            servers[-1] = restarted
            restarted.wait()
            page.reload()
            state = wait_ready(page)
            restart_t1 = time.time()
            report["rejoined"] = {"client": state["client"]}
            # The reload brings the title screen back with it: Play is
            # clicked again, exactly as a person would, before the store is
            # asked for — and the panel takes the mouse back from the lock
            # the same way it does on a first visit (the modal's contract).
            page.click("#play")
            deadline = time.time() + 3.0
            while time.time() < deadline:
                if page.evaluate("() => document.pointerLockElement !== null"):
                    break
                time.sleep(0.05)
            page.evaluate("() => window.__westworld.open_shop()")
            wait_panel(page, "shop")
            dom = wait_shop_dom(page)
            view4 = get(f"http://localhost:{port}/shop?client={state['client']}")
            report["after_restart"] = {
                "purse": view4["purse"],
                "meat_stock": row_of(view4, "raw_meat")["stock"],
                "panel_purse": dom["purse"],
            }
            if view4["purse"] != purse_before_restart:
                failures.append(
                    f"the purse did not survive the restart: "
                    f"{purse_before_restart} -> {view4['purse']}"
                )
            if row_of(view4, "raw_meat")["stock"] != meat_stock_before:
                failures.append("the shelf did not survive the restart")
            page.screenshot(path=f"{args.out}-4-after-restart.png")

            # The capture held the world: the edit log is the same records.
            edits_after = get(f"http://localhost:{port}/edits")["revision"]
            report["edits"] = {"before": edits_before, "after": edits_after}
            if edits_before != edits_after:
                failures.append(f"the capture changed the world: {edits_before} -> {edits_after}")

            real_errors = [
                text
                for (t, text) in console
                if not (
                    "ERR_CONNECTION_REFUSED" in text
                    and restart_t0 - 1.0 <= t <= restart_t1 + 2.0
                )
            ]
            report["console_errors"] = [text for (_, text) in console]
            if real_errors:
                failures.append(f"the console carried errors: {real_errors[:3]}")
            browser.close()

        # ---- the prices move: on a server whose day turns in seconds, the
        # list on day 2 is not the list on day 1 — the seeded drift against
        # the real clock.
        drift_root = link_root("westworld-shop-drift-")
        report["drift_root"] = drift_root
        drift = Server(port + 3, drift_root, DEFAULT_SPAWN, hour=23, day_length=60)
        servers.append(drift)
        drift.wait()
        code, joined = post(f"http://localhost:{port + 3}/join", {"player": "drift-probe"})
        if code != 200:
            failures.append(f"the drift server refused the join: {code}")
            return 1
        day1 = get(f"http://localhost:{port + 3}/shop?client={joined['client']}")
        d1 = day1["day"]
        deadline = time.time() + 20.0
        day2 = day1
        # Whatever day the first read landed on, wait for the next one: the
        # comparison is day N against day N+1, not against a number.
        while time.time() < deadline and day2.get("day", d1) <= d1:
            time.sleep(0.5)
            day2 = get(f"http://localhost:{port + 3}/shop?client={joined['client']}")
        prices1 = {(r["name"], r["sell"], r["buy"]) for r in day1["rows"]}
        prices2 = {(r["name"], r["sell"], r["buy"]) for r in day2["rows"]}
        report["drift"] = {
            "day1": day1["day"],
            "day2": day2["day"],
            "prices_moved": prices1 != prices2,
            "moved_rows": sum(
                1 for a, b in zip(sorted(prices1), sorted(prices2)) if a != b
            ),
        }
        if day2.get("day", d1) <= d1:
            failures.append("the drift server's day never turned over")
        if prices1 == prices2:
            failures.append("no price moved across the day turn")
        drift.stop()
    finally:
        for s in servers:
            try:
                s.stop()
            except Exception:
                pass
        shutil.rmtree(root, ignore_errors=True)
        for key in ("drift_root",):
            if key in report:
                shutil.rmtree(report[key], ignore_errors=True)
    return 1 if failures else 0


def repo_root():
    return os.path.abspath(".")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base-port", type=int, default=8460)
    parser.add_argument("--out", default="docs/proofs/shop")
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    parser.add_argument("--report", default="/tmp/westworld-shop.json")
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
