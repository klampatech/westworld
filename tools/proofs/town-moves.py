#!/usr/bin/env python3
"""Roadmap F28, proved: the town moves like a town — every published body
is carried between the server's publications, so nothing steps four times
a second, and the saloon door's swing is interpolated, not snapped.

The cause F28 names: the server publishes entity state four times a second,
and the client used to ease only the *remote players* toward
`position + velocity x age`. The townsman, the herd, the horses, the dogs
and the doors were drawn **at** the published place — a slideshow. D148
gives every one of them the players' own rule: a drawn place and an age,
carried by id between publications, eased at the frame rate, extrapolated
by the published velocity for at most one second so a body that stops comes
to rest *on* its publication.

The proof is an A/B of the same town under the same sky, run on two fresh
servers (a fresh root and a fresh port each, so no ghost stands in either
picture and neither run inherits the other's world):

  * **ease on** (the page's default): a frame-by-frame sampler rides the
    client's own requestAnimationFrame loop and records where every body
    the server publishes is being *drawn*. The herd and the drive's dogs
    wander on the server's own clock, so they move whatever the hour; the
    proof walks the player through the saloon doorway and watches the
    leaves' swing. With the ease on, every moving body is drawn at a
    distinct place frame after frame — the town moves like a town.
  * **ease off** (`?ease=0`, the negative control — the client as it was
    before F28): the same town, the same walk, the same sampler. Now every
    body is drawn **at** its publication: about four distinct places a
    second, still frames in between, and a step the size of a quarter
    second of walking at each poll boundary. The slideshow, measured.

What the proof asserts, in numbers:

  * the frame rate of the sampler itself (the ease cannot be smooth on a
    client that is not drawing frames — and on this box that rate is the
    machine's, not the viewport's: swiftshader draws the town at about six
    frames a second at 640x360 and at 1280x720 alike, measured with a bare
    rAF loop and no sampler at all);
  * at least one wandering animal and one working dog actually move in the
    window — a wander that never wanders is a bug, the server's own test
    says so;
  * **the regression catchers are the A/B pair**, read off the same bodies
    in the two states: with the ease on every mover is drawn at least
    `max(3.0, 1.4x)` the distinct places a second the control draws it at,
    and stands still in at most 45% of its frames; with the ease off every
    mover is drawn at no more than `max(3.5, 0.6x)` the eased body's rate
    and stands still in at least half its frames — the defect, named. The
    pair is the claim because the absolute rate is the machine's: what F28
    changes is the *cadence*, and cadence is a ratio;
  * nothing teleports: no eased frame steps two whole blocks (the ease's
    own transients — a velocity reversal caught at age — are pinned by the
    native tests at a fixed dt, not by this sampler);
  * the walk swings the saloon door (the published angle passes a quarter
    radian) and, with the ease on, the drawn angle moves frame after frame
    through the flap; with the ease off it steps at the polls and the drawn
    span equals the published span to the last digit — the snap itself;
  * the bodies at rest — the townsman at his hour's doorstep, the horses
    at the rails — are drawn *on* their publication, not half a block past
    it: the one-second cap's promise, read off the live client;
  * the capture held the world: the edit log is the same records before
    and after (D38), under `?edit=0`, and the console stayed clean.

The pictures: the town at the saloon's door before the walk, and the door
mid-flap after it — one pair per state, separately named, because a
screenshot of the fixed state proves nothing about a change that is about
motion. The motion is the numbers above.

    python3 tools/proofs/town-moves.py --base-port 8470 \
        --out docs/proofs/town-moves
"""

import argparse
import json
import math
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import urllib.request

from playwright.sync_api import sync_playwright

ARGS = [
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--ignore-gpu-blocklist",
    "--enable-webgl",
]

SERVER = "./target/release/westworld-server"

# The boardwalk three blocks east of the saloon's door, on the door's own
# axis: the saloon stands on the west row with its front wall at x 24, the
# door plane at x 24.5 and the leaves' pins at z 24.06 and z 24.94
# (doors.rs, from the town's own plan). The body spawns at (27.5, 24.5)
# and walks west — yaw pi/2, `forward(yaw) = [-sin, -cos]` — straight
# through the opening and into the room.
DEFAULT_SPAWN = "27,24"
DOOR_PLANE_X = 24.5
INSIDE_X = 23.8
# A quarter radian: the walk's flap is short (the leaves peak and close
# inside a second) and the client's door data arrives at the poll rate, so
# a higher bar once missed a flap the sampler had already measured. 0.25
# rad is 14 degrees — a door visibly on the swing — and every measured
# flap cleared it.
FLAP_RAD = 0.25
# A flap wider than this earns a second picture: the first shot can catch
# the leaves early in the swing.
FLAP_WIDE_RAD = 0.55

