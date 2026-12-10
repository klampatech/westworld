#!/usr/bin/env python3
"""Phase 1b, unit 3, proved: the bench's show — the camera pans, the hand
carries, the hammer smashes, and the server's answer is the answer.

One server, one body, the whole acceptance sentence played in a browser:

  * the drops: the body breaks **two** juniper logs through the server's own
    /edit, so the graph can run its whole chain — saw planks, split stick,
    make hammer — without walking anywhere;
  * the pan: `B` opens the bench and the panel's contents settle onto the
    grid — the client's own `bench_pan_ms`/`bench_pan_dx` numbers, one cell's
    width — while the world keeps running underneath (the clock advances,
    holding W moves the body nowhere, the same gate unit 1 proved);
  * the hand: taking a stack puts the palette's hand under the cursor,
    carrying the stack's own icon, and it follows the mouse;
  * the smash: the granted craft is performed — the hammer winds up and
    falls on the client's `bench_swing_ms` timeline, the grid shakes and
    clears at the impact's moment, the shape flies apart, the result slot
    flashes — and **the server decided before the hammer moved** (D30): the
    pack is spent on the yes, the animation decides nothing;
  * the refusal: two planks and a stick laid in the **wrong** cells are
    refused with the reason — where the stick is and where the hammer wants
    it — and a refusal is **not** a smash: the hammer stays at rest;
  * the acceptance sentence (docs/SPEC.md § 8, Phase 1b): two planks and a
    stick in the **right** cells, a swing, and the hammer lands in the pack;
  * the API: `/crafts` publishes every recipe's shape, the hammer grid with
    the handle misplaced is refused by name, a lone plank is refused as the
    stick the graph now answers, and the recipe path is refused when the
    pack is short.

    The proof's pictures are the acceptance: `bench-smash-03-mid-smash.png`
    shows the hammer in flight over the laid shape (the frame is frozen
    with the Web Animations API — the server's answer is already in, and a
    frozen frame changes nothing), `bench-smash-04-impact.png` the burst
    and the flash at impact, `bench-smash-06-refusal.png` the wrong cells
    with the server's reason, `bench-smash-08-hammer.png` the granted
    hammer in the pack strip.

    The capture swing runs on a slowed timeline — eight times the client's
    numbers, applied to the CSS animation and the page's timers alike — so
    the frozen frames can be caught at leisure. The server's answer is the
    same answer; the timing assertions live on the real-speed runs (the
    plank, stick and second-plank crafts), and the slowed timeline is
    restored after the pictures.

    python3 tools/proofs/bench-smash.py --base-port 8330 \
        --out docs/proofs/bench-smash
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

# The same column craft.py, ui-panel.py and bench-grid.py start their body
# on: a wash-side column whose boot chunks hold juniper logs, so the graph
# can run its whole chain without walking anywhere.
DEFAULT_SPAWN = "-3,-57"
JUNIPER = 10
PLANK = 12
STICK = 257
HAMMER = 258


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
            stdout=open(f"/tmp/westworld-bench-smash-{port}.log", "wb"),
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
            panning: document.getElementById('bench').classList.contains('panning'),
            smashing: document.getElementById('bench').classList.contains('smashing'),
            pan_animation: getComputedStyle(document.getElementById('bench')).animationName,
            cells_filled: document.querySelectorAll(
                '#bench-grid .bslot .icon, #bench-grid .bslot .glyph').length,
            result_count: document.querySelector('#bench-result .count')?.textContent ?? null,
            result_title: document.getElementById('bench-result').title,
            result_flash: document.getElementById('bench-result').classList.contains('flash'),
            hammer_transform: getComputedStyle(document.getElementById('bench-hammer')).transform,
            hammer_animation: getComputedStyle(document.getElementById('bench-hammer')).animationName,
            grid_animation: getComputedStyle(document.getElementById('bench-grid')).animationName,
            burst: document.querySelectorAll('#bench-burst span').length,
            hand_visible: document.getElementById('bench-hand').classList.contains('visible'),
            hand_carry: document.getElementById('bench-hand').querySelector('.carry').children.length,
            note: document.getElementById('bench-note').textContent,
            strip: Array.from(document.querySelectorAll('#bench-pack .pslot')).map(e => ({
                item: e.dataset.item, count: e.querySelector('.count')?.textContent,
                glyph: e.querySelector('.glyph')?.textContent ?? null,
                spent: e.classList.contains('spent'),
            })),
        })"""
    )


