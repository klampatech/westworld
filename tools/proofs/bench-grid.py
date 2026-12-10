#!/usr/bin/env python3
"""Phase 1b, unit 2, proved: the shaped grid — the bench the server answers.

One server, five stages, all against the server's own answers:

  * the drops: the body breaks a juniper log, two sands and a hardpan
    through the server's own /edit, so the bench has something to lay out;
  * the bench opens on `B`: the panel takes the mouse — the pointer lock is
    released the moment it opens — **and the world keeps running
    underneath**: the server's clock advances, the frame loop keeps drawing,
    and holding W moves the body nowhere (the input gate, the same rule the
    pack screen proved in unit 1);
  * the wrong cells: the log goes in the **bottom-right**, the swing is
    refused, and the refusal says *why* — where the log is and where saw
    planks wants it. The refusal is part of the feature (UI-DESIGN § 4.2);
  * the right cells: the log is picked back up and laid in the **top-left**,
    the result slot previews two planks, the swing is granted, and the pack
    holds the planks — the server spent the log and made the planks (D30:
    the server decides, the client performs);
  * the refusals at the API: a grid the pack cannot feed, a grid that is not
    nine cells, a craft that asks for neither a grid nor a recipe, an unknown
    recipe, a client that never joined, and the craft bar's recipe path —
    every one refused, not half-run. The recipe table publishes its shapes
    (D24), and the edit log holds the same records before and after the
    captures (D38: the page loads with ?edit=0).

The proof's pictures are the acceptance: `bench-grid-02-wrong-cell.png`
shows the log in the wrong cell with the refusal, `bench-grid-04-shaped.png`
the log in the right cell with the preview, `bench-grid-05-crafted.png` the
granted craft in the pack.

    python3 tools/proofs/bench-grid.py --base-port 8320 \
        --out docs/proofs/bench-grid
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

# The same column craft.py and ui-panel.py start their body on: a wash-side
# column whose boot chunks hold sand and a juniper log alike, so the bench
# has something to lay out without walking anywhere.
DEFAULT_SPAWN = "-3,-57"
SAND = 6
HARDPAN = 7
JUNIPER = 10
PLANK = 12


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
             "--no-horse", "--no-npc", "--spawn", spawn, "--hour", "11",
             *flags],
            stdout=open(f"/tmp/westworld-bench-grid-{port}.log", "wb"),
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


def pack(port, client):
    return get(f"http://localhost:{port}/survival?client={client}")["pack"]


def count_of(entries, item_id):
    for entry in entries:
        if entry["id"] == item_id:
            return entry["count"]
    return 0


def bench_dom(page):
    return page.evaluate(
        """() => ({
            visible: document.getElementById('bench').classList.contains('visible'),
            cells: document.querySelectorAll('#bench-grid .bslot').length,
            cell_px: (() => {
                const el = document.querySelector('#bench-grid .bslot');
                if (!el) return null;
                // The content box: the spec's slot is the cell's face, and
                // the border is chrome (clientWidth excludes it).
                return [el.clientWidth, el.clientHeight];
            })(),
            result_gap: (() => {
                const grid = document.getElementById('bench-grid');
                const result = document.getElementById('bench-result');
                if (!grid || !result) return null;
                return result.getBoundingClientRect().left - grid.getBoundingClientRect().right;
            })(),
            result_count: document.querySelector('#bench-result .count')?.textContent ?? null,
            result_title: document.getElementById('bench-result').title,
            note: document.getElementById('bench-note').textContent,
            strip: Array.from(document.querySelectorAll('#bench-pack .pslot')).map(e => ({
                item: e.dataset.item, count: e.querySelector('.count')?.textContent,
                spent: e.classList.contains('spent'),
            })),
        })"""
    )


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-port", type=int, default=8320)
    parser.add_argument("--out", default="docs/proofs/bench-grid")
    parser.add_argument("--report", default=None)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    parser.add_argument("--spawn", default=DEFAULT_SPAWN)
    args = parser.parse_args()

    port = args.base_port
    if listening(port):
        print(f"something already answers on {port}", file=sys.stderr)
        return 1

    report: dict = {"stage": "bench-grid", "port": port, "spawn": args.spawn}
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

        # ---- the geometry: the bench's boxes are the client's numbers, and
        # the result slot sits 24 px from the grid (UI-DESIGN § 6).
        spec = page.evaluate("() => JSON.parse(window.__westworld.ui_spec())")
        report["spec"] = spec
        scale = max(0.1, min(1.0, args.height / spec["ref_h"]))
        page.evaluate("() => window.__westworld.set_panel('bench')")
        time.sleep(0.3)
        dom = bench_dom(page)
        report["geometry"] = {"dom": dom, "scale": scale}
        if not dom["visible"]:
            failures.append("the bench did not become visible when asked")
        if dom["cells"] != 9:
            failures.append(f"the bench grid holds {dom['cells']} cells, expected 9")
        if dom["cell_px"] is None:
            failures.append("the bench grid has no cell to measure")
        else:
            want = spec["slot"] * scale
            for got, name in zip(dom["cell_px"], ("width", "height")):
                if abs(got - want) > 1.5:
                    failures.append(
                        f"the bench cell's {name} is {got:.1f}, the spec's slot says {want:.1f}"
                    )
        if dom["result_gap"] is None:
            failures.append("the result slot is missing")
        elif abs(dom["result_gap"] - 24 * scale) > 2.0:
            failures.append(
                f"the result slot sits {dom['result_gap']:.1f} px from the grid, "
                f"UI-DESIGN § 6 proposes {24 * scale:.1f}"
            )
        page.evaluate("() => window.__westworld.set_panel('')")
        time.sleep(0.2)

        # ---- the setup: the body breaks a log, two sands and a hardpan so
        # the bench has something to lay out. The breaks go through the
        # server's own /edit; the page itself never edits (?edit=0).
        found = page.evaluate(
            """([px, py, pz]) => {
                const out = {sand: [], log: [], hardpan: []};
                for (let x = Math.floor(px) - 30; x <= Math.floor(px) + 30; x++)
                  for (let z = Math.floor(pz) - 30; z <= Math.floor(pz) + 30; z++)
                    for (let y = Math.floor(py) - 6; y <= Math.floor(py) + 2; y++) {
                      const b = window.__westworld.block_at(x, y, z);
                      if (b === 6 && out.sand.length < 2) out.sand.push([x, y, z]);
                      if (b === 7 && out.hardpan.length < 1) out.hardpan.push([x, y, z]);
                      if (b === 10 && out.log.length < 1) out.log.push([x, y, z]);
                    }
                return out;
            }""",
            [px, py, pz],
        )
        cells = found["log"] + found["sand"] + found["hardpan"]
        report["setup_breaks"] = cells
        if len(found["log"]) < 1 or len(found["sand"]) < 2 or len(found["hardpan"]) < 1:
            failures.append(
                f"the scan found log={len(found['log'])} sand={len(found['sand'])} "
                f"hardpan={len(found['hardpan'])} near the spawn; the bench needs 1/2/1"
            )
        if failures:
            report["console_errors"] = console
            print(json.dumps(report, indent=2), file=sys.stderr)
            for f in failures:
                print("FAIL: " + f, file=sys.stderr)
            browser.close()
            server.stop()
            return 1
        for cell in cells:
            code, _ = post(
                f"http://localhost:{port}/edit",
                {"client": client, "x": cell[0], "y": cell[1], "z": cell[2], "block": 0},
            )
            if code != 200:
                failures.append(f"a setup break was refused: {cell} {code}")
        time.sleep(0.5)
        entries = pack(port, client)
        report["pack_after_breaks"] = entries
        if count_of(entries, JUNIPER) != 1:
            failures.append(f"the pack holds {count_of(entries, JUNIPER)} logs, expected 1")

        # The edit log, snapshotted before any capture: the captures must
        # hold it the same (D38).
        edits_before = get(f"http://localhost:{port}/edits")["revision"]

        # ---- the bench opens on `B`, and takes the mouse.
        if not lock_pointer(page):
            failures.append("the click did not lock the pointer")
        page.keyboard.press("b")
        time.sleep(0.4)
        state = hud_state(page)
        report["bench_state"] = {
            "panel": state.get("panel"),
            "modal": state.get("modal"),
            "locked": state.get("locked"),
        }
        if state.get("panel") != "bench" or not state.get("modal"):
            failures.append(
                f"`B` did not open the bench: {state.get('panel')} / {state.get('modal')}"
            )
        if locked(page):
            failures.append(
                "the pointer lock survived the bench opening — the bench did not take the mouse"
            )
        dom = bench_dom(page)
        report["bench_dom"] = dom
        if not dom["visible"]:
            failures.append("the bench element is not visible")
        if len(dom["strip"]) != len(entries):
            failures.append(
                f"the bench's pack strip holds {len(dom['strip'])} slots, "
                f"the server's pack holds {len(entries)}"
            )
        # The picture: the bench over a live world, the grid empty.
        page.screenshot(path=f"{args.out}-01-empty.png")

        # ---- the world keeps running: the server's clock advances while
        # the bench is open, and the frame loop keeps drawing.
        clock_before = (state.get("clock") or {}).get("label")
        time.sleep(2.5)
        state = hud_state(page)
        clock_after = (state.get("clock") or {}).get("label")
        report["clock_under_bench"] = {"before": clock_before, "after": clock_after}
        if clock_before == clock_after:
            failures.append(
                f"the world's clock did not advance while the bench was open ({clock_before})"
            )
        if not state.get("modal"):
            failures.append("the bench closed by itself")

        # ---- the input gate: W moves nowhere while the bench is open.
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
                f"the body moved {moved:.2f} blocks while the bench was open — the gate leaks"
            )

        # ---- the wrong cells: the log goes in the bottom-right, and the
        # swing is refused with the reason — where the log is, and where saw
        # planks wants it.
        page.click("#bench-pack .pslot[data-item='10']")
        time.sleep(0.2)
        held = page.evaluate(
            "() => document.getElementById('bench-note').textContent"
        )
        report["held"] = held
        if "juniper log" not in held:
            failures.append(f"the hand does not carry the log: {held!r}")
        page.click("#bench-grid .bslot:nth-child(9)")
        time.sleep(0.2)
        dom = bench_dom(page)
        report["wrong_cell"] = dom
        if dom["result_count"] is not None:
            failures.append(
                f"the result slot previews {dom['result_count']} for a log in the wrong cell"
            )
        page.screenshot(path=f"{args.out}-02-wrong-cell.png")
        page.click("#bench-swing")
        try:
            page.wait_for_function(
                "() => document.getElementById('bench-note').textContent.includes('saw planks')",
                timeout=5000,
            )
        except Exception:
            failures.append("the refusal never reached the bench's note line")
        dom = bench_dom(page)
        note = page.evaluate("() => document.getElementById('bench-note').textContent")
        hud_note = page.evaluate("() => document.getElementById('note').textContent")
        report["refusal"] = {"bench_note": note, "hud_note": hud_note}
        for wanted in ("saw planks", "top-left", "bottom-right", "juniper_log"):
            if wanted not in note:
                failures.append(f"the refusal does not say {wanted!r}: {note!r}")
        if "the server refused" not in hud_note:
            failures.append(f"the HUD note does not carry the refusal: {hud_note!r}")
        page.screenshot(path=f"{args.out}-03-refusal.png")

        # ---- the right cells: the log is picked back up and laid in the
        # top-left; the result slot previews two planks.
        page.click("#bench-grid .bslot:nth-child(9)")
        time.sleep(0.2)
        page.click("#bench-grid .bslot:nth-child(1)")
        time.sleep(0.2)
        dom = bench_dom(page)
        report["shaped"] = dom
        if dom["result_count"] != "2":
            failures.append(
                f"the result slot previews {dom['result_count']!r} for the sawn shape, expected '2'"
            )
        if "saw planks" not in dom["result_title"]:
            failures.append(f"the result slot's title is {dom['result_title']!r}")
        log_slot = next((s for s in dom["strip"] if s["item"] == "10"), None)
        if log_slot is None or log_slot["count"] != "0" or not log_slot["spent"]:
            failures.append(
                f"the strip's log slot does not read spent with the log in the grid: {log_slot}"
            )
        page.screenshot(path=f"{args.out}-04-shaped.png")

        # ---- the swing is granted: the server spends the log and makes the
        # planks; the pack holds them, and the bench says so.
        page.click("#bench-swing")
        deadline = time.time() + 5.0
        while time.time() < deadline:
            entries = pack(port, client)
            if count_of(entries, PLANK) == 2:
                break
            time.sleep(0.1)
        entries = pack(port, client)
        report["pack_after_craft"] = entries
        if count_of(entries, PLANK) != 2:
            failures.append(
                f"the craft did not land in the pack: {count_of(entries, PLANK)} planks, expected 2"
            )
        if count_of(entries, JUNIPER) != 0:
            failures.append(f"the log was not spent: {count_of(entries, JUNIPER)} left")
        try:
            page.wait_for_function(
                "() => document.getElementById('bench-note').textContent.includes('made')",
                timeout=5000,
            )
        except Exception:
            failures.append("the granted craft never reached the bench's note line")
        # The pack arrives in the next /survival poll (the client polls four
        # times a second): wait for the strip to carry the planks, do not
        # assume the poll landed.
        try:
            page.wait_for_function(
                """() => Array.from(document.querySelectorAll('#bench-pack .pslot'))
                        .some(e => e.dataset.item === '12'
                                   && e.querySelector('.count')?.textContent === '2')""",
                timeout=5000,
            )
        except Exception:
            failures.append("the strip never showed the planks the server made")
        dom = bench_dom(page)
        report["crafted"] = dom
        if dom["result_count"] is not None:
            failures.append("the grid did not clear after the granted craft")
        plank_slot = next((s for s in dom["strip"] if s["item"] == "12"), None)
        if plank_slot is None or plank_slot["count"] != "2":
            failures.append(f"the strip does not show the planks: {dom['strip']}")
        page.screenshot(path=f"{args.out}-05-crafted.png")

        # ---- the refusals at the API: every one refused, not half-run.
        # The grid path with a shape the pack cannot feed.
        code, why = post(
            f"http://localhost:{port}/craft",
            {"client": client, "grid": [JUNIPER] + [None] * 8},
        )
        report["grid_pack_short"] = {"status": code, "why": why}
        if code != 400 or "does not hold" not in why:
            failures.append(f"the grid-without-the-pack was answered {code}: {why}")
        # The grid path with a grid that matches no shape.
        code, why = post(
            f"http://localhost:{port}/craft",
            {"client": client, "grid": [PLANK] + [None] * 8},
        )
        report["grid_no_shape"] = {"status": code, "why": why}
        # Since unit 3 the nearest recipe to a lone plank is the stick it
        # splits into — the refusal names the shape the graph wanted.
        if code != 400 or "make a stick" not in why:
            failures.append(f"the near-miss grid was answered {code}: {why}")
        # A grid that is not nine cells.
        code, why = post(
            f"http://localhost:{port}/craft",
            {"client": client, "grid": [None] * 8},
        )
        report["grid_wrong_size"] = {"status": code, "why": why}
        if code != 400 or "nine cells" not in why:
            failures.append(f"the eight-cell grid was answered {code}: {why}")
        # A craft that asks for neither.
        code, why = post(f"http://localhost:{port}/craft", {"client": client})
        report["craft_neither"] = {"status": code, "why": why}
        if code != 400:
            failures.append(f"the neither craft was answered {code}: {why}")
        # An unknown recipe.
        code, why = post(
            f"http://localhost:{port}/craft",
            {"client": client, "recipe": "no_such_recipe"},
        )
        report["craft_unknown"] = {"status": code, "why": why}
        if code != 400:
            failures.append(f"the unknown recipe was answered {code}")
        # The craft bar's recipe path still answers (the log is spent).
        code, why = post(
            f"http://localhost:{port}/craft",
            {"client": client, "recipe": "saw_planks"},
        )
        report["craft_recipe_path"] = {"status": code, "why": why}
        if code != 400 or "does not hold" not in why:
            failures.append(f"the recipe path was answered {code}: {why}")
        # The control (D38): a client that never joined cannot craft.
        code, why = post(
            f"http://localhost:{port}/craft",
            {"client": "never-joined", "grid": [JUNIPER] + [None] * 8},
        )
        report["craft_never_joined"] = {"status": code, "why": why}
        if code != 400:
            failures.append(f"a client that never joined crafted: {code}")
        # The table publishes its shapes (D24), and the counts ride beside.
        table = get(f"http://localhost:{port}/crafts")
        report["crafts_table"] = [
            {"id": r["id"], "shape": r.get("shape"), "inputs": r["inputs"]} for r in table
        ]
        for r in table:
            if not r.get("shape"):
                failures.append(f"recipe {r['id']} publishes no shape")
        ids = [r["id"] for r in table]
        if ids != ["saw_planks", "smelt_glass", "press_adobe", "frame_lamp",
                   "split_stick", "make_hammer"]:
            failures.append(f"the recipe table is not the graph: {ids}")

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
    print("OK: the bench lays a shape out, the server answers it, and the refusal says why")
    return 0


if __name__ == "__main__":
    sys.exit(main())
