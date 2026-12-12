#!/usr/bin/env python3
"""Roadmap F29's art half, proved (D152): the prompt's face and the marks
over the things in reach.

The machinery is F29's (D151): the server publishes the usable places with
the reach each one's own endpoint measures, and `E` is the one key. This
script photographs the art half the features track left to it:

  * the prompt wears the sign painter's face — Rye, the town's voice naming
    a place, on a painted plank (D82's job rule; the workman's readouts stay
    monospace);
  * every thing in reach wears a mark: a painted tack of horizon gold over
    the board's face, over the store's counter, and over every free horse in
    the mount reach — projected with the frame's own camera, bobbing on the
    page's clock (D152);
  * a mounted body, a place out of reach, a mark behind the camera and a
    country with no town wear no marks — the client's own reach arithmetic
    (the native tests carry those; the far spawn below is the live control);
  * the captures held the world: the edit log is the same records before and
    after (D38), under `?edit=0`, and the consoles stayed clean.

Four scenes, four servers, one daylight showcase each (`--hour 11
--day-length 86400` — the light is there and does not move under the
picture):

  1. the board — spawn at the cell in front of its face, the prompt reads
     "E — read the board" and one mark stands over the board;
  2. the store — three blocks from its counter, the prompt reads "E — shop
     at the General Store" and one mark stands over the storefront;
  3. a free horse — the script reads the server's own horse list, picks the
     horse farthest from both faces, restarts the server with the spawn two
     blocks from it, and the prompt reads "E — ride" with a mark over the
     horse's back;
  4. far from town — the negative control: no prompt and no marks.

    python3 tools/proofs/f29-art.py --base-port 8490 \
        --out docs/proofs/f29-art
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

# The cells the features track's own proof established as walkable and in
# reach (use-reach.py's spawns, kept), with one change: the board's camera.
# The proof's first run stood at 31,21 and pitched the camera up at one and
# a half blocks, and the picture showed the underside of the row's roofs
# instead of the board. The new cell (32,18) stands on the street three and
# a half blocks from the face — inside the board's own reach of 5.0 — and
# four blocks from the saloon's horse at (33.5, 22.5), clear of the mount
# reach of 3.5 with a block to spare: the board's mark is the only mark the
# cell publishes. The store's cell is three and a half blocks from its
# counter, far enough that the mark over the storefront stands at a
# readable angle, and the store's own horse at (33.5, 36.5) is five and a
# half blocks off.
BOARD_SPAWN = "32,18"
SHOP_SPAWN = "28,38"
FAR_SPAWN = "-3,-57"

BOARD_FACE = (29.5, 21.0)
SHOP_FACE = (25.0, 38.5)
BOARD_REACH = 5.0
SHOP_REACH = 5.0
MOUNT_REACH = 3.5

# The camera pitches (radians, up is positive). The mark floats MARK_LIFT
# (2.7) above the ground it stands on and the eye is 1.62 above it, so the
# anchor sits about a block above the eye line: these pitches carry the
# mark into the upper frame and the prompt bar into the lower one, with the
# thing itself between them.
BOARD_PITCH = 0.08
SHOP_PITCH = 0.15
HORSE_PITCH = 0.05
FAR_PITCH = 0.0


def get(url):
    with urllib.request.urlopen(url, timeout=5) as response:
        return json.loads(response.read())


def edits_revision(port):
    """The edit log's revision (D38): the captures must leave it alone.
    `?edit=0` means the client never sends an edit, and this is the proof
    that the pictures did not change the world they measured."""
    return get(f"http://localhost:{port}/edits")["revision"]


def listening(port):
    try:
        urllib.request.urlopen(f"http://localhost:{port}/players", timeout=1)
        return True
    except Exception:
        return False


def port_free(port):
    """True when nothing is listening on the port. A bind probe, not an
    HTTP probe: a stranger's server answers HTTP too, and a proof that
    trusted the probe tested the stranger instead of itself."""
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
    """One westworld server, daylight-pinned. `root` is the directory the
    server serves assets from and writes `.world/` under; the throwaway root
    of symlinks keeps every run's files to itself."""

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
            stdout=open(f"/tmp/westworld-f29-art-{port}.log", "wb"),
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