def arm_smash_observers(page):
    """Event-driven smash observation: the animation events and the mutation
    observers record *when* things happened — the hammer's swing, the
    grid's shake, the burst's birth, the flash — so the proof never races a
    wall clock. The marks are milliseconds from the arming, and a null mark
    means the thing never happened."""
    page.evaluate(
        """() => {
            window.__smash = {armed: performance.now(), class_at: null,
                              hammer_start: null,
                              hammer_end: null, grid_start: null, grid_end: null,
                              burst_at: null, flash_at: null, burst_seen: false};
            const mark = (k) => {
                if (window.__smash[k] === null)
                    window.__smash[k] = performance.now() - window.__smash.armed;
            };
            // The class landing is the wall clock the server's own timers
            // are scheduled against — the impact's moment is measured from
            // here, not from the animation's first frame, which a loaded
            // box delays by a frame or three.
            const bench = document.getElementById('bench');
            new MutationObserver(() => {
                if (bench.classList.contains('smashing')) mark('class_at');
            }).observe(bench, {attributes: true, attributeFilter: ['class']});
            const hammer = document.getElementById('bench-hammer');
            hammer.addEventListener('animationstart', (e) => {
                if (e.animationName === 'bench-smash') mark('hammer_start'); });
            hammer.addEventListener('animationend', (e) => {
                if (e.animationName === 'bench-smash') mark('hammer_end'); });
            const grid = document.getElementById('bench-grid');
            grid.addEventListener('animationstart', (e) => {
                if (e.animationName === 'bench-shake') mark('grid_start'); });
            grid.addEventListener('animationend', (e) => {
                if (e.animationName === 'bench-shake') mark('grid_end'); });
            const burst = document.getElementById('bench-burst');
            new MutationObserver(() => {
                if (burst.children.length) {
                    mark('burst_at');
                    window.__smash.burst_seen = true;
                }
            }).observe(burst, {childList: true});
            const result = document.getElementById('bench-result');
            new MutationObserver(() => {
                if (result.classList.contains('flash')) mark('flash_at');
            }).observe(result, {attributes: true, attributeFilter: ['class']});
        }"""
    )