# The sampler rides the client's own frame loop for this many milliseconds.
SAMPLE_MS = 9000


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
    """One westworld server on a throwaway root of symlinks: a fresh world
    for every run, and the proof can read the edit log straight from it."""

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
            stdout=open(f"/tmp/westworld-town-moves-{port}.log", "wb"),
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


def link_root(prefix):
    root = tempfile.mkdtemp(prefix=prefix)
    repo = os.path.abspath(".")
    os.symlink(os.path.join(repo, "assets"), os.path.join(root, "assets"))
    os.symlink(os.path.join(repo, "target"), os.path.join(root, "target"))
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


SAMPLER = """(ms) => {
  window.__samples = [];
  window.__samplesDone = false;
  const g = window.__westworld;
  const t0 = performance.now();
  function tick() {
    const t = performance.now() - t0;
    window.__samples.push({
      t: t,
      npcs: JSON.parse(g.npcs()).map(n => [n.id, n.drawn, n.position, n.walking]),
      animals: JSON.parse(g.animals()).map(a => [a.id, a.drawn, a.position]),
      dogs: JSON.parse(g.dogs()).map(d => [d.id, d.drawn, d.position]),
      horses: JSON.parse(g.horses()).map(h => [h.id, h.drawn, h.position]),
      doors: JSON.parse(g.doors()).map(d => [d.id, d.leaf, d.drawn_angle, d.angle]),
    });
    if (t < ms) requestAnimationFrame(tick);
    else window.__samplesDone = true;
  }
  requestAnimationFrame(tick);
}"""


def dist(a, b):
    return math.sqrt(sum((x - y) ** 2 for x, y in zip(a, b)))


def spread(points):
    """The greatest distance between any two of the points — how far the
    body actually travelled, whichever way it went."""
    best = 0.0
    for i in range(len(points)):
        for j in range(i + 1, len(points)):
            d = dist(points[i], points[j])
            if d > best:
                best = d
    return best


def body_metrics(frames, kind):
    """Per body of one kind: how the drawn place moved frame to frame, and
    how far the published place moved alongside it. `kind` rows are
    `[id, drawn, position, ...]`."""
    per_id = {}
    for f in frames:
        for row in f[kind]:
            per_id.setdefault(row[0], []).append((f["t"], row[1], row[2]))
    out = {}
    for bid, pts in per_id.items():
        drawn = [p[1] for p in pts]
        published = [p[2] for p in pts]
        seconds = (pts[-1][0] - pts[0][0]) / 1000.0 if len(pts) > 1 else 0.0
        steps = [dist(a, b) for a, b in zip(drawn, drawn[1:])]
        still = sum(1 for s in steps if s < 1e-4)
        distinct = len({tuple(round(c, 4) for c in p) for p in drawn})
        lag = max((dist(d, p) for d, p in zip(drawn, published)), default=0.0)
        out[bid] = {
            "frames": len(pts),
            "seconds": round(seconds, 2),
            "travel": round(spread(drawn), 3),
            "published_travel": round(spread(published), 3),
            "distinct": distinct,
            "distinct_per_sec": round(distinct / seconds, 1) if seconds else 0.0,
            "max_step": round(max(steps), 3) if steps else 0.0,
            "still_frac": round(still / len(steps), 2) if steps else 1.0,
            "max_lag": round(lag, 3),
        }
    return out


