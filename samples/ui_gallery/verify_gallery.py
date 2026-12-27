"""Run pointer scenarios in one live RiteUI agent. Save per-demo frames and timings."""

import argparse
import base64
import json
import os
import re
import select
import subprocess
import sys
from pathlib import Path

WEBKIT = sys.platform == "darwin"


def drag(target, dx=0, dy=0):
    return {"drag": {"id": target, "dx": dx, "dy": dy, "duration": 320, "touch": True}}


def expect(target, name):
    return {"expect": {"id": target, "name": name}}


def actions(*steps):
    for step in steps:
        if isinstance(step, int):
            yield {"wait": step}
        elif isinstance(step, str) or "x" in step:
            yield {"hover": step}
            yield {"press": step}
            yield {"wait": 35}
            yield {"release": step}
        else:
            yield step


# One expected event followed by the controls, waits in ms and state checks.
CASES = {
    "Button": ("on_click", "press-me", expect("clicks", "1회 클릭"), "disable"),
    "Switch": ("on_change", "toggle", 380, expect("status", "꺼짐")),
    "IconButton": ("on_click", "mark", expect("mark-label", "저장 취소")),
    "Checkbox": ("on_change", "updates", expect("total", "2개 선택")),
    "Radio": ("on_select", "pm", expect("choice", "오후")),
    "RadioGroup": ("on_change", "size-2", expect("size-label", "Aa  30 px")),
    "ProgressIndicator": ("on_change", "more", expect("percent", "50%"), "mode-1"),
    "TextField": (
        "on_change",
        "field",
        {"type": {"id": "field", "text": "가나다"}},
        expect("length", "3 / 24"),
        "select-all",
    ),
    "TextEditor": ("on_change", "editor", {"type": {"id": "editor", "text": "여러 줄\n둘째 줄"}}, "select-all"),
    "Text": ("on_link", {"x": 850, "y": 365}, "reveal"),
    "Markdown": ("on_change", "md-toggle", {"type": {"id": "md-input", "text": "# Test"}}, "md-toggle"),
    "Column": ("on_click", "gap", "align"),
    "Row": ("on_click", "align", "gap"),
    "Grid": ("columns", "cell-3", expect("value-0", "4"), "columns"),
    "Flex": ("width", "wrap"),
    "ZStack": ("on_click", {"x": 700, "y": 291}),
    "Place": ("on_click", "move"),
    "List": ("on_click", "jump", 170, "item-499", expect("value-0", "500")),
    "GridList": ("columns", "tile-1", "columns"),
    "Section": ("on_scroll", "item-0", drag("sections", dy=-90), 380),
    "ScrollView": ("on_scroll", "item-0", "bottom", 720),
    "PageView": ("on_page_change", drag("pages", dx=-240), 580, expect("page-number", "2 / 3")),
    "NavigationStack": ("on_screen_change", "push-1", 320, expect("screen-2", "화면 2")),
    "Dialog": ("on_shown", "open", 430, "green", 430, expect("value-0", "초록")),
    "AlertDialog": ("action", "open", 430, {"x": 725, "y": 497}, 430, expect("answer", "저장")),
    "Toast": ("on_hidden", "toast", 2190),
    "Image": ("zoom", "zoom"),
    "Canvas": ("on_click", "draw"),
    "Lottie": ("on_click", "pause", "seek", "play", 380),
    "AnimatedImage": ("on_click", "pause", "seek", "play", 540),
    "Chart": ("on_click", "plot", "chart-1", "plot", "chart-2"),
    "WebView": ("on_message", "web" if WEBKIT else "send-message"),
    "AppWidget": ("on_event", "widget", expect("widget-state", "ContentUpdated")),
    "GlSurface": ("render_frame", "clear", "render", 160, "render"),
    "VideoPlayer": ("pause", "play", 450, "pause", expect("playback", "일시 정지")),
    "MediaSurface": ("playing", "flip", 360, "run"),
    "Motion": ("on_click", "animate", 560),
    "PointerEvents": ("on_click", "pad", "resize"),
    "DragDrop": ("on_drop", drag("from", dx=148), 200, expect("to", "RiteUI")),
}

# Exclude the event log, buttons and focus rings from the surface comparisons.
SURFACES = {
    "Canvas": "canvas",
    "AppWidget": "widget",
    "Image": "picture",
    "Chart": "plot",
    "Lottie": "animation",
    "AnimatedImage": "animation",
    "MediaSurface": "stream",
    # Crop the orbit alone to exclude status text.
    "VideoPlayer": [748, 288, 104, 98],
}
if WEBKIT:
    SURFACES["WebView"] = "web"


