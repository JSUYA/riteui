"""Exercise both delegated demos through the MCP stdio interface."""
import argparse
import base64
import json
import os
from pathlib import Path
import subprocess
import time


def exercise(app, role, options):
    env = dict(os.environ, RITEUI_AGENT_EXIT_ON_EOF="1")
    if not options.show:
        env.update(SDL_VIDEODRIVER="dummy", SDL_RENDER_DRIVER="software")
    child = subprocess.Popen([app.resolve(), "--delegated"], stdin=subprocess.PIPE,
                             stdout=subprocess.PIPE, text=True, env=env)
    sequence = 0

    def rpc(method, **params):
        nonlocal sequence
        sequence += 1
        msg = dict(jsonrpc="2.0", id=sequence, method=method, params=params)
        print(json.dumps(msg), file=child.stdin, flush=True)
        reply = json.loads(child.stdout.readline())
        assert reply["id"] == sequence and "result" in reply, reply.get("error")
        return reply["result"]

    def call(tool, error=None, **args):
        result = rpc("tools/call", name=tool, arguments=args)
        data = result.get("structuredContent", {})
        if result.get("isError") != bool(error) or error and data.get("code") != error:
            raise AssertionError((tool, args, error, str(data)[:500]))
        if options.out and tool == "screenshot":
            image = next(item for item in result["content"] if item["type"] == "image")
            (options.out / f"{role}.png").write_bytes(base64.b64decode(image["data"]))
        return data

    def node(target, primary=False):
        scope = {} if primary else {"window": window}
        return call("tree", id=target, depth=0, **scope)["nodes"][0]

    def expect(target, name, primary=False):
        deadline = time.monotonic() + 5
        while (actual := node(target, primary).get("name")) != name:
            assert time.monotonic() < deadline, (target, actual, name)
            time.sleep(0.05)

    def click(target):
        call("act", window=window, steps=[{"click": target}])

    def expect_motion(*scopes):
        for scope in scopes:
            call("snapshot", id="picture", **scope)
        time.sleep(0.35)
        for scope in scopes:
            call("diff", "visual_mismatch", id="picture", **scope)

    def rss():
        return int(subprocess.check_output(["ps", "-o", "rss=", "-p", str(child.pid)]))

    home = role == "assistant"
    try:
        rpc("initialize", protocolVersion="2025-06-18", capabilities={},
            clientInfo=dict(name="demo", version="1"))
        print('{"jsonrpc":"2.0","method":"notifications/initialized"}', file=child.stdin, flush=True)
        schemas = {t["name"]: t["inputSchema"] for t in rpc("tools/list")["tools"]}
        tools = set(schemas)
        # MCP clients may cache the list before the first presentation is opened.
        for tool in ("act", "observe", "tree", "screenshot", "lease"):
            assert "window" in schemas[tool].get("properties", {}), tool
        assert "press" not in schemas["act"]["properties"]["steps"]["items"]["properties"]
        assert {"present", "lease", "tree", "act", "diff"} <= tools
        assert tools.isdisjoint({"reload", "check", "profile", "timeline"})
        call("profile", "permission_denied", steps=[])
        assert ("render" in tools) == home
        assert set(call("capabilities")["tools"]) == tools
        call("act", "invalid_principal", caller="user", steps=[{"click": "next"}])
        call("act", "permission_denied", steps=[{"press": {"x": 10, "y": 10}}])
        if home:
            call("act", "confirmation_required", steps=[{"click": "power-7"}])
            # A visible switch tests denial independently of the lock's policy response.
            assert node("power-2", primary=True)["checked"]
            call("act", "permission_denied", steps=[{"click": "power-2"}])
            assert node("power-2", primary=True)["checked"]

        if options.pip_only:
            call("observe")
            time.sleep(0.35)
        else:
            target = "hub" if home else "feature"
            call("snapshot", id=target)
            for ttl in (5000, 350):
                call("lease", id=target, property="dim", value=0.6, ttlMs=ttl)
                call("diff", "visual_mismatch", id=target)
                if ttl == 350:
                    time.sleep(0.45)
                else:
                    call("lease", id=target, property="dim", value=None)
                assert call("diff", id=target)["comparison"]["changedPixels"] == 0

        memory = [rss()]
        for i in range(8 if options.pip_only else 3):
            first = i == 0 and not options.pip_only
            surface = call("present", role=role, action="open")
            assert surface["outcome"] == "adjusted", surface
            window = surface["window"]
            assert call("capabilities", window=window)["logicalSize"] == surface["bounds"][2:]
            if home:
                if first:
                    expect("lamp-status", "켜짐")
                    assert node("power-1", primary=True)["checked"]
                    click("lamp-toggle")
                    call("act", steps=[{"expect": {"id": "power-1", "checked": False}}])
                    call("act", "permission_denied", window=window, steps=[{"click": "revoke"}])
                    note = dict(id="note", property="data", path="/text")
                    call("lease", **note, value="임시 제안", ttlMs=5000)
                    assert node("note-field")["value"] == "임시 제안"
                    edit = {"type": {"id": "note-field", "text": "독서등 켜기"}}
                    call("act", window=window, steps=[edit])
                    call("lease", **note, value=None)
                assert node("note-field")["value"] == "독서등 켜기"
                expect("lamp-status", "꺼짐")
            else:
                expect("toggle", "일시 정지")
                expect("now-playing", "신텔" if options.pip_only or i == 0 else "강철의 눈물")
                if options.pip_only:
                    time.sleep(0.5)
                elif first:
                    expect_motion({"window": window})
                    click("toggle")
                    expect("toggle", "계속 재생")
                    call("act", steps=[{"click": "next"}])
                    expect("now-playing", "신텔")
                    second = call("present", role=role, action="open")["window"]
                    assert second != window
                    call("present", "presentation_limit", role=role, action="open")
                    call("present", "window_required", role=role, action="close")
                    call("act", window=second, steps=[{"expect": {"id": "now-playing", "name": "강철의 눈물"}}])
                    call("snapshot", window=window, id="picture")
                    expect_motion({"window": second})
                    assert call("diff", window=window, id="picture")["comparison"]["changedPixels"] == 0
                    expect("toggle", "계속 재생")
                    call("present", role=role, action="close", window=second)
                    call("tree", "unknown_window", window=second)
                    click("forward")
                    expect("toggle", "계속 재생")
                    assert int(node("time")["name"][3:5]) >= 10
            if first:
                call("screenshot", window=window)
            if not home and first:
                call("act", steps=[{"click": "play"}])
                expect("toggle", "일시 정지", primary=True)
                expect("now-playing", "강철의 눈물", primary=True)
                expect("now-playing", "신텔")
                expect("toggle", "계속 재생")
                click("toggle")
                expect_motion({}, {"window": window})
                call("act", steps=[{"click": "exit"}])
                expect("toggle", "일시 정지")
                expect_motion({"window": window})
            opened = rss()
            assert call("present", role=role, action="close")["outcome"] == "closed"
            call("tree", "unknown_window", window=window)
            time.sleep(0.35 if options.pip_only else 0.15)
            if options.pip_only:
                assert subprocess.run(["pgrep", "-P", str(child.pid)], stdout=subprocess.DEVNULL).returncode == 1
            memory.append((opened, rss()))
        print(role, "passed, RSS KiB before and (open, closed)", memory)
    finally:
        child.stdin.close()
        try:
            child.wait(timeout=5)
        except subprocess.TimeoutExpired:
            child.kill()
            child.wait()
            raise
        if child.returncode:
            raise RuntimeError(f"{app} exited with {child.returncode}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("homi", type=Path)
    parser.add_argument("cinema", type=Path)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--show", action="store_true")
    parser.add_argument("--pip-only", action="store_true", help="measure eight PiP cycles without captures or primary playback")
    options = parser.parse_args()
    if options.out:
        options.out.mkdir(exist_ok=True, parents=True)
    if not options.pip_only:
        exercise(options.homi, "assistant", options)
    exercise(options.cinema, "pip", options)