def swing_and_watch(page, out, capture=False, double_swing=False):
    """One swing, watched through the smash without racing a wall clock:
    the observers record when the hammer fell, the grid shook, the shape
    flew apart and the result flashed. `capture` freezes the frame while
    the hammer is in flight and at the impact for the pictures — the
    server's answer is already in, and a frozen frame changes nothing
    (the world it measures is the world it measured). `double_swing`
    clicks the swing a second time mid-smash: the bench must ignore it.
    Returns the marks, in milliseconds from the arming."""
    spec = page.evaluate("() => JSON.parse(window.__westworld.ui_spec())")
    swing_ms = spec["bench_swing_ms"]
    impact_ms = swing_ms * spec["bench_impact_pct"] / 100.0
    arm_smash_observers(page)
    if capture:
        # The capture swing runs on a slowed show — the page's own
        # `--show` multiplier (the product never sets it; the default is
        # the game) times the swing, the shake, the burst and the flash
        # alike, and the page's two timers are stretched with it — so a
        # frozen frame can be caught at leisure: the wind-up peaks ~1.5 s
        # in, the impact lands ~3 s in, the shards fly for ~3.8 s. The
        # server's answer is identical; the timing assertions live on the
        # real-speed runs, and the show is restored after.
        page.evaluate(
            """() => {
                window.__origSetTimeout = window.setTimeout;
                window.setTimeout = (fn, ms, ...rest) =>
                    window.__origSetTimeout(fn, ms * 8, ...rest);
                document.documentElement.style.setProperty("--show", "8");
            }"""
        )
    page.click("#bench-swing")
    if double_swing:
        time.sleep(0.12)
        page.click("#bench-swing")  # mid-smash: one answer at a time
    if capture:
        # Freeze the frame while the hammer is in flight: on the slowed
        # timeline the wind-up is under way at ~1.2 s and the grid is
        # still full — the impact lands ~3 s in.
        deadline = time.time() + 12.0
        caught = False
        while time.time() < deadline:
            playing = page.evaluate(
                """() => document.getAnimations()
                        .some(a => a.animationName === 'bench-smash'
                                   && a.playState === 'running')"""
            )
            if playing:
                # ~1.2 s into a 5.12 s timeline: the wind-up is under way,
                # the hammer is visibly tilted, the grid is still full —
                # and the frozen frame cannot be moved by the round trip.
                time.sleep(1.2)
                page.evaluate(
                    "() => document.getAnimations().forEach(a => a.pause())"
                )
                page.screenshot(path=f"{out}-03-mid-smash.png")
                # Let the impact land on the slowed show — the shards fly
                # for ~3.8 s and the glow lasts ~3.4 s, longer than any
                # round trip — then freeze them where they are for the
                # second picture.
                deadline2 = time.time() + 12.0
                while time.time() < deadline2:
                    if page.evaluate("() => window.__smash.burst_seen"):
                        break
                    time.sleep(0.05)
                page.evaluate(
                    "() => document.getAnimations().forEach(a => a.pause())"
                )
                page.screenshot(path=f"{out}-04-impact.png")
                page.evaluate(
                    "() => document.getAnimations().forEach(a => a.play())"
                )
                caught = True
                break
            time.sleep(0.05)
        # The slowed show is restored; the stretch already scheduled runs
        # out on its own, and the bench settles.
        page.evaluate(
            """() => {
                window.setTimeout = window.__origSetTimeout;
                document.documentElement.style.removeProperty("--show");
            }"""
        )
        # The impact has landed (the burst gated it); the marks are whole.
        time.sleep(0.3)
    else:
        # The timeline runs out, watched by its own event: the hammer's
        # animationend is the swing's end, and a loaded box delays the
        # animation's first frame — a wall-clock sleep here reads the
        # marks before the end event is dispatched (CI, twice, failed
        # "the hammer's swing never ended" on exactly that race). Poll
        # for the mark with a deadline far past the timeline;
        # check_smash judges what arrived.
        deadline = time.time() + max(8.0, swing_ms / 1000.0 * 4.0 + 3.0)
        while time.time() < deadline:
            if page.evaluate("() => window.__smash.hammer_end !== null"):
                break
            time.sleep(0.05)
        time.sleep(0.15)  # the grid's shake ends with the timeline; let its mark land
    marks = page.evaluate("() => window.__smash")
    marks["caught"] = capture
    return marks


