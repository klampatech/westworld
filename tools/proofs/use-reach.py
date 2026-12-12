#!/usr/bin/env python3
"""Roadmap F29, proved: the hand — walk up to a thing and `E` uses it.

One E key, every usable thing, and the server's publications as the only
source of what is in reach:

  * the server publishes the usable places with the reach each one's own
    endpoint measures (`GET /entities`'s `usable`, and `mount_reach`), so
    the prompt can never promise what a validation would refuse;
  * at the board's face the prompt reads "E — read the board", and `E`
    opens the board — the panel opens on the server's yes (D30/D32);
  * the old hotkeys are gone: `N` and `G` no longer open the board or the
    store — pressing them opens nothing (the negative control);
  * at the store's counter the prompt reads "E — shop at the General
    Store", and `E` opens the store by its name;
  * beside a free horse the prompt reads "E — ride", and `E` mounts;
    mounted, it reads "E — dismount", and `E` gets the body back down;
  * far from town the prompt is absent and `E` does nothing at all;
  * a country with no town publishes no usable places (`usable: null`);
  * the captures held the world: the edit log is the same records before
    and after (D38), under `?edit=0`, and the consoles stayed clean.

    python3 tools/proofs/use-reach.py --base-port 8480 \
        --out docs/proofs/f29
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

# The cell in front of the board's face (board.py's own spawn): inside the
# reach `board.rs` measures, and the saloon's horse is closer to the street
# than the board is to the walk.
BOARD_SPAWN = "31,21"
# The cell at the store's counter (shop.py's own spawn): one and a half
# blocks from the face `shop.rs` measures.
SHOP_SPAWN = "26,38"
# A column far from the town: the no-prompt control.
FAR_SPAWN = "-3,-57"

BOARD_FACE = (29.5, 21.0)
SHOP_FACE = (25.0, 38.5)
BOARD_REACH = 5.0
SHOP_REACH = 5.0
MOUNT_REACH = 3.5
SHOP_NAME = "General Store"


def get(url):
    with urllib.request.urlopen(url, timeout=5) as response:
        return json.loads(response.read())


def listening(port):
    try:
        urllib.request.urlopen(f"http://localhost:{port}/players", timeout=1)
        return True
    except Exception:
        return False


def port_free(port):
    """True when nothing is listening on the port. A bind probe, not an
    HTTP probe: a stranger's server answers HTTP too, and a proof that
    trusted the probe tested the stranger instead of itself. Refuse to run
    on a taken port (board.py's rule, kept)."""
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
    assets from and writes `.world/` under; the throwaway root of symlinks
    keeps every run's files to itself."""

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
            stdout=open(f"/tmp/westworld-use-reach-{port}.log", "wb"),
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


def face(page, eye, target, pitch=0.0):
    """Point the camera at a world position. `forward(yaw) = [-sin, -cos]`."""
    dx = target[0] - eye[0]
    dz = target[2] - eye[2]
    yaw = math.atan2(-dx, -dz)
    page.evaluate("([y, p]) => window.__westworld.set_look(y, p)", [yaw, pitch])
    return yaw


def prompt_dom(page):
    return page.evaluate(
        """() => {
            const el = document.getElementById('use-prompt');
            return {
                text: el.textContent,
                hidden: el.classList.contains('hidden'),
            };
        }"""
    )


def wait_prompt(page, text, timeout=15.0):
    """Wait until the HUD's prompt says exactly `text` and the page has
    drawn it (the state flips a frame before the page paints)."""
    deadline = time.time() + timeout
    last = None
    while time.time() < deadline:
        s = hud_state(page)
        up = s.get("use_prompt")
        last = {"state_prompt": up, "panel": s.get("panel")}
        if up and up.get("text") == text:
            dom = prompt_dom(page)
            if not dom["hidden"] and dom["text"] == text:
                return s
        time.sleep(0.1)
    raise AssertionError(f"timed out waiting for the prompt {text!r}; last: {last}")


def shop_dom(page):
    return page.evaluate(
        """() => ({
            visible: document.getElementById('shop').classList.contains('visible'),
            head: document.getElementById('shop-head').textContent,
        })"""
    )


def wait_shop_dom(page, timeout=10.0):
    deadline = time.time() + timeout
    dom = shop_dom(page)
    while time.time() < deadline and (not dom["visible"] or not dom["head"]):
        time.sleep(0.1)
        dom = shop_dom(page)
    return dom


def board_dom(page):
    return page.evaluate(
        """() => ({
            visible: document.getElementById('board').classList.contains('visible'),
            cards: document.querySelectorAll('#board-list .pcard').length,
        })"""
    )


def wait_board_dom(page, timeout=10.0):
    deadline = time.time() + timeout
    dom = board_dom(page)
    while time.time() < deadline and (not dom["visible"] or not dom["cards"]):
        time.sleep(0.1)
        dom = board_dom(page)
    return dom


def check_usable(report, failures, port, expect_null):
    """The server's own publication: the usable places with the reach each
    one's endpoint measures, and the mount reach."""
    answer = get(f"http://localhost:{port}/entities")
    usable = answer.get("usable")
    mount_reach = answer.get("mount_reach")
    field = "published_no_town" if expect_null else "published"
    report[field] = {"usable": usable, "mount_reach": mount_reach}
    if expect_null:
        if usable is not None:
            failures.append("a country with no town published usable places")
        if mount_reach is None:
            failures.append("the mount reach went missing with the town")
        return
    if usable is None:
        failures.append("the town published no usable places")
        return
    if len(usable) != 2:
        failures.append(f"the town published {len(usable)} usable places, not two")
        return
    by_kind = {u["kind"]: u for u in usable}
    board = by_kind.get("board")
    shop = by_kind.get("shop")
    if not board or not shop:
        failures.append(f"the usable places are not the board and the store: {usable}")
        return
    checks = [
        ("board.x", board["x"], BOARD_FACE[0]),
        ("board.z", board["z"], BOARD_FACE[1]),
        ("board.radius", board["radius"], BOARD_REACH),
        ("shop.x", shop["x"], SHOP_FACE[0]),
        ("shop.z", shop["z"], SHOP_FACE[1]),
        ("shop.radius", shop["radius"], SHOP_REACH),
        ("mount_reach", mount_reach, MOUNT_REACH),
    ]
    for name, got, want in checks:
        if got is None or abs(float(got) - float(want)) > 1e-6:
            failures.append(f"the published {name} is {got}, not {want}")
    if shop.get("name") != SHOP_NAME:
        failures.append(f"the store's published name is {shop.get('name')!r}")


def make_root(report):
    """A throwaway root of symlinks to the repo's assets and build output,
    so a server serves the real client and seeds its `.world/` files in a
    directory this run owns. One per server: three servers seeding one root
    would race on the board, the purse and the horse files."""
    root = tempfile.mkdtemp(prefix="westworld-use-reach-")
    repo = os.path.abspath(".")
    os.symlink(os.path.join(repo, "assets"), os.path.join(root, "assets"))
    os.symlink(os.path.join(repo, "target"), os.path.join(root, "target"))
    report.setdefault("roots", []).append(root)
    return root


def run(args, report, failures):
    repo = os.path.abspath(".")

    port = args.base_port
    board_server = Server(port, make_root(report), args.board_spawn)
    shop_server = Server(port + 1, make_root(report), args.shop_spawn)
    far_server = Server(port + 2, make_root(report), args.far_spawn)
    bare_server = Server(port + 3, repo, args.board_spawn, "--no-world", "--no-town")
    servers = [board_server, shop_server, far_server, bare_server]
    try:
        board_server.wait()
        shop_server.wait()
        far_server.wait()
        bare_server.wait()

        # ---- the server's publication, read before any page asks for it.
        check_usable(report, failures, port, expect_null=False)
        if failures:
            return 1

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

            # ================= the board's face =================
            page = browser.new_page(viewport={"width": args.width, "height": args.height})
            watch(page)
            page.goto(f"http://localhost:{port}/?edit=0")
            state = wait_ready(page)
            client = state["client"]
            report["joined"] = {"client": client, "position": state["position"]}
            edits_before = get(f"http://localhost:{port}/edits")["revision"]

            page.click("#play")
            deadline = time.time() + 3.0
            while time.time() < deadline:
                if page.evaluate("() => document.pointerLockElement !== null"):
                    break
                time.sleep(0.05)

            # The board stands west of the spawn; look at it for the shot.
            face(page, state["position"], [BOARD_FACE[0], 64.0, BOARD_FACE[1]])
            time.sleep(0.6)
            wait_prompt(page, "E — read the board")
            report["board_prompt"] = prompt_dom(page)
            page.screenshot(path=f"{args.out}-01-board-prompt.png")

            # ---- E reads the board: the panel opens on the server's yes.
            page.keyboard.press("KeyE")
            state = wait_panel(page, "board")
            if state.get("panel") != "board":
                failures.append(
                    f"E did not open the board at the board: refusal "
                    f"{state.get('board_refusal')!r}"
                )
                page.close()
                return 1
            dom = wait_board_dom(page)
            report["board_panel"] = dom
            if not dom["visible"] or dom["cards"] < 1:
                failures.append(f"the board panel drew nothing: {dom}")
            page.screenshot(path=f"{args.out}-02-board-open.png")

            # ESC gives the panel back; the prompt comes back with it.
            page.keyboard.press("Escape")
            time.sleep(0.4)
            after_esc = hud_state(page)
            report["after_escape"] = {"panel": after_esc.get("panel")}
            if after_esc.get("panel") != "none":
                failures.append(f"ESC did not close the board: {after_esc.get('panel')}")
            wait_prompt(page, "E — read the board", timeout=5.0)

            # ---- the negative control: N and G no longer open anything.
            page.keyboard.press("n")
            time.sleep(0.6)
            n_state = hud_state(page)
            page.keyboard.press("g")
            time.sleep(0.6)
            g_state = hud_state(page)
            report["dead_hotkeys"] = {
                "after_n": n_state.get("panel"),
                "after_g": g_state.get("panel"),
            }
            if n_state.get("panel") != "none":
                failures.append(f"N still opens a panel: {n_state.get('panel')}")
            if g_state.get("panel") != "none":
                failures.append(f"G still opens a panel: {g_state.get('panel')}")

            # ---- the walk to the saloon's horse: the nearest thing in
            # reach wins, so the prompt flips to the ride as the hand
            # approaches it.
            horses = get(f"http://localhost:{port}/entities")["horses"]
            free = [h for h in horses if h.get("rider") is None]
            if not free:
                failures.append("no free horse to walk to")
                page.close()
                return 1
            here = hud_state(page)["position"]
            target = min(
                free,
                key=lambda h: math.dist(h["position"][:2], here[:2]),
            )
            report["horse_target"] = {
                "id": target["id"],
                "position": target["position"],
            }
            face(page, here, target["position"], -0.15)
            time.sleep(0.5)
            page.keyboard.down("KeyW")
            deadline = time.time() + 25.0
            walked = None
            while time.time() < deadline:
                s = hud_state(page)
                up = s.get("use_prompt")
                if up and up.get("kind") == "horse":
                    walked = s
                    break
                time.sleep(0.15)
            page.keyboard.up("KeyW")
            time.sleep(0.4)
            if walked is None:
                failures.append(
                    f"the walk to the horse never reached a ride prompt; "
                    f"last: {hud_state(page)}"
                )
                page.close()
                return 1
            wait_prompt(page, "E — ride")
            report["walk"] = {
                "from": here,
                "to": hud_state(page)["position"],
                "nearest_horse": hud_state(page).get("nearest_horse"),
            }
            page.screenshot(path=f"{args.out}-03-ride-prompt.png")

            # ---- E mounts: the server decides, the client asks.
            page.keyboard.press("KeyE")
            deadline = time.time() + 10.0
            while time.time() < deadline:
                s = hud_state(page)
                if s.get("mounted") is not None:
                    break
                time.sleep(0.1)
            mounted = hud_state(page)
            report["mounted"] = {
                "id": mounted.get("mounted"),
                "refusal": mounted.get("mount_refusal"),
            }
            if mounted.get("mounted") is None:
                failures.append(
                    f"E did not mount the horse: refusal {mounted.get('mount_refusal')!r}"
                )
                page.close()
                return 1
            wait_prompt(page, "E — dismount")
            page.screenshot(path=f"{args.out}-04-mounted.png")

            # ---- E again: back down, and the prompt offers the ride once
            # more — the horse is free again and still in reach.
            page.keyboard.press("KeyE")
            deadline = time.time() + 10.0
            while time.time() < deadline:
                s = hud_state(page)
                if s.get("mounted") is None:
                    break
                time.sleep(0.1)
            down = hud_state(page)
            report["dismounted"] = {"mounted": down.get("mounted")}
            if down.get("mounted") is not None:
                failures.append("the second E did not get the body off the horse")
            wait_prompt(page, "E — ride", timeout=5.0)
            page.close()

            # ================= the store's counter =================
            page = browser.new_page(viewport={"width": args.width, "height": args.height})
            watch(page)
            page.goto(f"http://localhost:{port + 1}/?edit=0")
            state = wait_ready(page)
            page.click("#play")
            time.sleep(0.3)
            face(page, state["position"], [SHOP_FACE[0], 64.0, SHOP_FACE[1]])
            time.sleep(0.6)
            wait_prompt(page, f"E — shop at the {SHOP_NAME}")
            report["shop_prompt"] = prompt_dom(page)
            page.screenshot(path=f"{args.out}-05-shop-prompt.png")

            page.keyboard.press("KeyE")
            state = wait_panel(page, "shop")
            if state.get("panel") != "shop":
                failures.append(
                    f"E did not open the store at the counter: refusal "
                    f"{state.get('shop_refusal')!r}"
                )
                page.close()
                return 1
            dom = wait_shop_dom(page)
            report["shop_panel"] = dom
            if not dom["visible"] or SHOP_NAME not in dom["head"]:
                failures.append(f"the store panel does not wear its name: {dom}")
            page.screenshot(path=f"{args.out}-06-shop-open.png")
            page.close()

            # ================= far from town =================
            page = browser.new_page(viewport={"width": args.width, "height": args.height})
            watch(page)
            page.goto(f"http://localhost:{port + 2}/?edit=0")
            wait_ready(page)
            page.click("#play")
            time.sleep(2.0)
            far = hud_state(page)
            far_dom = prompt_dom(page)
            report["far"] = {
                "position": far.get("position"),
                "use_prompt": far.get("use_prompt"),
                "prompt_dom": far_dom,
            }
            if far.get("use_prompt") is not None:
                failures.append(f"the far body was offered a prompt: {far.get('use_prompt')}")
            if not far_dom["hidden"]:
                failures.append("the far page drew a prompt")
            page.screenshot(path=f"{args.out}-07-far-no-prompt.png")
            # E with nothing in reach does nothing at all.
            page.keyboard.press("KeyE")
            time.sleep(1.0)
            far_after = hud_state(page)
            report["far_after_e"] = {"panel": far_after.get("panel")}
            if far_after.get("panel") != "none":
                failures.append(f"E opened a panel far from town: {far_after.get('panel')}")
            page.close()

            browser.close()

        # ---- the negative control on the server's books: no town, no
        # usable places — and the mount reach still published.
        check_usable(report, failures, port + 3, expect_null=True)

        # ---- the capture held the world (D38).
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
        for r in report.get("roots", []):
            shutil.rmtree(r, ignore_errors=True)
    return 0


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-port", type=int, default=8480)
    parser.add_argument("--out", default="docs/proofs/f29")
    parser.add_argument("--report", default=None)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    parser.add_argument("--board-spawn", default=BOARD_SPAWN)
    parser.add_argument("--shop-spawn", default=SHOP_SPAWN)
    parser.add_argument("--far-spawn", default=FAR_SPAWN)
    args = parser.parse_args()

    port = args.base_port
    if not port_free(port):
        print(f"port {port} is taken — pass a different --base-port", file=sys.stderr)
        return 1

    report: dict = {
        "stage": "use-reach",
        "ports": [port, port + 1, port + 2, port + 3],
        "spawns": [args.board_spawn, args.shop_spawn, args.far_spawn],
    }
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
    print(text)
    print(
        "OK: one E, every usable thing — the board, the store and the "
        "horse answer to the hand, and nothing answers far from town"
    )
    return rc


if __name__ == "__main__":
    sys.exit(main())