def make_root(report):
    """A throwaway root of symlinks to the repo's assets and build output,
    so a server serves the real client and seeds its `.world/` files in a
    directory this run owns. One per server: several servers seeding one
    root would race on the board, the purse and the horse files."""
    root = tempfile.mkdtemp(prefix="westworld-f29-art-")
    repo = os.path.abspath(".")
    os.symlink(os.path.join(repo, "assets"), os.path.join(root, "assets"))
    os.symlink(os.path.join(repo, "target"), os.path.join(root, "target"))
    report.setdefault("roots", []).append(root)
    return root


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


def face(page, eye, target, pitch):
    """Point the camera at a world position. `forward(yaw) = [-sin, -cos]`,
    the convention `westworld-sim`'s body uses (yaw 0 looks toward -z)."""
    dx = target[0] - eye[0]
    dz = target[2] - eye[2]
    yaw = math.atan2(-dx, -dz)
    page.evaluate("([y, p]) => window.__westworld.set_look(y, p)", [yaw, pitch])
    return yaw


def prompt_dom(page):
    return page.evaluate(
        """() => {
            const el = document.getElementById('use-prompt');
            const cs = getComputedStyle(el);
            return {
                text: el.textContent,
                hidden: el.classList.contains('hidden'),
                font: cs.fontFamily,
                size: cs.fontSize,
            };
        }"""
    )


def marks_dom(page):
    return page.evaluate(
        """() => {
            const marks = [...document.querySelectorAll('.reach-mark')]
                .filter(el => !el.classList.contains('hidden'));
            const w = window.innerWidth, h = window.innerHeight;
            return marks.map(el => {
                const r = el.getBoundingClientRect();
                return {
                    x: r.left + r.width / 2,
                    y: r.top + r.height / 2,
                    in_frame: r.left >= 0 && r.top >= 0
                        && r.right <= w && r.bottom <= h,
                };
            });
        }"""
    )


def wait_prompt(page, text, timeout=20.0):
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
                return s, dom
        time.sleep(0.1)
    raise AssertionError(f"timed out waiting for the prompt {text!r}; last: {last}")


def check_marks(report, failures, scene, state, dom, expect_kinds):
    """The marks the client published and the page drew: the kinds, the
    count, and every mark inside the frame. `expect_kinds` is the exact list
    the scene must publish, or `None` when the scene only requires that a
    kind named by the caller is present (the horse scene, where a place may
    join the frame)."""
    published = state.get("reach_marks") or []
    kinds = sorted(m["kind"] for m in published)
    drawn = dom
    report.setdefault(scene, {}).update(
        {
            "published_marks": kinds,
            "drawn_marks": len(drawn),
            "use_prompt": state.get("use_prompt"),
        }
    )
    if expect_kinds is not None and kinds != sorted(expect_kinds):
        failures.append(
            f"{scene}: the published marks are {kinds}, not {sorted(expect_kinds)}"
        )
    if len(drawn) != len(published):
        failures.append(
            f"{scene}: the page drew {len(drawn)} marks, the client "
            f"published {len(published)}"
        )
    for m in drawn:
        if not m["in_frame"]:
            failures.append(
                f"{scene}: a mark was drawn outside the frame at ({m['x']:.0f}, {m['y']:.0f})"
            )


def pick_horse_spawn(report, failures, port):
    """The server's own horse list: the free horse farthest from both faces
    gets the spotlight, and the spawn stands three blocks from it on the
    street side — the street's midline is x 36 (D94), so a horse at an east
    rail is photographed from the west of it and a horse at a west rail from
    the east. Three blocks, not two: the proof's first run stood the camera
    two off and the horse filled the frame and cropped at the bottom edge.
    Three is still inside the mount reach of 3.5, and the horse stands still
    at its rail, so the distance is the published one."""
    answer = get(f"http://localhost:{port}/entities")
    horses = [h for h in answer.get("horses", []) if h.get("rider") is None]
    report["horse_pool"] = len(horses)
    if not horses:
        failures.append("the town published no free horse to mark")
        return None, None
    def far_from_faces(h):
        return min(
            math.hypot(h["position"][0] - f[0], h["position"][2] - f[1])
            for f in (BOARD_FACE, SHOP_FACE)
        )
    horse = max(horses, key=far_from_faces)
    hx, hy, hz = horse["position"]
    side = -1 if hx > 36.0 else 1
    # Integer cell offsets: a horse at (38.5, 36.5) stands in cell (38, 36),
    # and the spawn is three cells street-side of it — (35, 36) — so the
    # body stands three blocks off, inside the mount reach, on the street's
    # own ground. Floating-point rounding is not a spawn policy: round(35.5)
    # is 36 in Python, and a camera two blocks off is the cropped frame this
    # replaces.
    spawn = (int(hx) + side * 3, int(hz))
    report["horse"] = {"position": horse["position"], "spawn": list(spawn)}
    return horse, spawn