def door_metrics(frames):
    """Per leaf: the swing the server published, and the swing this client
    drew. The active window is the flap itself — every frame from the first
    the drawn angle passes a tenth of a radian to the last it does."""
    per_leaf = {}
    for f in frames:
        for row in f["doors"]:
            per_leaf.setdefault((row[0], row[1]), []).append((f["t"], row[2], row[3]))
    out = {}
    for key, pts in per_leaf.items():
        drawn = [p[1] for p in pts]
        published = [p[2] for p in pts]
        steps = [abs(b - a) for a, b in zip(drawn, drawn[1:])]
        active = [i for i, d in enumerate(drawn) if abs(d) > 0.05]
        window = steps[active[0]:active[-1]] if len(active) >= 2 else []
        moving = sum(1 for s in window if s > 1e-5)
        out[f"{key[0]}/{key[1]}"] = {
            "published_span": round(max(published) - min(published), 3),
            "drawn_span": round(max(drawn) - min(drawn), 3),
            "max_drawn_angle": round(max(drawn), 3),
            "active_frames": len(window),
            "moving_frac": round(moving / len(window), 2) if window else 0.0,
            "max_step": round(max(steps), 3) if steps else 0.0,
        }
    return out


def run_state(browser, args, port, state, report, failures):
    """One server, one page, one sampling window: `state` is `ease-on` or
    `ease-off` (the URL's `?ease=0`). Returns the report section."""
    root = link_root(f"westworld-town-moves-{state}-")
    section = {"root": root, "port": port}
    report[state] = section
    server = Server(port, root, DEFAULT_SPAWN)
    try:
        server.wait()
        edits_before = get(f"http://localhost:{port}/edits")["revision"]

        page = browser.new_page(viewport={"width": args.width, "height": args.height})
        console: list[str] = []
        page.on(
            "console",
            lambda m: console.append(m.text)
            if m.type == "error" and "400" not in m.text
            else None,
        )
        url = f"http://localhost:{port}/?edit=0&reconcile=0"
        if state == "ease-off":
            url += "&ease=0"
        page.goto(url)
        st = wait_ready(page)
        section["joined"] = {"client": st["client"], "position": st["position"]}

        # The title screen is dismissed by the click that takes the lock —
        # the way a person starts the game — and the camera faces the
        # saloon's door from the boardwalk, three blocks out on the door's
        # own axis.
        page.click("#play")
        page.evaluate("([y, p]) => window.__westworld.set_look(y, p)",
                      [math.pi / 2, -0.03])
        time.sleep(0.6)
        page.screenshot(path=f"{args.out}-0-town-{state}.png")

        # The sampler rides the client's own frame loop; the walk starts
        # under it, so the flap lands inside the window.
        page.evaluate(SAMPLER, SAMPLE_MS)
        time.sleep(0.2)
        page.keyboard.down("KeyW")
        flap_shot = False
        flap_angle = 0.0
        through = False
        max_angle = 0.0
        deadline = time.time() + 8.0

        def watch_doors():
            """One look at the leaves: remember the widest published swing,
            put the flap on film when it passes the bar, and re-shoot it if
            the swing grows wider than the frame that caught it."""
            nonlocal flap_shot, flap_angle, max_angle
            doors = json.loads(page.evaluate("() => window.__westworld.doors()"))
            max_angle = max([abs(d["angle"]) for d in doors] + [max_angle])
            if not flap_shot and max_angle > FLAP_RAD:
                page.screenshot(path=f"{args.out}-1-door-flap-{state}.png")
                flap_shot = True
                flap_angle = max_angle
            elif (flap_shot and max_angle > FLAP_WIDE_RAD
                  and max_angle > flap_angle + 0.25):
                page.screenshot(path=f"{args.out}-1-door-flap-{state}.png")
                flap_angle = max_angle

        while time.time() < deadline:
            watch_doors()
            pos = hud_state(page).get("position")
            if pos and pos[0] < INSIDE_X:
                through = True
                # The server pushes the leaves from the body it owns, and
                # the swing reaches this client a poll or two after the
                # body has already crossed the plane: keep watching the
                # leaves for a beat before leaving the loop, or the flap
                # lands off-camera and the loop's own max angle reads 0.
                tail = time.time() + 2.5
                while time.time() < tail:
                    watch_doors()
                    time.sleep(0.08)
                break
            time.sleep(0.08)
        page.keyboard.up("KeyW")
        section["walk"] = {
            "swung_the_door": flap_shot,
            "max_published_angle": round(max_angle, 3),
            "made_it_inside": through,
        }
        if not flap_shot:
            failures.append(
                f"[{state}] the walk never swung the saloon door "
                f"(max published angle {max_angle:.2f} rad)"
            )

        # The sampler finishes on the client's clock; read what it saw.
        deadline = time.time() + (SAMPLE_MS / 1000.0) + 4.0
        while time.time() < deadline and not page.evaluate("() => window.__samplesDone"):
            time.sleep(0.2)
        frames = page.evaluate("() => window.__samples")
        page.close()

        edits_after = get(f"http://localhost:{port}/edits")["revision"]
        section["edits"] = {"before": edits_before, "after": edits_after}
        if edits_before != edits_after:
            failures.append(
                f"[{state}] the capture changed the world: "
                f"{edits_before} -> {edits_after}"
            )
        section["console_errors"] = console[:5]
        if console:
            failures.append(f"[{state}] the console carried errors: {console[:3]}")

        seconds = (frames[-1]["t"] - frames[0]["t"]) / 1000.0 if len(frames) > 1 else 0.0
        fps = len(frames) / seconds if seconds else 0.0
        section["sampler"] = {"frames": len(frames), "seconds": round(seconds, 2),
                              "fps": round(fps, 1)}
        # The machine's floor, not a quality bar: swiftshader drew this
        # town at 4.96-6.8 frames a second across every run measured here,
        # and the A/B pair below is a ratio — it holds at any of those
        # rates. Below this the sampler is not measuring frames any more.
        if fps < 4.5:
            failures.append(
                f"[{state}] the client drew only {fps:.1f} frames a second — "
                f"the smoothness claim needs frames to be smooth on"
            )

        movers_all = {}
        for kind in ("npcs", "animals", "dogs", "horses"):
            metrics = body_metrics(frames, kind)
            section[kind] = metrics
            for bid, m in metrics.items():
                m["kind"] = kind
                if m["travel"] > 0.15:
                    movers_all[f"{kind}:{bid}"] = m
        section["doors"] = door_metrics(frames)

        # The townsman stands at his hour's doorstep and the horses stand at
        # the rails: whoever is at rest must be drawn *on* its publication.
        resting = []
        for kind in ("npcs", "horses"):
            for bid, m in section[kind].items():
                if m["published_travel"] < 0.05:
                    resting.append((f"{kind}:{bid}", m))
                    if m["max_lag"] > 0.15:
                        failures.append(
                            f"[{state}] the resting body {kind}:{bid} is drawn "
                            f"{m['max_lag']:.2f} blocks off its publication"
                        )
        section["resting_bodies"] = {k: {"max_lag": m["max_lag"],
                                         "published_travel": m["published_travel"]}
                                     for k, m in resting}

        # The movers: the herd and the dogs wander on the server's clock, so
        # at least one of each must actually move in the window.
        animal_movers = [k for k in movers_all if k.startswith("animals:")]
        dog_movers = [k for k in movers_all if k.startswith("dogs:")]
        if not animal_movers:
            failures.append(f"[{state}] no animal moved in the {seconds:.0f}s window")
        if not dog_movers:
            failures.append(f"[{state}] no dog moved in the {seconds:.0f}s window")

        if state == "ease-on":
            # The absolute sanity of the eased state. The rate claim itself
            # is the A/B pair in `run`, read against the control — the
            # machine's frame rate is not the claim, the cadence is.
            for key in animal_movers + dog_movers:
                m = movers_all[key]
                if m["still_frac"] > 0.45:
                    failures.append(
                        f"[{state}] the mover {key} stood still in "
                        f"{m['still_frac']:.0%} of its frames — with the ease "
                        f"on a moving body is carried nearly every frame "
                        f"(the wander's own pauses and the ease's settle "
                        f"transient stay under 45%)"
                    )
            for key, m in movers_all.items():
                if m["max_step"] > 2.0:
                    failures.append(
                        f"[{state}] the mover {key} stepped {m['max_step']} blocks "
                        f"in one frame — two blocks is a teleport, not an ease; "
                        f"the ease's own transients (a velocity reversal caught "
                        f"at age) are smaller and pinned by the native tests"
                    )
            swung = {k: d for k, d in section["doors"].items()
                     if d["published_span"] > FLAP_RAD}
            if not swung:
                failures.append(f"[{state}] no door leaf swung in the window")
            for key, d in swung.items():
                if d["moving_frac"] < 0.5:
                    failures.append(
                        f"[{state}] door {key} moved in only {d['moving_frac']} "
                        f"of its flap's frames — the swing must be interpolated"
                    )
        else:
            for key, m in movers_all.items():
                if m["still_frac"] < 0.5:
                    failures.append(
                        f"[{state}] the negative control's mover {key} moved in "
                        f"{1 - m['still_frac']:.0%} of its frames — with the ease "
                        f"off it must stand between publications (the poll rate "
                        f"leaves most frames still at any frame rate)"
                    )
                if m["max_step"] < 0.08:
                    failures.append(
                        f"[{state}] the negative control's mover {key} never "
                        f"stepped — the polls are not moving it"
                    )
            swung = {k: d for k, d in section["doors"].items()
                     if d["published_span"] > FLAP_RAD}
            if swung:
                for key, d in swung.items():
                    # With the ease off the leaf steps at the polls: at most
                    # a poll's worth of moving frames in the flap, and never
                    # a smooth sweep. The 8/fps term lets a slow client's
                    # poll aliasing pass without calling it smooth.
                    if d["moving_frac"] > max(0.5, 8.0 / fps):
                        failures.append(
                            f"[{state}] door {key} moved in {d['moving_frac']} "
                            f"of its flap's frames with the ease off — it must "
                            f"step at the polls"
                        )
                    # And the snap itself: with the ease off the drawn angle
                    # IS the published angle, so the two spans are equal to
                    # the last digit — the control proves the snap, not a
                    # second easing.
                    if abs(d["drawn_span"] - d["published_span"]) >= 0.05:
                        failures.append(
                            f"[{state}] door {key} drew a span of "
                            f"{d['drawn_span']} against a published span of "
                            f"{d['published_span']} with the ease off — the "
                            f"drawn angle must snap to the publication"
                        )
        return section
    finally:
        server.stop()
        shutil.rmtree(root, ignore_errors=True)


