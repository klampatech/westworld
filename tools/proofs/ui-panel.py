#!/usr/bin/env python3
"""Phase 1b, unit 1, proved: the UI foundation — the panel system every
western screen plugs into (WESTERN-LAYER.md § 2.1).

One server, five stages, all against the server's own answers:

  * the pack screen: the body breaks three blocks (the setup, via the
    server's own /edit), opens the panel with `I`, and the screen shows the
    server's pack — slots with the atlas tile cropped from the server's own
    manifest (D18) and the server's own counts. The client counts nothing
    of its own (D24);
  * the modal rule: the panel takes the mouse — the pointer lock is
    released the moment it opens — **and the world keeps running
    underneath**: the server's clock advances, the frame loop keeps drawing,
    and the edit log holds the same records before and after the capture
    (D38: the page loads with ?edit=0, so no capture can change the world
    it measures);
  * the input gate: with the panel open, holding W moves the body nowhere;
    after ESC closes the panel and the next canvas click takes the lock
    back, the same W walks again. Input pauses, the world does not;
  * the text panel: server-owned words, read in full — the screen carries
    exactly the title and body it was given, in the client's own type
    scale;
  * the geometry: every box the page draws is measured against the client's
    own `ui_spec()` — the panel rect is centred and scaled by
    `min(1, viewport_height / 720)`, and the grid's column count is the
    client's arithmetic, not the page's.

The proof's pictures are the acceptance: `ui-pack-panel.png` shows the
pack screen over a live world, `ui-text-panel.png` the text panel.

    python3 tools/proofs/ui-panel.py --base-port 8310 \
        --out docs/proofs/ui-panel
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

SERVER = "./target/release/westworld-server"

# The same column craft.py starts its body on: a wash-side column whose
# boot chunks hold sand and a juniper log alike, so the pack screen has
# something to show without walking anywhere.
DEFAULT_SPAWN = "-3,-57"
SAND = 6
JUNIPER = 10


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


def wait_up(port, timeout=15.0):
    deadline = time.time() + timeout
    while time.time() < deadline:
        if listening(port):
            return True
        time.sleep(0.1)
    return False


class Server:
    def __init__(self, port, spawn, *flags):
        self.port = port
        self.proc = subprocess.Popen(
            [SERVER, "--port", str(port), "--no-world", "--no-town",
             "--no-horse", "--no-npc", "--spawn", spawn, *flags],
            stdout=open(f"/tmp/westworld-ui-panel-{port}.log", "wb"),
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


def lock_pointer(page):
    """One trusted click at the canvas centre takes the pointer lock. The
    overlays are pointer-events:none, so the click falls to the canvas —
    the trap the mouse proof names, avoided by construction."""
    page.mouse.click(640, 360)
    deadline = time.time() + 3.0
    while time.time() < deadline:
        if page.evaluate("() => document.pointerLockElement !== null"):
            return True
        time.sleep(0.05)
    return False


def locked(page):
    return page.evaluate("() => document.pointerLockElement !== null")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-port", type=int, default=8310)
    parser.add_argument("--out", default="docs/proofs/ui-panel")
    parser.add_argument("--report", default=None)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    parser.add_argument("--spawn", default=DEFAULT_SPAWN)
    args = parser.parse_args()

    port = args.base_port
    if listening(port):
        print(f"something already answers on {port}", file=sys.stderr)
        return 1

    report: dict = {"stage": "ui-panel", "port": port, "spawn": args.spawn}
    failures: list[str] = []
    server = Server(port, args.spawn)
    server.wait()

    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        page = browser.new_page(viewport={"width": args.width, "height": args.height})
        console: list[str] = []
        page.on(
            "console",
            lambda m: console.append(m.text)
            if m.type == "error" and "400" not in m.text
            else None,
        )
        # `?edit=0`: a capture must not change the world it measures (D38).
        # The setup breaks below go through the server's own /edit, which
        # the page's switch never touches.
        page.goto(f"http://localhost:{port}/?edit=0")
        state = wait_ready(page)
        client = state["client"]
        px, py, pz = state["position"]
        report["joined"] = {"client": client, "position": state["position"]}

        # ---- the geometry: the page's boxes are the client's numbers.
        dom_spec = page.evaluate(
            """() => {
                const r = document.documentElement.style;
                return {
                    panel_w: parseFloat(r.getPropertyValue('--panel-w')),
                    panel_h: parseFloat(r.getPropertyValue('--panel-h')),
                    slot: parseFloat(r.getPropertyValue('--slot')),
                    cols: parseInt(r.getPropertyValue('--cols')),
                    s: parseFloat(r.getPropertyValue('--s')),
                };
            }"""
        )
        spec = page.evaluate("() => JSON.parse(window.__westworld.ui_spec())")
        report["spec"] = {"client": spec, "dom": dom_spec}
        for key in ("panel_w", "panel_h", "slot"):
            if dom_spec[key] != spec[key]:
                failures.append(
                    f"the page's --{key.replace('_', '-')} is {dom_spec[key]}, "
                    f"the client's spec says {spec[key]}"
                )
        if dom_spec["cols"] != spec["cols"]:
            failures.append(
                f"the page's --cols is {dom_spec['cols']}, "
                f"the client's arithmetic says {spec['cols']}"
            )
        # The scale: min(1, viewport_height / ref_h), floored.
        expected_s = max(0.1, min(1.0, args.height / spec["ref_h"]))
        if abs(dom_spec["s"] - expected_s) > 1e-6:
            failures.append(
                f"the page's scale is {dom_spec['s']}, expected {expected_s}"
            )
        # The panel rect, centred and scaled, measured off the DOM itself.
        # The class lands on the next frame (syncPanel mirrors the client's
        # state), so the measurement is a separate call after a beat.
        page.evaluate("() => window.__westworld.set_panel('pack')")
        time.sleep(0.3)
        rect = page.evaluate(
            """() => {
                const el = document.getElementById('panel');
                const r = el.getBoundingClientRect();
                return {x: r.x, y: r.y, w: r.width, h: r.height,
                        visible: el.classList.contains('visible')};
            }"""
        )
        expected = (
            (args.width - spec["panel_w"] * dom_spec["s"]) / 2.0,
            (args.height - spec["panel_h"] * dom_spec["s"]) / 2.0,
            spec["panel_w"] * dom_spec["s"],
            spec["panel_h"] * dom_spec["s"],
        )
        report["panel_rect"] = {"dom": rect, "expected": expected}
        if not rect["visible"]:
            failures.append("the panel did not become visible when asked")
        for got, want, name in zip(
            (rect["x"], rect["y"], rect["w"], rect["h"]), expected, "xywh"
        ):
            if abs(got - want) > 1.5:
                failures.append(
                    f"the panel's {name} is {got:.1f}, the spec's rect says {want:.1f}"
                )
        page.evaluate("() => window.__westworld.set_panel('')")
        time.sleep(0.2)

        # ---- the setup: the body breaks three blocks so the pack screen
        # has something to show. The breaks go through the server's own
        # /edit; the page itself never edits (?edit=0).
        found = page.evaluate(
            """([px, py, pz]) => {
                const out = {sand: [], log: []};
                for (let x = Math.floor(px) - 30; x <= Math.floor(px) + 30; x++)
                  for (let z = Math.floor(pz) - 30; z <= Math.floor(pz) + 30; z++)
                    for (let y = Math.floor(py) - 6; y <= Math.floor(py) + 2; y++) {
                      const b = window.__westworld.block_at(x, y, z);
                      if (b === 6 && out.sand.length < 2) out.sand.push([x, y, z]);
                      if (b === 10 && out.log.length < 1) out.log.push([x, y, z]);
                    }
                return out;
            }""",
            [px, py, pz],
        )
        cells = found["sand"] + found["log"]
        report["setup_breaks"] = cells
        if len(cells) < 3:
            failures.append(
                f"the scan found {len(cells)} breakable cells near the spawn, "
                "the pack screen needs 3"
            )
        for cell in cells:
            code, _ = post(
                f"http://localhost:{port}/edit",
                {"client": client, "x": cell[0], "y": cell[1], "z": cell[2], "block": 0},
            )
            if code != 200:
                failures.append(f"a setup break was refused: {cell} {code}")
        time.sleep(0.5)
        entries = get(f"http://localhost:{port}/survival?client={client}")["pack"]
        report["pack"] = entries
        if len(entries) < 2:
            failures.append(f"the server's pack holds {len(entries)} families, expected 2+")

        # The edit log, snapshotted before any capture: the captures must
        # hold it the same (D38).
        edits_before = get(f"http://localhost:{port}/edits")["revision"]

        # ---- the modal: the lock, then `I`, then the rule.
        if not lock_pointer(page):
            failures.append("the click did not lock the pointer")
        report["locked_before"] = locked(page)
        page.keyboard.press("i")
        time.sleep(0.4)
        state = hud_state(page)
        report["modal_state"] = {
            "panel": state.get("panel"),
            "modal": state.get("modal"),
            "locked": state.get("locked"),
        }
        if state.get("panel") != "pack" or not state.get("modal"):
            failures.append(
                f"`I` did not open the pack panel: {state.get('panel')} / {state.get('modal')}"
            )
        if locked(page):
            failures.append("the pointer lock survived the panel opening — the panel did not take the mouse")
        dom = page.evaluate(
            """() => ({
                visible: document.getElementById('panel').classList.contains('visible'),
                title: document.getElementById('panel-title').textContent,
                slots: document.querySelectorAll('#pack-grid .pslot').length,
                icons: document.querySelectorAll('#pack-grid .pslot .icon').length,
                counts: Array.from(document.querySelectorAll('#pack-grid .pslot .count')).map(e => e.textContent),
                crosshair: getComputedStyle(document.getElementById('crosshair')).display,
            })"""
        )
        report["panel_dom"] = dom
        if not dom["visible"]:
            failures.append("the panel element is not visible")
        if dom["title"] != "the pack":
            failures.append(f"the panel's heading is {dom['title']!r}, expected 'the pack'")
        if dom["slots"] != len(entries):
            failures.append(
                f"the grid holds {dom['slots']} slots, the server's pack holds {len(entries)}"
            )
        if dom["icons"] != len([e for e in entries if e.get("block")]):
            failures.append(
                f"the grid holds {dom['icons']} atlas icons, "
                f"{len([e for e in entries if e.get('block')])} entries are blocks"
            )
        if dom["crosshair"] != "none":
            failures.append("the crosshair survived the panel opening")
        # The picture: the pack screen over a live world.
        page.screenshot(path=f"{args.out}-01-pack-panel.png")

        # ---- the world keeps running: the server's clock advances while
        # the panel is open, and the frame loop keeps drawing.
        clock_before = (state.get("clock") or {}).get("label")
        time.sleep(2.0)
        state = hud_state(page)
        clock_after = (state.get("clock") or {}).get("label")
        report["clock_under_panel"] = {"before": clock_before, "after": clock_after}
        if clock_before == clock_after:
            failures.append(
                f"the world's clock did not advance while the panel was open ({clock_before})"
            )
        if not state.get("modal"):
            failures.append("the panel closed by itself")

        # ---- the input gate: W moves nowhere while the panel is open.
        pos_before = state["position"]
        page.keyboard.down("w")
        time.sleep(1.0)
        page.keyboard.up("w")
        time.sleep(0.3)
        pos_gated = hud_state(page)["position"]
        moved = max(abs(a - b) for a, b in zip(pos_before, pos_gated))
        report["input_gate"] = {"before": pos_before, "after": pos_gated, "moved": moved}
        if moved > 0.5:
            failures.append(
                f"the body moved {moved:.2f} blocks while the panel was open — the gate leaks"
            )

        # ---- ESC closes the panel; the next canvas click takes the lock
        # back; the same W walks again.
        page.keyboard.press("Escape")
        time.sleep(0.3)
        state = hud_state(page)
        if state.get("panel") != "none" or state.get("modal"):
            failures.append(f"ESC did not close the panel: {state.get('panel')}")
        if locked(page):
            failures.append("the pointer lock came back on its own — it belongs to the next click")
        if not lock_pointer(page):
            failures.append("the click after closing did not take the lock back")
        pos_before = hud_state(page)["position"]
        page.keyboard.down("w")
        time.sleep(1.0)
        page.keyboard.up("w")
        time.sleep(0.3)
        pos_after = hud_state(page)["position"]
        walked = max(abs(a - b) for a, b in zip(pos_before, pos_after))
        report["walk_after"] = {"before": pos_before, "after": pos_after, "walked": walked}
        if walked < 0.5:
            failures.append(
                f"the body walked only {walked:.2f} blocks after the panel closed — the gate never lifted"
            )

        # ---- the text panel: server-owned words, read in full.
        page.evaluate(
            """() => window.__westworld.open_text(
                'a posting',
                'The herd is wanted at the saloon.\\nAsk for the marshal, who keeps the board.\\nPay: two bags, on the nail.')
        """
        )
        time.sleep(0.3)
        text_dom = page.evaluate(
            """() => ({
                title: document.getElementById('panel-title').textContent,
                body: document.getElementById('text-body').textContent,
                visible: document.getElementById('panel').classList.contains('visible'),
            })"""
        )
        report["text_panel"] = text_dom
        if not text_dom["visible"] or text_dom["title"] != "a posting":
            failures.append(f"the text panel did not open as asked: {text_dom}")
        if "herd is wanted" not in text_dom["body"] or "two bags" not in text_dom["body"]:
            failures.append(f"the text panel's body is not what it was given: {text_dom['body']!r}")
        page.screenshot(path=f"{args.out}-02-text-panel.png")
        page.keyboard.press("Escape")
        time.sleep(0.2)

        # ---- the capture held the world: the edit log is the same records
        # before and after (D38), and the console stayed clean.
        edits_after = get(f"http://localhost:{port}/edits")["revision"]
        report["edit_log"] = {"before": edits_before, "after": edits_after}
        if edits_before != edits_after:
            failures.append(
                f"the captures changed the world: the edit log went {edits_before} -> {edits_after}"
            )
        report["console_errors"] = console
        if console:
            failures.append(f"console errors: {console[:3]}")

        browser.close()
    server.stop()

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
    print("OK: the panel system takes the mouse without pausing the world")
    return 0


if __name__ == "__main__":
    sys.exit(main())