class Agent:
    def __init__(self, process):
        self.process = process
        self.index = 0
        self.request(
            "initialize",
            protocolVersion="2025-06-18",
            capabilities={},
            clientInfo={"name": "gallery", "version": "1"},
        )
        self.request("notifications/initialized")

    def request(self, method, **params):
        packet = {"jsonrpc": "2.0", "method": method, "params": params}
        self.index += 1
        if not method.startswith("notifications/"):
            packet["id"] = self.index
        print(json.dumps(packet), file=self.process.stdin, flush=True)
        if "id" not in packet:
            return
        if not select.select([self.process.stdout], [], [], 25)[0]:
            raise TimeoutError(method)
        reply = json.loads(self.process.stdout.readline())
        if reply.get("id") != self.index or "error" in reply:
            raise RuntimeError(str(reply)[:300])
        return reply["result"]

    def call(self, tool, **args):
        result = self.request("tools/call", name=tool, arguments=args)
        data = result.get("structuredContent", {})
        if result["isError"] or data.get("issues"):
            raise RuntimeError((tool, result["content"][0]["text"][:300], data.get("issues")))
        if tool == "screenshot":
            scale = min(data["frameInfo"]["scale"])
            if abs(data["font"]["layoutScale"] - scale) > 0.001:
                raise AssertionError(("layout and drawable scales differ", data))
            if args.get("id") == "canvas":
                w, h = data["pixelRect"][2:]
                if abs(w - 300 * scale) > 1 or abs(h - 156 * scale) > 1:
                    raise AssertionError(("canvas must stay 300 × 156 points", w, h, scale))
            png = next(i["data"] for i in result["content"] if i["type"] == "image")
            return base64.b64decode(png, validate=True)
        return data

    def act(self, *steps):
        self.call("act", steps=list(actions(*steps)))


def verify(app, demo, group, out):
    event, *steps = CASES[demo]
    app.act("group-" + group, 270)
    start = app.call("profile", steps=list(actions("open-" + demo, 260, expect("demo-title", demo))), idleMs=0)
    app.call("check")
    if demo == "AppWidget":
        app.act("widget", 240, expect("widget-state", "Added"))
    if demo == "WebView" and WEBKIT:
        for _ in range(100):
            status = app.call("tree", id="web-status")["nodes"][0]["name"]
            if status == "WebKit 준비 완료":
                break
            app.act(100)
        else:
            raise TimeoutError(status)

    # The preview stays centered horizontally. Only the modal also follows the window height.
    width, height = start["frameInfo"]["logicalSize"]
    dx = (width - 1360) // 2
    dy = (height - 900) // 2 if demo == "AlertDialog" else 0
    for i, step in enumerate(steps):
        if isinstance(step, dict) and "x" in step:
            steps[i] = {"x": step["x"] + dx, "y": step["y"] + dy}
    surface = SURFACES.get(demo, [448, 225, 704, 286])
    if isinstance(surface, str):
        query = {"id": surface}
    else:
        query = {"region": [surface[0] + dx, *surface[1:]]}

    def capture(stage):
        png = app.call("screenshot", **query)
        (out / f"{demo}-{stage}.png").write_bytes(png)
        return png

    before = capture("before")
    action = app.call("profile", steps=list(actions(*steps, 275)), idleMs=40)
    after = capture("after")
    nodes = app.call("tree", id="event-log", depth=6, limit=185)["nodes"]
    events = [n["name"] for n in nodes if re.fullmatch(r"event-\d+", n.get("id", ""))]
    report = {"start": start, "action": action, "events": events, "changed": before != after}
    (out / f"{demo}.json").write_text(json.dumps(report))
    if event not in events or (demo in SURFACES and before == after):
        raise AssertionError((event, events, "changed", before != after))
    if not action["work"]["count"] or not action["inputs"]:
        raise AssertionError("no rendered input")
    if demo in ("VideoPlayer", "MediaSurface"):
        app.act(180)
        if app.call("screenshot", **query) != after:
            raise AssertionError("paused frame changed")
    if demo == "WebView" and WEBKIT:
        app.act(
            expect("value-0", "WebKit · 1회 클릭"),
            "web",
            "web",
            "web",
            400,
            expect("web-status", "WebKit · 4회 클릭"),
        )
    if demo == "AppWidget":
        app.act(
            "send-fault",
            expect("widget-state", "Faulted"),
            "widget",
            expect("widget-state", "Added"),
            "send-abort",
            expect("widget-state", "CreationAborted"),
            "send-retry",
            expect("widget-state", "Added"),
        )
    app.call("check")
    print(f"{demo:20} {action['work']['count']:4} frames   p95 {action['work']['p95Ms']:6.2f} ms", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--window", action="store_true")
    parser.add_argument("--size", choices=("1360x900", "1920x1280"), default="1360x900")
    args = parser.parse_args()
    source = Path(__file__).with_name("src") / "demos/mod.rs"
    groups = dict(re.findall(r"demo!\(\s*(\w+),\s*(\w+)::", source.read_text()))
    if groups.keys() != CASES.keys():
        raise AssertionError(groups.keys() ^ CASES.keys())
    args.output.mkdir(exist_ok=True, parents=True)
    env = dict(os.environ, RITEUI_AGENT_EXIT_ON_EOF="1", RITEUI_AGENT_SIZE=args.size)
    env.pop("RITEUI_AGENT_FIXED", None)
    if not args.window:
        env.update(SDL_VIDEODRIVER="dummy", SDL_RENDER_DRIVER="software")
    failed = []
    with subprocess.Popen(
        [args.app.resolve(), "--agent"], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True
    ) as process:
        try:
            app = Agent(process)
            for demo, group in groups.items():
                try:
                    verify(app, demo, group, args.output)
                except (RuntimeError, AssertionError, TimeoutError) as error:
                    print("FAIL", demo, error, flush=True)
                    failed.append(demo)
        finally:
            process.stdin.close()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                raise
    if failed or process.returncode:
        raise SystemExit(f"Failed {failed}, app exit {process.returncode}")


if __name__ == "__main__":
    main()
