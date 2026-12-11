#!/usr/bin/env python3
"""D142's before/after pair: the saloon's room, one camera, two servers.

The picture that carries the change is the same picture: one camera inside
the saloon, looking at the bar and the back bar over it, on the old server
and on the new one. Everything else about the two runs is held equal — the
same client wasm, the same index shell, the same hour — so the only facts
that differ are the ones this unit changed: the town's room and the atlas
it wears.

The before server is the binary as it stood at the last commit on main; the
before textures are the atlas it shipped. The before root symlinks the
current models and sounds (neither is referenced by the old world) and the
current client build, so the renderer in both pictures is the same renderer.

    python3 tools/proofs/d142-saloon-room.py \
        --before-server /tmp/d142-before/westworld-server \
        --before-textures /tmp/d142-before/textures \
        --base-port 8420
"""

import argparse
import json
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

# The bar view, as saloon.py's bar shot takes it: inside the room, looking
# at the bar and the back bar over it.
CAMERA = (22.5, 64.0, 26.5)
YAW = 0.69
PITCH = -0.05


def port_free(port):
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as probe:
        probe.settimeout(0.5)
        return probe.connect_ex(("127.0.0.1", port)) != 0


def wait_up(port, timeout=15.0):
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            urllib.request.urlopen(f"http://localhost:{port}/players", timeout=1)
            return True
        except Exception:
            time.sleep(0.1)
    return False


def shoot(server_bin, root, port, out, width, height):
    """One server, one camera, one picture."""
    if not port_free(port):
        raise SystemExit(f"port {port} is taken — refusing to shoot a stranger")
    proc = subprocess.Popen(
        [server_bin, "--port", str(port), "--root", str(root),
         "--spawn", "29,24", "--hour", "11", "--day-length", "86400"],
        stdout=open(f"/tmp/westworld-d142-{port}.log", "wb"),
        stderr=subprocess.STDOUT,
    )
    try:
        if not wait_up(port):
            raise AssertionError(f"the server on {port} never answered")
        with sync_playwright() as p:
            browser = p.chromium.launch(args=ARGS)
            page = browser.new_page(viewport={"width": width, "height": height})
            errors: list[str] = []
            page.on("pageerror", lambda e: errors.append(str(e)))
            page.goto(f"http://localhost:{port}/?edit=0&reconcile=0")
            deadline = time.time() + 60
            while time.time() < deadline:
                if page.evaluate(
                    "() => window.__westworld && window.__westworld.ready"
                ):
                    break
                time.sleep(0.2)
            else:
                raise AssertionError("the client never became ready")
            page.click("#play")
            time.sleep(0.3)
            page.evaluate(
                "() => window.__westworld.teleport(%f, %f, %f)" % CAMERA
            )
            page.evaluate(
                "([y, pt]) => window.__westworld.set_look(y, pt)", [YAW, PITCH]
            )
            time.sleep(1.5)
            page.evaluate(
                "([y, pt]) => window.__westworld.set_look(y, pt)", [YAW, PITCH]
            )
            time.sleep(0.5)
            page.screenshot(path=out)
            browser.close()
        return errors
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--before-server", required=True)
    parser.add_argument("--before-textures", required=True)
    parser.add_argument("--base-port", type=int, default=8420)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    parser.add_argument("--out-before", default="docs/proofs/d142-saloon-before.png")
    parser.add_argument("--out-after", default="docs/proofs/d142-saloon-after.png")
    args = parser.parse_args()

    repo = os.path.abspath(".")

    # Both roots serve the same client build and the same assets tree shape
    # the server expects: <root>/assets/{web,textures,models,sounds} and
    # <root>/target/wasm-release. The before root's textures are the old
    # atlas; everything else is symlinked from the current tree, so the
    # renderer in both pictures is the same renderer and the only facts that
    # differ are the ones this unit changed.
    before_root = tempfile.mkdtemp(prefix="westworld-d142-before-")
    after_root = tempfile.mkdtemp(prefix="westworld-d142-after-")
    for root, textures in ((before_root, args.before_textures),
                           (after_root, os.path.join(repo, "assets", "textures"))):
        assets = os.path.join(root, "assets")
        os.makedirs(assets)
        os.symlink(os.path.join(repo, "assets", "web"), os.path.join(assets, "web"))
        os.symlink(textures, os.path.join(assets, "textures"))
        os.symlink(os.path.join(repo, "assets", "models"), os.path.join(assets, "models"))
        os.symlink(os.path.join(repo, "assets", "sounds"), os.path.join(assets, "sounds"))
        target = os.path.join(root, "target")
        os.makedirs(target)
        os.symlink(os.path.join(repo, "target", "wasm-release"),
                   os.path.join(target, "wasm-release"))

    errors_before = shoot(args.before_server, before_root, args.base_port,
                          args.out_before, args.width, args.height)
    errors_after = shoot(os.path.join(repo, "target", "release", "westworld-server"),
                         after_root, args.base_port + 1,
                         args.out_after, args.width, args.height)

    shutil.rmtree(before_root, ignore_errors=True)
    shutil.rmtree(after_root, ignore_errors=True)

    report = {
        "before": {"out": args.out_before, "errors": errors_before},
        "after": {"out": args.out_after, "errors": errors_after},
    }
    print(json.dumps(report, indent=2))
    if errors_before or errors_after:
        print("page errors — look at the pictures with care", file=sys.stderr)
        return 1
    print(f"wrote {args.out_before} and {args.out_after}")
    return 0


if __name__ == "__main__":
    sys.exit(main())