def run(args, report, failures):
    port = args.base_port

    # ---- the horse scene needs the server's own horse list first: a probe
    # server on its own port reads it, then the real horse server is started
    # with the spawn the list implies.
    probe = Server(port + 3, make_root(report), BOARD_SPAWN)
    try:
        probe.wait()
        horse, horse_spawn = pick_horse_spawn(report, failures, probe.port)
    finally:
        probe.stop()
    if horse is None:
        report["failures"] = failures
        print(json.dumps(report, indent=2))
        return 1

    board_server = Server(port, make_root(report), BOARD_SPAWN)
    shop_server = Server(port + 1, make_root(report), SHOP_SPAWN)
    horse_server = Server(port + 2, make_root(report), f"{horse_spawn[0]},{horse_spawn[1]}")
    far_server = Server(port + 4, make_root(report), FAR_SPAWN)
    servers = [board_server, shop_server, horse_server, far_server]
    try:
        for s in servers:
            s.wait()

        with sync_playwright() as p:
            browser = p.chromium.launch(args=ARGS)
            page = browser.new_page(viewport={"width": 1280, "height": 720})
            errors: list[str] = []
            page.on("pageerror", lambda e: errors.append(str(e)))
            page.on(
                "console",
                lambda m: errors.append(m.text) if m.type == "error" else None,
            )
            report["edit_log"] = {}

            # ---- 1. the board: the prompt in the sign painter's face and
            # one mark over the board's face.
            board_server.wait()
            page.goto(f"http://localhost:{port}/?edit=0")
            page.wait_for_load_state("domcontentloaded")
            page.click("#play")
            state = wait_ready(page)
            rev_before = edits_revision(port)
            eye = state["position"]
            face(page, eye, [BOARD_FACE[0], eye[1], BOARD_FACE[1]], BOARD_PITCH)
            time.sleep(6.0)
            state = hud_state(page)
            dom = prompt_dom(page)
            expect_text = "E — read the board"
            if not dom["hidden"] and dom["text"] == expect_text:
                pass
            else:
                # The prompt may need a frame more to settle.
                state, dom = wait_prompt(page, expect_text, timeout=10.0)
            report["board"] = {
                "prompt_text": dom["text"],
                "prompt_hidden": dom["hidden"],
                "prompt_font": dom["font"],
                "prompt_size": dom["size"],
            }
            if dom["hidden"]:
                failures.append("board: the prompt was hidden at the board's face")
            if dom["text"] != expect_text:
                failures.append(
                    f"board: the prompt read {dom['text']!r}, not {expect_text!r}"
                )
            if "Rye" not in dom["font"]:
                failures.append(
                    f"board: the prompt's face is {dom['font']!r}, not the sign painter's"
                )
            check_marks(report, failures, "board", state, marks_dom(page), ["board"])
            page.screenshot(path=f"{args.out}-01-board.png")
            rev_after = edits_revision(port)
            report["edit_log"]["board"] = [rev_before, rev_after]
            if rev_before != rev_after:
                failures.append(
                    f"board: the capture changed the world: edits {rev_before} -> {rev_after}"
                )

            # ---- 2. the store: three blocks from the counter, the prompt
            # names the store and one mark stands over the storefront.
            shop_server.wait()
            page.goto(f"http://localhost:{port + 1}/?edit=0")
            page.wait_for_load_state("domcontentloaded")
            page.click("#play")
            state = wait_ready(page)
            rev_before = edits_revision(port + 1)
            eye = state["position"]
            face(page, eye, [SHOP_FACE[0], eye[1], SHOP_FACE[1]], SHOP_PITCH)
            time.sleep(6.0)
            state = hud_state(page)
            expect_text = "E — shop at the General Store"
            try:
                state, dom = wait_prompt(page, expect_text, timeout=10.0)
            except AssertionError:
                dom = prompt_dom(page)
                failures.append(
                    f"shop: the prompt never read {expect_text!r} (last: {dom})"
                )
            report["shop"] = {
                "prompt_text": dom["text"],
                "prompt_hidden": dom["hidden"],
            }
            check_marks(report, failures, "shop", state, marks_dom(page), ["shop"])
            page.screenshot(path=f"{args.out}-02-shop.png")
            rev_after = edits_revision(port + 1)
            report["edit_log"]["shop"] = [rev_before, rev_after]
            if rev_before != rev_after:
                failures.append(
                    f"shop: the capture changed the world: edits {rev_before} -> {rev_after}"
                )

            # ---- 3. a free horse: the prompt reads "E — ride" and the mark
            # stands over the horse's back.
            horse_server.wait()
            page.goto(f"http://localhost:{port + 2}/?edit=0")
            page.wait_for_load_state("domcontentloaded")
            page.click("#play")
            state = wait_ready(page)
            rev_before = edits_revision(port + 2)
            eye = state["position"]
            horse_target = [
                horse["position"][0],
                horse["position"][1] + 1.0,
                horse["position"][2],
            ]
            face(page, eye, horse_target, HORSE_PITCH)
            time.sleep(6.0)
            state = hud_state(page)
            expect_text = "E — ride"
            try:
                state, dom = wait_prompt(page, expect_text, timeout=10.0)
            except AssertionError:
                dom = prompt_dom(page)
                failures.append(
                    f"horse: the prompt never read {expect_text!r} (last: {dom})"
                )
            report["horse_scene"] = {
                "prompt_text": dom["text"],
                "prompt_hidden": dom["hidden"],
            }
            check_marks(report, failures, "horse", state, marks_dom(page), None)
            # At least one mark must be the horse's; places may join it only
            # if one stands in reach too (the spawn is chosen far from both).
            published_kinds = [m["kind"] for m in (state.get("reach_marks") or [])]
            if "horse" not in published_kinds:
                failures.append(
                    f"horse: no horse mark was published (kinds: {published_kinds})"
                )
            page.screenshot(path=f"{args.out}-03-horse.png")
            rev_after = edits_revision(port + 2)
            report["edit_log"]["horse"] = [rev_before, rev_after]
            if rev_before != rev_after:
                failures.append(
                    f"horse: the capture changed the world: edits {rev_before} -> {rev_after}"
                )

            # ---- 4. far from town: the negative control. No prompt, no
            # marks, and the canvas holds a country with no town's verbs.
            far_server.wait()
            page.goto(f"http://localhost:{port + 4}/?edit=0")
            page.wait_for_load_state("domcontentloaded")
            page.click("#play")
            state = wait_ready(page)
            rev_before = edits_revision(port + 4)
            eye = state["position"]
            face(page, eye, [eye[0] - 4.0, eye[1], eye[2]], FAR_PITCH)
            time.sleep(6.0)
            state = hud_state(page)
            dom = prompt_dom(page)
            report["far"] = {
                "prompt_hidden": dom["hidden"],
                "use_prompt": state.get("use_prompt"),
                "marks": state.get("reach_marks"),
            }
            if not dom["hidden"]:
                failures.append("far: the prompt was up far from town")
            if state.get("use_prompt") is not None:
                failures.append("far: the client published a prompt far from town")
            if (state.get("reach_marks") or []) != []:
                failures.append("far: the client published marks far from town")
            drawn = marks_dom(page)
            if drawn:
                failures.append(f"far: the page drew {len(drawn)} marks far from town")
            page.screenshot(path=f"{args.out}-04-far-control.png")
            rev_after = edits_revision(port + 4)
            report["edit_log"]["far"] = [rev_before, rev_after]
            if rev_before != rev_after:
                failures.append(
                    f"far: the capture changed the world: edits {rev_before} -> {rev_after}"
                )

            browser.close()

        if errors:
            failures.append(f"the consoles were not clean: {errors[:5]}")
        report["console_errors"] = errors[:5]
    finally:
        for s in servers:
            s.stop()
        for root in report.get("roots", []):
            shutil.rmtree(root, ignore_errors=True)

    report["failures"] = failures
    print(json.dumps(report, indent=2))
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-port", type=int, default=8490)
    parser.add_argument("--out", default="docs/proofs/f29-art")
    args = parser.parse_args()
    report = {}
    failures: list[str] = []
    if not os.path.exists(SERVER):
        print("build the release server first: cargo build --release -p westworld-server")
        return 1
    return run(args, report, failures)


if __name__ == "__main__":
    sys.exit(main())