def check_smash(marks, spec, failures, stage, check_end=True, slow=1):
    """The marks against the client's own numbers: the hammer swung its
    whole timeline, the grid shook with it, the shape flew apart at the
    impact's moment, and the result flashed. `check_end` is false for a
    captured run: freezing the frame delays the animation's end without
    delaying the server's timers, so the span would measure the pause.
    `slow` is the capture run's timeline factor: the impact's moment is
    measured against the slowed timeline the run actually played on."""
    swing_ms = spec["bench_swing_ms"]
    impact_ms = swing_ms * spec["bench_impact_pct"] / 100.0 * slow
    class_at = marks.get("class_at")
    start, end = marks.get("hammer_start"), marks.get("hammer_end")
    if class_at is None:
        failures.append(f"{stage}: the granted craft did not start the smash")
        return
    if start is None:
        failures.append(f"{stage}: the granted craft did not swing the hammer")
        return
    if check_end:
        if end is None:
            failures.append(f"{stage}: the hammer's swing never ended")
        elif abs((end - start) - swing_ms) > 200:
            failures.append(
                f"{stage}: the hammer swung for {end - start:.0f} ms, "
                f"the timeline says {swing_ms}"
            )
    if marks.get("grid_start") is None:
        failures.append(f"{stage}: the grid did not shake at the impact")
    burst, flash = marks.get("burst_at"), marks.get("flash_at")
    if burst is None:
        failures.append(f"{stage}: the shape did not fly apart at the impact")
    elif abs((burst - class_at) - impact_ms) > 250:
        failures.append(
            f"{stage}: the burst flew {burst - class_at:.0f} ms after the smash began, "
            f"the impact's moment is {impact_ms:.0f}"
        )
    if flash is None:
        failures.append(f"{stage}: the result slot did not flash at the impact")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-port", type=int, default=8330)
    parser.add_argument("--out", default="docs/proofs/bench-smash")
    parser.add_argument("--report", default=None)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    parser.add_argument("--spawn", default=DEFAULT_SPAWN)
    args = parser.parse_args()

    port = args.base_port
    if listening(port):
        print(f"something already answers on {port}", file=sys.stderr)
        return 1

    report: dict = {"stage": "bench-smash", "port": port, "spawn": args.spawn}
    failures: list[str] = []
    server = Server(port, args.spawn)
    server.wait()

    # The state the proof died in, if it dies: the page and the client are
    # stashed here as the run reaches them, and the except below reads them
    # back for the report.
    diag: dict = {}
    rc = None
    try:
        rc = run(args, port, report, failures, server, diag)
    except Exception as exc:
        # A crash still writes its report: the state it died in is the
        # diagnosis, not a traceback alone.
        failures.append(f"the proof crashed: {exc!r}")
        rc = 1
        page = diag.get("page")
        if page is not None:
            try:
                report["crash_dom"] = bench_dom(page)
                report["crash_note"] = page.evaluate(
                    "() => document.getElementById('bench-note').textContent"
                )
            except Exception:
                pass
        client = diag.get("client")
        if client is not None:
            try:
                report["crash_pack"] = pack(port, client)
            except Exception:
                pass
        try:
            server.stop()
        except Exception:
            pass

    # The report is written once, on every path.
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
        "OK: the camera pans, the hand carries, the hammer smashes — "
        "and the server's answer is the answer"
    )
    return 0