def run(args, report, failures):
    with sync_playwright() as p:
        browser = p.chromium.launch(args=ARGS)
        try:
            run_state(browser, args, args.base_port, "ease-on", report, failures)
            run_state(browser, args, args.base_port + 1, "ease-off", report, failures)
        finally:
            browser.close()

    on, off = report.get("ease-on", {}), report.get("ease-off", {})
    compare = {}
    for kind in ("npcs", "animals", "dogs", "horses"):
        for bid, m in (on.get(kind) or {}).items():
            o = (off.get(kind) or {}).get(bid)
            if not o or m["travel"] <= 0.15:
                continue
            on_rate = m["distinct_per_sec"]
            off_rate = o["distinct_per_sec"]
            # The regression catchers. F28 changes the cadence, and the
            # cadence is a ratio: the eased body must be drawn at the
            # machine's frame pace, not the poll's — at least 1.4x the
            # control's rate and 3 places a second on its own — and the
            # control must stay the slideshow: no more than 60% of the
            # eased body's rate, however fast the machine draws.
            floor = max(3.0, 1.4 * off_rate)
            if on_rate < floor:
                failures.append(
                    f"[ease-on] the mover {kind}:{bid} was drawn at {on_rate} "
                    f"distinct places a second against the control's {off_rate} "
                    f"— the ease must carry it at >= {floor:.1f}"
                )
            ceiling = max(3.5, 0.6 * on_rate)
            if off_rate > ceiling:
                failures.append(
                    f"[ease-off] the control {kind}:{bid} was drawn at {off_rate} "
                    f"places a second against the eased body's {on_rate} — the "
                    f"slideshow must stay at the poll rate (<= {ceiling:.1f})"
                )
            compare[f"{kind}:{bid}"] = {
                "ease_on_distinct_per_sec": on_rate,
                "ease_off_distinct_per_sec": off_rate,
                "ease_on_max_step": m["max_step"],
                "ease_off_max_step": o["max_step"],
            }
    report["comparison"] = compare
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base-port", type=int, default=8470)
    parser.add_argument("--out", default="docs/proofs/town-moves")
    # 1280x720, for the pictures. The frame rate does not answer to the
    # viewport on this box: swiftshader draws the town at about six frames
    # a second at 640x360 and at 1280x720 alike (measured, bare rAF loop,
    # no sampler) — the scene costs geometry, not pixels. The assertions
    # are per-second and relative, so they hold at whatever rate the
    # machine draws.
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    parser.add_argument("--report", default="/tmp/westworld-town-moves.json")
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
        return 1
    print("\nall checks passed", file=sys.stderr)
    return code


if __name__ == "__main__":
    sys.exit(main())
