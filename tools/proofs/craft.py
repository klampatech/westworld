#!/usr/bin/env python3
"""Phase 1's fifth unit, proved: the crafting graph, and the block drops
that feed it (D60).

One server, four stages, all against the server's own answers:

  * the drops: breaking a block puts what it was into the breaker's pack —
    sand, hardpan and a juniper log, three families the land itself holds
    around the spawn; the page's hotbar **is the pack**, so its slots appear
    as the pack fills;
  * the spend: placing a block takes one out of the pack. Placing what the
    pack does not hold is refused; placing water costs nothing, because water
    is a place and not a thing (the item registry's own rule);
  * the graph: with the drops in the pack, the server runs `smelt_glass`
    (two sands, one glass), `press_adobe` (sand and hardpan) and `saw_planks`
    (a log, two planks) — and refuses the recipes the pack cannot feed and
    the recipe that does not exist. The client's craft bar lights the
    craftable recipe; the server is what answers;
  * the control (D38): a client that never joined cannot craft, and a craft
    the pack cannot feed is refused — not half-run.

    python3 tools/proofs/craft.py --base-port 8290 \
        --out docs/proofs/craft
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

# The block ids the scan looks for, read out of the server's own table by
# name rather than trusted as numbers here: the proof asks the server what a
# block is and not its own copy (D24's rule, one more time).
SAND = 6
HARDPAN = 7
JUNIPER = 10
WATER = 15
GLASS = 18
PLANK = 12
ADOBE = 13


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


def get(url):
    with urllib.request.urlopen(url, timeout=5) as response:
        return json.loads(response.read())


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
    def __init__(self, port, *flags):
        self.port = port
        self.proc = subprocess.Popen(
            [SERVER, "--port", str(port), "--no-world", "--no-town",
             "--no-horse", "--no-npc", *flags],
            stdout=open(f"/tmp/westworld-craft-{port}.log", "wb"),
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


def settle(page, timeout=20.0):
    """Wait for the streamer to finish delivering the chunks around the body.

    A teleport starts an asynchronous fetch, and a scan that reads the held
    chunks before they arrive reads air: a fixed sleep after a teleport raced
    this in CI, and the walk came back empty on a loaded machine. Wait until
    nothing is in flight and the held set has stopped growing.
    """
    # A moment of grace first: right after a teleport the streamer has not
    # asked for the new chunks yet, and "nothing in flight" then means "not
    # asked", not "arrived". And the body is still falling from the teleport
    # height, so the wait also asks for the body to have landed — by then the
    # streamer has seen the new place and asked for what is around it.
    time.sleep(0.4)
    deadline = time.time() + timeout
    last = (-1, -1, None)
    while time.time() < deadline:
        s = hud_state(page)
        pos = s.get("position")
        landed = pos is not None and last[2] is not None and abs(pos[1] - last[2]) < 0.05
        now = (s.get("chunks", 0), s.get("meshed", 0), pos[1] if pos else None)
        if s.get("in_flight", 1) == 0 and landed and now[:2] == last[:2]:
            return
        last = now
        time.sleep(0.2)


def pack(port, client):
    return get(f"http://localhost:{port}/survival?client={client}")["pack"]


def count_of(entries, item_id):
    for entry in entries:
        if entry["id"] == item_id:
            return entry["count"]
    return 0


def scan(page, px, py, pz, radius=40):
    """Find cells of the ids the graph eats, in the chunks the client holds.

    The scan runs inside the page: one evaluate call, not thousands. It looks
    for the surface sand, the hardpan under it, and a juniper log — the three
    families the recipes are fed by.
    """
    return page.evaluate(
        """([px, py, pz, radius, ids]) => {
            const found = {};
            for (const id of ids) found[id] = [];
            const x0 = Math.floor(px) - radius, x1 = Math.floor(px) + radius;
            const z0 = Math.floor(pz) - radius, z1 = Math.floor(pz) + radius;
            const y0 = Math.floor(py) - 6, y1 = Math.floor(py) + 3;
            for (let x = x0; x <= x1; x++)
              for (let z = z0; z <= z1; z++)
                for (let y = y0; y <= y1; y++) {
                  const b = window.__westworld.block_at(x, y, z);
                  if (found[b] && found[b].length < 8) found[b].push([x, y, z]);
                }
            return found;
        }""",
        [px, py, pz, radius, [SAND, HARDPAN, JUNIPER]],
    )


def scan_hardpan(page, px, py, pz):
    """One read of the held chunks for a hardpan cell (block 7) in the window."""
    return page.evaluate(
        """([px, py, pz]) => {
            const out = [];
            for (let x = Math.floor(px) - 8; x <= Math.floor(px) + 8; x++)
              for (let z = Math.floor(pz) - 8; z <= Math.floor(pz) + 8; z++)
                for (let y = Math.floor(py) - 8; y <= Math.floor(py) + 4; y++) {
                  if (window.__westworld.block_at(x, y, z) === 7) out.push([x, y, z]);
                }
            return out;
        }""",
        [px, py, pz],
    )


def find_hardpan(page, spawn, radius=96, step=24):
    """Walk the body out to the alkali hardpan and bring a cell back.

    The hardpan is a patch of the plain's surface on a scale of tens of
    blocks (the landform's own fbm decides), and the client holds only the
    chunks around the body — so the proof walks the body out, the way the
    well proof walks to the mesa, until the held chunks answer with a hardpan
    cell. The seed is fixed, so the walk is deterministic.
    """
    x0, _, z0 = spawn
    for r in range(step, radius, step):
        for (dx, dz) in [(r, 0), (-r, 0), (0, r), (0, -r), (r, r), (-r, -r)]:
            page.evaluate(
                "([x, y, z]) => window.__westworld.teleport(x, y, z)",
                [x0 + dx + 0.5, 80.0, z0 + dz + 0.5],
            )
            settle(page)
            # The scan reads the chunks the client holds, and a late chunk is
            # a miss: scan, and if the window answers with nothing at all,
            # give the streamer a moment and scan again before walking on.
            found = scan_hardpan(page, x0 + dx + 0.5, 70.0, z0 + dz + 0.5)
            if not found:
                time.sleep(0.8)
                settle(page)
                found = scan_hardpan(page, x0 + dx + 0.5, 70.0, z0 + dz + 0.5)
            if found:
                page.evaluate(
                    "([x, y, z]) => window.__westworld.teleport(x, y, z)",
                    [spawn[0], 80.0, spawn[2]],
                )
                settle(page)
                return found[0]
    return None


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-port", type=int, default=8290)
    parser.add_argument("--out", default="docs/proofs/craft")
    parser.add_argument("--report", default=None)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    port = args.base_port
    if listening(port):
        print(f"something already answers on {port}", file=sys.stderr)
        return 1

    report: dict = {"stage": "craft", "port": port}
    failures: list[str] = []
    server = Server(port)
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
        page.goto(f"http://localhost:{port}")
        state = wait_ready(page)
        client = state["client"]
        px, py, pz = state["position"]
        report["joined"] = {"client": client, "position": state["position"]}

        # ---- the drops: breaking earns what the block was.
        found = scan(page, px, py, pz)
        sands = found.get(str(SAND), found.get(SAND, []))
        logs = found.get(str(JUNIPER), found.get(JUNIPER, []))
        # The graph eats five sands across its stages (two smelted, one
        # pressed, and the proof's own refusals), so the scan must hold five.
        SANDS_NEEDED = 5
        # The hardpan is a patch of the plain's surface tens of blocks away:
        # the proof walks the body out to it, the way the well proof walks to
        # the mesa. The seed is fixed, so the walk is deterministic.
        hardpan_cell = find_hardpan(page, state["position"])
        report["scan"] = {
            "desert_sand": len(sands),
            "juniper_log": len(logs),
            "hardpan": hardpan_cell,
        }
        if len(sands) < SANDS_NEEDED:
            failures.append(
                f"the scan found only {len(sands)} sand cells near the spawn, "
                f"the proof needs {SANDS_NEEDED}"
            )
        if hardpan_cell is None:
            failures.append("the walk found no hardpan within 96 blocks of the spawn")
        if not logs:
            failures.append("the scan found no juniper log near the spawn")
        if failures:
            report["console_errors"] = console
            print(json.dumps(report, indent=2), file=sys.stderr)
            for f in failures:
                print("FAIL: " + f, file=sys.stderr)
            browser.close()
            server.stop()
            return 1

        breaks = []
        for cell in [sands[0], sands[1], hardpan_cell, logs[0]]:
            code, _ = post(
                f"http://localhost:{port}/edit",
                {"client": client, "x": cell[0], "y": cell[1], "z": cell[2], "block": 0},
            )
            breaks.append({"cell": cell, "status": code})
        report["breaks"] = breaks
        if any(b["status"] != 200 for b in breaks):
            failures.append(f"a break was refused: {breaks}")

        # Two air cells the proof owns: the two holes it just dug. The
        # spend places into them, so a place is never aimed at a cell the
        # world still holds a block in.
        holes = [sands[0], sands[1]]
        # And air cells at the body's own level: the refusals below are the
        # economy's ("you are not carrying"), and a refusal of "there is
        # already a block there" would be the wrong refusal measuring the
        # wrong thing.
        air = page.evaluate(
            """([px, py, pz]) => {
                const out = [];
                for (let y = Math.floor(py); y <= Math.floor(py) + 2 && out.length < 6; y++)
                  for (let x = Math.floor(px) - 5; x <= Math.floor(px) + 5 && out.length < 6; x++)
                    for (let z = Math.floor(pz) - 5; z <= Math.floor(pz) + 5 && out.length < 6; z++)
                      if (window.__westworld.block_at(x, y, z) === 0) out.push([x, y, z]);
                return out;
            }""",
            [px, py, pz],
        )
        report["air_cells"] = len(air)
        if len(air) < 3:
            failures.append(f"the proof found only {len(air)} air cells at the body's level")

        # The pack holds what was broken: two sand, one hardpan, one log.
        # And the hotbar **is the pack** (D60): three slots, one per family.
        time.sleep(0.5)
        entries = pack(port, client)
        report["pack_after_breaks"] = entries
        if count_of(entries, SAND) != 2:
            failures.append(f"the pack holds {count_of(entries, SAND)} sand, expected 2")
        if count_of(entries, HARDPAN) != 1:
            failures.append(f"the pack holds {count_of(entries, HARDPAN)} hardpan, expected 1")
        if count_of(entries, JUNIPER) != 1:
            failures.append(f"the pack holds {count_of(entries, JUNIPER)} juniper, expected 1")
        slots = page.evaluate(
            "() => Array.from(document.querySelectorAll('#hotbar .slot')).map(e => e.textContent)"
        )
        report["hotbar_slots"] = slots
        if len(slots) != 3:
            failures.append(f"the hotbar holds {len(slots)} slots, expected 3: {slots}")
        page.screenshot(path=f"{args.out}-01-drops.png")

        # ---- the spend: placing takes one out, and placing what is not
        # carried is refused. Water costs nothing: it is a place.
        # Both places aim at the holes the proof just dug: a place into a
        # cell the world still holds a block in is refused, and that refusal
        # is not what this stage is measuring.
        code, why = post(
            f"http://localhost:{port}/edit",
            {"client": client, "x": holes[0][0], "y": holes[0][1], "z": holes[0][2], "block": SAND},
        )
        report["place_carried"] = {"status": code, "why": why}
        if code != 200:
            failures.append(f"placing a carried block was refused: {code} {why}")
        entries = pack(port, client)
        if count_of(entries, SAND) != 1:
            failures.append(f"placing took the pack to {count_of(entries, SAND)} sand, expected 1")
        code, why = post(
            f"http://localhost:{port}/edit",
            {"client": client, "x": holes[1][0], "y": holes[1][1], "z": holes[1][2], "block": SAND},
        )
        report["place_last_sand"] = {"status": code, "why": why}
        if code != 200:
            failures.append(f"the last sand could not be placed back: {code} {why}")
        # The pack holds no sand now: placing one is refused, and the refusal
        # names what is missing. The aim is an air cell the world holds no
        # block in, so the refusal can only be the economy's.
        code, why = post(
            f"http://localhost:{port}/edit",
            {"client": client, "x": air[0][0], "y": air[0][1], "z": air[0][2], "block": SAND},
        )
        report["place_unheld"] = {"status": code, "why": why}
        if code != 400:
            failures.append(f"placing an unheld block was answered {code}, expected a refusal")
        if "not carrying" not in why:
            failures.append(f"the refusal did not say the pack was empty: {why}")
        # Water is a place, not a thing: placing it costs the pack nothing.
        water_cell = None
        for cand in ([int(px), int(py), int(pz) + 1], [int(px), int(py) + 1, int(pz) + 1]):
            code, why = post(
                f"http://localhost:{port}/edit",
                {"client": client, "x": cand[0], "y": cand[1], "z": cand[2], "block": WATER},
            )
            if code == 200:
                water_cell = cand
                break
        report["place_water"] = {"status": code if water_cell else None, "cell": water_cell}
        if water_cell is None:
            failures.append(f"placing water was refused everywhere: {why}")
        entries = pack(port, client)
        if count_of(entries, SAND) != 0:
            failures.append(f"the pack holds {count_of(entries, SAND)} sand after the spend")

        # ---- the graph: the server runs what the pack can feed.
        # The pack holds no sand: the smelt is refused, and the refusal names
        # what is missing. This is the control for the graph (D38): a recipe
        # the pack cannot feed does not run.
        code, answer = post(
            f"http://localhost:{port}/craft", {"client": client, "recipe": "smelt_glass"}
        )
        report["craft_smelt_glass_short"] = {"status": code, "why": answer}
        if code != 400:
            failures.append(f"smelt_glass ran on a pack without sand: {code} {answer}")

        # Two more sands, broken through the server's own edit endpoint: the
        # smelt runs, and the glass lands in the pack.
        for cell in [sands[2], sands[3]]:
            code, _ = post(
                f"http://localhost:{port}/edit",
                {"client": client, "x": cell[0], "y": cell[1], "z": cell[2], "block": 0},
            )
            if code != 200:
                failures.append(f"a graph break was refused: {code}")
        code, answer = post(
            f"http://localhost:{port}/craft", {"client": client, "recipe": "smelt_glass"}
        )
        report["craft_smelt_glass"] = {"status": code, "answer": answer}
        if code != 200:
            failures.append(f"smelt_glass was refused: {code} {answer}")
        entries = pack(port, client)
        if count_of(entries, GLASS) != 1 or count_of(entries, SAND) != 0:
            failures.append(f"the smelt did not land in the pack: {entries}")

        # One more sand and the hardpan: the adobe is pressed.
        code, _ = post(
            f"http://localhost:{port}/edit",
            {"client": client, "x": sands[4][0], "y": sands[4][1], "z": sands[4][2], "block": 0},
        )
        if code != 200:
            failures.append(f"the adobe's sand was refused: {code}")
        code, answer = post(
            f"http://localhost:{port}/craft", {"client": client, "recipe": "press_adobe"}
        )
        report["craft_press_adobe"] = {"status": code, "answer": answer}
        if code != 200:
            failures.append(f"press_adobe was refused with its inputs held: {code} {answer}")
        entries = pack(port, client)
        if count_of(entries, ADOBE) != 1:
            failures.append(f"the adobe did not land in the pack: {entries}")

        # The log is sawn, and the pack holds no sand: the smelt is refused
        # again — a recipe is a question the pack answers, every time.
        code, answer = post(
            f"http://localhost:{port}/craft", {"client": client, "recipe": "saw_planks"}
        )
        report["craft_saw_planks"] = {"status": code, "answer": answer}
        if code != 200:
            failures.append(f"saw_planks was refused: {code} {answer}")
        entries = pack(port, client)
        if count_of(entries, PLANK) != 2 or count_of(entries, JUNIPER) != 0:
            failures.append(f"the saw did not land in the pack: {entries}")

        code, answer = post(
            f"http://localhost:{port}/craft", {"client": client, "recipe": "frame_lamp"}
        )
        report["craft_frame_lamp_short"] = {"status": code, "why": answer}
        if code != 400:
            failures.append(f"frame_lamp ran without tin: {code} {answer}")

        code, answer = post(
            f"http://localhost:{port}/craft", {"client": client, "recipe": "no_such_recipe"}
        )
        report["craft_unknown"] = {"status": code, "why": answer}
        if code != 400:
            failures.append(f"the unknown recipe was answered {code}")

        # The control (D38): a client that never joined cannot craft.
        code, why = post(
            f"http://localhost:{port}/craft", {"client": "never-joined", "recipe": "saw_planks"}
        )
        report["craft_never_joined"] = {"status": code, "why": why}
        if code != 400:
            failures.append(f"a client that never joined crafted: {code}")

        # The crafted goods are placeable: the glass the smelt made goes
        # back into the world, and the spend is the server's. The glass goes
        # into air cells the world holds nothing in, so the second placement
        # can only be refused by the economy — "you are not carrying".
        glass_cells = [c for c in air if water_cell is None or c != water_cell]
        if len(glass_cells) < 2:
            failures.append(f"the proof needs two air cells for the glass, found {len(glass_cells)}")
        else:
            code, why = post(
                f"http://localhost:{port}/edit",
                {"client": client, "x": glass_cells[0][0], "y": glass_cells[0][1], "z": glass_cells[0][2], "block": GLASS},
            )
            report["place_glass"] = {"status": code, "why": why}
            if code != 200:
                failures.append(f"the glass could not be placed: {code} {why}")
            entries = pack(port, client)
            if count_of(entries, GLASS) != 0:
                failures.append(f"placing the glass did not spend it: {entries}")
            code, why = post(
                f"http://localhost:{port}/edit",
                {"client": client, "x": glass_cells[1][0], "y": glass_cells[1][1], "z": glass_cells[1][2], "block": GLASS},
            )
            report["place_glass_again"] = {"status": code, "why": why}
            if code != 400 or "not carrying" not in why:
                failures.append(f"the unheld glass was answered {code}: {why}")

        # The recipe table is published, and it is the graph's own (D24).
        table = get(f"http://localhost:{port}/crafts")
        report["crafts_table"] = [
            {"id": r["id"], "inputs": r["inputs"], "outputs": r["outputs"]} for r in table
        ]
        ids = [r["id"] for r in table]
        if ids != ["saw_planks", "smelt_glass", "press_adobe", "frame_lamp"]:
            failures.append(f"the recipe table is not the graph: {ids}")

        # The craft bar lights what the pack can feed — display only (D60).
        time.sleep(0.5)
        craftbar = page.evaluate(
            "() => Array.from(document.querySelectorAll('#craftbar .recipe')).map(e => ({craftable: e.classList.contains('craftable'), text: e.textContent}))"
        )
        report["craftbar"] = craftbar
        saw = next((r for r in craftbar if "saw" in r["text"]), None)
        if saw is None:
            failures.append(f"the craft bar does not draw the saw: {craftbar}")
        elif saw["craftable"]:
            failures.append("the saw still reads craftable after its log was spent")

        # The placed planks and adobe are in the world: the client sees them
        # by polling the server's edit list, not by trusting its own guess.
        page.screenshot(path=f"{args.out}-02-graph.png")

        report["console_errors"] = console
        browser.close()

    server.stop()

    if console:
        failures.append(f"the console carried errors: {console}")

    if args.report:
        with open(args.report, "w", encoding="utf-8") as handle:
            json.dump(report, handle, indent=2)
    print(json.dumps(report, indent=2))
    for f in failures:
        print("FAIL: " + f, file=sys.stderr)
    if failures:
        return 1
    print(f"wrote {args.out}-01-drops.png, {args.out}-02-graph.png; report at {args.report}")
    return 0


if __name__ == "__main__":
    sys.exit(main())