def run(args, port, report, failures, server, diag):
    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        page = browser.new_page(viewport={"width": args.width, "height": args.height})
        diag["page"] = page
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
        diag["client"] = client
        px, py, pz = state["position"]
        report["joined"] = {"client": client, "position": state["position"]}

        # ---- the numbers: the presentation is the client's own, and the
        # page draws them — the pan travels one cell's width, the impact
        # lands inside the timeline (decision #2's proposals, UI-DESIGN § 6).
        spec = page.evaluate("() => JSON.parse(window.__westworld.ui_spec())")
        report["spec"] = spec
        if spec["bench_pan_dx"] != spec["slot"] + spec["gutter"]:
            failures.append(
                f"the pan travels {spec['bench_pan_dx']} px, not one cell's width "
                f"({spec['slot'] + spec['gutter']})"
            )
        if not (0 < spec["bench_impact_pct"] < 100):
            failures.append(f"the impact's moment is outside the timeline: {spec['bench_impact_pct']}")

        # ---- the setup: the body breaks two juniper logs so the graph can
        # run its whole chain — saw planks, split stick, make hammer. The
        # breaks go through the server's own /edit; the page never edits
        # (?edit=0).
        found = page.evaluate(
            """([px, py, pz]) => {
                const out = [];
                for (let x = Math.floor(px) - 40; x <= Math.floor(px) + 40; x++)
                  for (let z = Math.floor(pz) - 40; z <= Math.floor(pz) + 40; z++)
                    for (let y = Math.floor(py) - 8; y <= Math.floor(py) + 2; y++) {
                      if (window.__westworld.block_at(x, y, z) === 10 && out.length < 4)
                        out.push([x, y, z]);
                    }
                return out;
            }""",
            [px, py, pz],
        )
        report["setup_breaks"] = found
        if len(found) < 2:
            failures.append(
                f"the scan found {len(found)} logs near the spawn; the acceptance "
                "sentence needs two (four planks: two for the sticks, two for the head)"
            )
        if failures:
            report["console_errors"] = console
            print(json.dumps(report, indent=2), file=sys.stderr)
            for f in failures:
                print("FAIL: " + f, file=sys.stderr)
            browser.close()
            server.stop()
            return 1
        for cell in found[:2]:
            code, _ = post(
                f"http://localhost:{port}/edit",
                {"client": client, "x": cell[0], "y": cell[1], "z": cell[2], "block": 0},
            )
            if code != 200:
                failures.append(f"a setup break was refused: {cell} {code}")
        time.sleep(0.5)
        entries = pack(port, client)
        report["pack_after_breaks"] = entries
        if count_of(entries, JUNIPER) != 2:
            failures.append(f"the pack holds {count_of(entries, JUNIPER)} logs, expected 2")

        # The edit log, snapshotted before any capture: the captures must
        # hold it the same (D38).
        edits_before = get(f"http://localhost:{port}/edits")["revision"]

        # ---- the bench opens on `B`, takes the mouse, and the camera
        # settles onto the grid.
        if not lock_pointer(page):
            failures.append("the click did not lock the pointer")
        page.keyboard.press("b")
        # The pan is the camera settling onto the bench once per open. The
        # class stays on the element while the bench is open, so the check
        # polls for it: a loaded box delays the frame that adds it, never
        # its existence.
        pan_seen = False
        deadline = time.time() + 3.0
        while time.time() < deadline:
            dom = bench_dom(page)
            if dom["panning"]:
                pan_seen = True
                report["pan"] = {
                    "panning": dom["panning"],
                    "animation": dom["pan_animation"],
                }
                if dom["pan_animation"] != "bench-pan":
                    failures.append(
                        f"the bench's animation is {dom['pan_animation']!r}, not the pan"
                    )
                break
            time.sleep(0.03)
        if not pan_seen:
            failures.append("the bench did not pan open — the camera never settled")
        time.sleep(0.5)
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
        if dom["hammer_transform"] != "none":
            failures.append(
                f"the hammer still moves after the pan settled: {dom['hammer_transform']}"
            )
        page.screenshot(path=f"{args.out}-01-open.png")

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

        # ---- the hand: taking the log puts the hand under the cursor,
        # carrying the log's own icon, and it follows the mouse.
        page.click("#bench-pack .pslot[data-item='10']")
        time.sleep(0.2)
        dom = bench_dom(page)
        report["hand"] = {"visible": dom["hand_visible"], "carry": dom["hand_carry"]}
        if not dom["hand_visible"]:
            failures.append("the hand did not appear when the log was taken")
        if dom["hand_carry"] < 1:
            failures.append("the hand carries nothing — the log's icon is missing")
        held = page.evaluate(
            "() => document.getElementById('bench-note').textContent"
        )
        if "juniper log" not in held:
            failures.append(f"the note does not say what is in hand: {held!r}")
        page.mouse.move(520, 300)
        time.sleep(0.1)
        hand_at = page.evaluate(
            "() => document.getElementById('bench-hand').style.transform"
        )
        page.mouse.move(600, 340)
        time.sleep(0.1)
        hand_moved = page.evaluate(
            "() => document.getElementById('bench-hand').style.transform"
        )
        report["hand_follows"] = {"at": hand_at, "moved": hand_moved}
        if hand_at == hand_moved or not hand_at:
            failures.append(f"the hand does not follow the mouse: {hand_at!r} -> {hand_moved!r}")
        page.screenshot(path=f"{args.out}-02-hand.png")

        # ---- saw planks: the log goes in the top-left, the swing is
        # granted, and the smash performs the answer — the hammer winds up
        # and falls, the grid shakes and clears at the impact, the shape
        # flies apart, the result flashes. The server spent the pack before
        # the hammer moved (D30).
        page.click("#bench-grid .bslot:nth-child(1)")
        time.sleep(0.2)
        dom = bench_dom(page)
        if dom["hand_visible"]:
            failures.append("the hand survived the placement")
        if dom["result_count"] != "2":
            failures.append(
                f"the result slot previews {dom['result_count']!r} for the log, expected '2'"
            )
        marks = swing_and_watch(page, args.out)
        report["smash_planks"] = marks
        check_smash(marks, spec, failures, "the plank craft")
        grid_left = page.evaluate(
            "() => document.querySelectorAll('#bench-grid .bslot .icon, "
            "#bench-grid .bslot .glyph').length"
        )
        if grid_left != 0:
            failures.append(
                f"the grid still holds {grid_left} items after the granted craft"
            )
        if page.evaluate(
            "() => document.getElementById('bench').classList.contains('smashing')"
        ):
            failures.append("the smash never ended — the bench is stuck swinging")
        try:
            page.wait_for_function(
                "() => document.getElementById('bench-note').textContent.includes('made')",
                timeout=5000,
            )
        except Exception:
            failures.append("the granted craft never reached the bench's note line")
        deadline = time.time() + 5.0
        while time.time() < deadline:
            entries = pack(port, client)
            if count_of(entries, PLANK) == 2:
                break
            time.sleep(0.1)
        entries = pack(port, client)
        report["pack_after_planks"] = entries
        if count_of(entries, PLANK) != 2 or count_of(entries, JUNIPER) != 1:
            failures.append(
                f"the first craft did not land: {count_of(entries, PLANK)} planks, "
                f"{count_of(entries, JUNIPER)} logs left"
            )

        # ---- split stick: two planks down the left column, the swing is
        # granted, and the sticks land in the pack.
        try:
            page.wait_for_function(
                """() => Array.from(document.querySelectorAll('#bench-pack .pslot'))
                        .some(e => e.dataset.item === '12'
                                   && e.querySelector('.count')?.textContent === '2')""",
                timeout=5000,
            )
        except Exception:
            failures.append("the strip never showed the planks the server made")
        page.click("#bench-pack .pslot[data-item='12']")
        time.sleep(0.15)
        page.click("#bench-grid .bslot:nth-child(1)")
        time.sleep(0.15)
        page.click("#bench-pack .pslot[data-item='12']")
        time.sleep(0.15)
        page.click("#bench-grid .bslot:nth-child(4)")
        time.sleep(0.2)
        dom = bench_dom(page)
        report["stick_shaped"] = {
            "result_count": dom["result_count"],
            "result_title": dom["result_title"],
        }
        if dom["result_count"] != "2":
            failures.append(
                f"the result slot previews {dom['result_count']!r} for the stick shape, expected '2'"
            )
        if "make a stick" not in dom["result_title"]:
            failures.append(f"the result slot's title is {dom['result_title']!r}")
        marks = swing_and_watch(page, args.out)
        report["smash_sticks"] = marks
        check_smash(marks, spec, failures, "the stick craft")
        grid_left = page.evaluate(
            "() => document.querySelectorAll('#bench-grid .bslot .icon, "
            "#bench-grid .bslot .glyph').length"
        )
        if grid_left != 0:
            failures.append("the grid still holds items after the stick craft")
        deadline = time.time() + 5.0
        while time.time() < deadline:
            entries = pack(port, client)
            if count_of(entries, STICK) == 2:
                break
            time.sleep(0.1)
        entries = pack(port, client)
        report["pack_after_sticks"] = entries
        if count_of(entries, STICK) != 2 or count_of(entries, PLANK) != 0:
            failures.append(
                f"the stick craft did not land: {count_of(entries, STICK)} sticks, "
                f"{count_of(entries, PLANK)} planks left"
            )

        # ---- the second log: the acceptance sentence needs two planks and
        # a stick, and the sticks spent the first pair — so the last log is
        # sawn into the planks the hammer's head wants.
        try:
            page.wait_for_function(
                """() => Array.from(document.querySelectorAll('#bench-pack .pslot'))
                        .some(e => e.dataset.item === '10'
                                   && e.querySelector('.count')?.textContent === '1')""",
                timeout=5000,
            )
        except Exception:
            failures.append("the strip never showed the last log")
        page.click("#bench-pack .pslot[data-item='10']")
        time.sleep(0.15)
        page.click("#bench-grid .bslot:nth-child(1)")
        time.sleep(0.2)
        dom = bench_dom(page)
        if dom["result_count"] != "2":
            failures.append(
                f"the result slot previews {dom['result_count']!r} for the last log, expected '2'"
            )
        marks = swing_and_watch(page, args.out)
        report["smash_planks_again"] = marks
        check_smash(marks, spec, failures, "the second plank craft")
        deadline = time.time() + 5.0
        while time.time() < deadline:
            entries = pack(port, client)
            if count_of(entries, PLANK) == 2:
                break
            time.sleep(0.1)
        entries = pack(port, client)
        report["pack_after_planks_again"] = entries
        if count_of(entries, PLANK) != 2 or count_of(entries, JUNIPER) != 0:
            failures.append(
                f"the second plank craft did not land: {count_of(entries, PLANK)} planks, "
                f"{count_of(entries, JUNIPER)} logs left"
            )

        # ---- the acceptance sentence, the wrong cells first: two planks
        # across the top and the stick at the top-right — the hammer wants
        # the handle at the middle-left. The swing is refused with the
        # reason, and a refusal is not a smash.
        try:
            page.wait_for_function(
                """() => Array.from(document.querySelectorAll('#bench-pack .pslot'))
                        .some(e => e.dataset.item === '12'
                                   && e.querySelector('.count')?.textContent === '2')""",
                timeout=5000,
            )
        except Exception:
            failures.append("the strip never showed the planks again")
        page.click("#bench-pack .pslot[data-item='12']")
        time.sleep(0.12)
        page.click("#bench-grid .bslot:nth-child(1)")
        time.sleep(0.12)
        page.click("#bench-pack .pslot[data-item='12']")
        time.sleep(0.12)
        page.click("#bench-grid .bslot:nth-child(2)")
        time.sleep(0.12)
        page.click("#bench-pack .pslot[data-item='257']")
        time.sleep(0.12)
        page.click("#bench-grid .bslot:nth-child(3)")
        time.sleep(0.2)
        dom = bench_dom(page)
        report["wrong_cells"] = {
            "result_count": dom["result_count"],
            "cells_filled": dom["cells_filled"],
        }
        if dom["result_count"] is not None:
            failures.append(
                f"the result slot previews {dom['result_count']} for the wrong cells"
            )
        page.screenshot(path=f"{args.out}-05-refusal-layout.png")
        page.click("#bench-swing")
        try:
            page.wait_for_function(
                "() => document.getElementById('bench-note').textContent.includes('make a hammer')",
                timeout=5000,
            )
        except Exception:
            failures.append("the refusal never reached the bench's note line")
        dom = bench_dom(page)
        note = page.evaluate("() => document.getElementById('bench-note').textContent")
        # The HUD's note line is repainted every frame from the client's
        # own state, and under `?edit=0` its rest text is "edits are off"
        # — wait for the refusal to reach the line rather than reading a
        # frame that has not run yet (CI failed the single read on
        # exactly that race). The assertion below is unchanged.
        try:
            page.wait_for_function(
                "() => document.getElementById('note').textContent"
                ".includes('the server refused')",
                timeout=5000,
            )
        except Exception:
            pass  # the read below judges it
        hud_note = page.evaluate("() => document.getElementById('note').textContent")
        report["refusal"] = {"bench_note": note, "hud_note": hud_note, "smashing": dom["smashing"]}
        for wanted in ("make a hammer", "top-right", "middle-left", "stick"):
            if wanted not in note:
                failures.append(f"the refusal does not say {wanted!r}: {note!r}")
        if "the server refused" not in hud_note:
            failures.append(f"the HUD note does not carry the refusal: {hud_note!r}")
        if dom["smashing"]:
            failures.append("a refusal smashed — the hammer moved for a no")
        page.screenshot(path=f"{args.out}-06-refusal.png")

        # ---- the acceptance sentence, the right cells: the stick moves to
        # the middle-left, the result slot previews the hammer, and the
        # swing is granted — two planks and a stick, and the thing appears.
        page.click("#bench-grid .bslot:nth-child(3)")
        time.sleep(0.15)
        page.click("#bench-grid .bslot:nth-child(4)")
        time.sleep(0.2)
        dom = bench_dom(page)
        report["shaped"] = {
            "result_count": dom["result_count"],
            "result_title": dom["result_title"],
            "cells_filled": dom["cells_filled"],
        }
        if dom["result_count"] != "1":
            failures.append(
                f"the result slot previews {dom['result_count']!r} for the hammer, expected '1'"
            )
        if "make a hammer" not in dom["result_title"]:
            failures.append(f"the result slot's title is {dom['result_title']!r}")
        page.screenshot(path=f"{args.out}-07-shaped.png")
        # The acceptance sentence's own swing, caught in the frame: the
        # freeze happens while the hammer is in flight and at the impact,
        # and a second swing mid-smash proves the bench takes one answer
        # at a time.
        marks = swing_and_watch(page, args.out, capture=True, double_swing=True)
        report["smash_hammer"] = marks
        check_smash(marks, spec, failures, "the hammer craft",
                    check_end=False, slow=8)
        note_mid = page.evaluate("() => document.getElementById('bench-note').textContent")
        if note_mid != "made: 1 hammer":
            failures.append(f"the second swing mid-smash changed the note: {note_mid!r}")
        grid_left = page.evaluate(
            "() => document.querySelectorAll('#bench-grid .bslot .icon, "
            "#bench-grid .bslot .glyph').length"
        )
        if grid_left != 0:
            failures.append("the grid still holds items after the hammer craft")
        deadline = time.time() + 5.0
        while time.time() < deadline:
            entries = pack(port, client)
            if count_of(entries, HAMMER) == 1:
                break
            time.sleep(0.1)
        entries = pack(port, client)
        report["pack_after_hammer"] = entries
        if count_of(entries, HAMMER) != 1:
            failures.append(
                f"the acceptance sentence did not land: {count_of(entries, HAMMER)} hammers, expected 1"
            )
        if count_of(entries, PLANK) != 0 or count_of(entries, STICK) != 1:
            failures.append(
                f"the hammer spent the wrong pack: {count_of(entries, PLANK)} planks, "
                f"{count_of(entries, STICK)} sticks left"
            )
        if count_of(entries, JUNIPER) != 0:
            failures.append(f"the last log was never spent: {count_of(entries, JUNIPER)} left")
        try:
            page.wait_for_function(
                """() => Array.from(document.querySelectorAll('#bench-pack .pslot'))
                        .some(e => e.dataset.item === '258'
                                   && e.querySelector('.count')?.textContent === '1')""",
                timeout=5000,
            )
        except Exception:
            failures.append("the strip never showed the hammer the server made")
        dom = bench_dom(page)
        report["crafted"] = dom
        hammer_slot = next((s for s in dom["strip"] if s["item"] == "258"), None)
        if hammer_slot is None or hammer_slot["count"] != "1":
            failures.append(f"the strip does not show the hammer: {dom['strip']}")
        if hammer_slot and hammer_slot["glyph"] != "H":
            failures.append(
                f"the hammer's slot does not carry its glyph: {hammer_slot}"
            )
        page.screenshot(path=f"{args.out}-08-hammer.png")

        # ---- the refusals at the API: every one refused, not half-run.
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
        # The hammer grid with the handle misplaced: refused by name.
        code, why = post(
            f"http://localhost:{port}/craft",
            {"client": client, "grid": [PLANK, PLANK, STICK] + [None] * 6},
        )
        report["grid_hammer_wrong"] = {"status": code, "why": why}
        if code != 400 or "make a hammer" not in why or "middle-left" not in why:
            failures.append(f"the misplaced-handle grid was answered {code}: {why}")
        # A lone plank: the graph now answers it as the stick it is.
        code, why = post(
            f"http://localhost:{port}/craft",
            {"client": client, "grid": [PLANK] + [None] * 8},
        )
        report["grid_lone_plank"] = {"status": code, "why": why}
        if code != 400 or "make a stick" not in why:
            failures.append(f"the lone plank was answered {code}: {why}")
        # The recipe path, with the planks spent: refused, not half-run.
        code, why = post(
            f"http://localhost:{port}/craft",
            {"client": client, "recipe": "make_hammer"},
        )
        report["craft_recipe_path"] = {"status": code, "why": why}
        if code != 400 or "does not hold" not in why:
            failures.append(f"the recipe path was answered {code}: {why}")
        # The control (D38): a client that never joined cannot craft.
        code, why = post(
            f"http://localhost:{port}/craft",
            {"client": "never-joined", "grid": [PLANK, PLANK, STICK] + [None] * 6},
        )
        report["craft_never_joined"] = {"status": code, "why": why}
        if code != 400:
            failures.append(f"a client that never joined crafted: {code}")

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
    return 0


if __name__ == "__main__":
    sys.exit(main())
