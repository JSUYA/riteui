"""Exercise rendered input, media and transition callbacks via the RiteUI CLI."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
APP = Path(sys.argv.pop(1)).resolve() if __name__ == "__main__" else None


@unittest.skipUnless(APP, "pass the ui_gallery binary built with --features agent")
class Gallery(unittest.TestCase):
    def cli(self, *args, steps):
        env = os.environ.copy()
        env.pop("RITEUI_AGENT_FIXED", None)
        run = subprocess.run(
            [sys.executable, HERE / "rite", *args, "--app", APP, "--steps", "-", "--json"],
            input=json.dumps({"steps": steps}), env=env, cwd=HERE,
            capture_output=True, text=True, timeout=30,
        )
        self.assertEqual(run.returncode, 0, run.stderr[-500:] + run.stdout[-900:])
        report = json.loads(run.stdout)
        self.assertTrue(report["ok"], report.get("error"))
        return report["results"][-1]

    def events(self, demo, *actions):
        result = self.cli("tree", "--render", "--id", "event-log", "--depth", "6", "--limit", "180",
                          steps=[{"click": "open-" + demo}, {"wait": 260}, *actions])
        nodes = {n["id"]: n.get("name", "") for n in result["nodes"] if n.get("id")}
        return [(nodes[f"event-{i}"], nodes[f"value-{i}"]) for i in range(32) if f"event-{i}" in nodes]

    def test_fixtures(self):
        for filename, flags in [("steps.json", []), ("pointer.json", ["--render"])]:
            with self.subTest(filename):
                steps = json.loads((HERE / filename).read_text())["steps"]
                self.cli("check", "--compact", *flags, steps=steps)

    def test_catalog_previews_open_the_demo(self):
        # Hit the field and switch themselves at 1360 × 900, not the card captions.
        field = {"x": 934, "y": 406}
        switch = {"x": 342, "y": 487}
        self.cli("check", "--render", "--compact", steps=[
            {"press": "save-TextField"}, {"release": "save-TextField"}, {"wait": 200},
            {"expect": {"id": "save-TextField", "name": "TextField 즐겨찾기 해제"}},
            {"press": field}, {"release": field}, {"wait": 280},
            {"expect": {"id": "demo-title", "name": "TextField"}},
            {"click": "back"}, {"wait": 280}, {"click": "view-list"},
            {"press": switch}, {"release": switch}, {"wait": 280},
            {"expect": {"id": "demo-title", "name": "Switch"}},
            {"expect": {"id": "status", "name": "켜짐"}},
        ])

    def test_switch_thumb_moves_between_endpoints(self):
        track = self.cli("timeline", "--id", "toggle", "--frames", "0,40,90,180,350",
                         steps=[{"click": "open-Switch"}, {"wait": 260},
                                {"press": "toggle"}, {"release": "toggle"}])
        x = [s["nodes"][0]["children"][1]["bounds"][0] for s in track["samples"]]
        self.assertTrue(all(a > b for a, b in zip(x, x[1:])), x)

    def test_pointer_and_hold(self):
        log = self.events("PointerEvents", {"hover": "pad"}, {"press": "pad"},
                          {"wait": 850}, {"release": "pad"}, {"wait": 100})
        for event in ("on_hover_event", "on_hover_change", "on_touch_event", "on_press_change",
                      "on_long_press", "on_focus_change", "on_layout"):
            self.assertIn(event, [name for name, _ in log])
        drop = self.events("DragDrop", {"drag": {"id": "from", "dx": 148, "duration": 430}})
        self.assertIn(("on_drop", "RiteUI"), drop)

    def test_scroll_and_swipe(self):
        for demo, target, delta, jump in [
            ("PageView", "pages", {"dx": -240}, None),
            ("List", "items", {"dy": -105}, "jump"),
            ("ScrollView", "scroll", {"dy": -105}, "bottom"),
        ]:
            with self.subTest(demo):
                drag = {"id": target, **delta, "duration": 380, "touch": True}
                log = self.events(demo, {"drag": drag}, {"wait": 1200})
                self.assertIn(("on_drag_change", "true"), log)
                self.assertIn(("on_drag_change", "false"), log)
                self.assertIn(("on_scrolling_change", "false"), log)
                self.assertGreater(float(dict(reversed(log))["on_scroll_end"]), 0)
                if demo == "PageView":
                    self.assertIn(("on_page_change", "1"), log)
                # A drag can stop without inertia. An explicit scroll emits position updates.
                if jump:
                    log = self.events(demo, {"click": jump}, {"wait": 600})
                self.assertIn("on_scroll", [name for name, _ in log])
                if demo == "List":
                    self.assertIn("on_visible_change", [name for name, _ in log])

    def test_inline_links(self):
        # Hit the text span itself at the default 1360 x 900 logical size.
        for demo, x, y, href in [("TextField", 661, 318, "rite"), ("TextEditor", 620, 293, "note"),
                                 ("Text", 850, 365, "gallery")]:
            with self.subTest(demo):
                point = {"x": x, "y": y}
                log = self.events(demo, {"press": point}, {"release": point}, {"wait": 200})
                self.assertIn(("on_link", href), log)
                if demo == "Text":
                    self.assertIn("on_render", [name for name, _ in log])

    def test_images_and_animation_end(self):
        log = self.events("Image", {"click": "broken"}, {"wait": 550})
        self.assertIn(("on_load", "Ready"), log)
        self.assertIn(("on_load", "Failed"), log)
        for demo in ("AnimatedImage", "Lottie"):
            with self.subTest(demo):
                log = self.events(demo, {"wait": 2500})
                self.assertIn(("on_load", "Ready"), log)
                self.assertIn(("on_finish", demo), log)

    @unittest.skipUnless(sys.platform == "darwin", "the page uses macOS WebKit")
    def test_webkit_settles_after_each_headless_request(self):
        self.cli("check", "--compact", steps=[
            {"click": "open-WebView"}, {"expect": {"id": "web-status", "name": "WebKit 준비 완료"}},
            {"click": "web"}, {"expect": {"id": "value-0", "name": "WebKit · 1회 클릭"}},
            {"click": "reset"}, {"expect": {"id": "web-status", "name": "WebKit 준비 완료"}},
        ])

    def test_software_media_reaches_the_optimized_renderer(self):
        # Crop to the image. Button state can change even when a frame is rejected.
        with tempfile.TemporaryDirectory() as tmp:
            def capture(name, *steps):
                image = Path(tmp) / name
                self.cli("screenshot", "--id", "stream", "--output", image, steps=[
                    {"click": "open-MediaSurface"}, {"wait": 450}, {"click": "run"},
                    *steps, {"wait": 100}])
                return image.read_bytes()

            self.assertNotEqual(capture("first.png"), capture("flipped.png", {"click": "flip"}))

    def test_local_player_and_gl_callbacks(self):
        log = self.events("VideoPlayer", {"click": "play"}, {"wait": 250},
                          {"click": "pause"}, {"click": "stop"})
        for event in ("on_ready", "play", "pause", "stop"):
            self.assertIn((event, "VideoPlayer"), log)
        log = self.events("GlSurface", {"click": "clear"}, {"click": "render"}, {"wait": 500})
        self.assertIn(("render", "1"), log)
        self.assertIn("render_frame", [name for name, _ in log])

    def test_modal_lifecycle_and_actions(self):
        opened = [{"click": "open"}, {"wait": 450}]
        log = self.events("AlertDialog", *opened, {"back": True}, {"wait": 480})
        self.assertIn(("on_shown", "AlertDialog"), log)
        self.assertIn(("on_dismiss", "AlertDialog"), log)
        save = {"x": 725, "y": 497}
        log = self.events("AlertDialog", *opened, {"press": save}, {"release": save}, {"wait": 480})
        self.assertIn(("action", "저장"), log)
        log = self.events("Dialog", *opened, {"click": "green"}, {"wait": 450})
        self.assertIn(("on_shown", "Dialog"), log)
        self.assertIn(("on_click", "초록"), log)
        log = self.events("Toast", {"click": "toast"}, {"wait": 2250})
        self.assertIn(("on_hidden", "Toast"), log)

    def test_navigation_and_motion(self):
        log = self.events("NavigationStack", {"click": "push-1"}, {"wait": 520},
                          {"click": "pop-2"}, {"wait": 520})
        for event in ("on_appear", "on_disappear", "on_screen_change"):
            self.assertIn(event, [name for name, _ in log])
        track = self.cli("timeline", "--id", "shape", "--frames", "0,220,550",
                         steps=[{"click": "open-Motion"}, {"wait": 300}, {"click": "animate"}])
        start, middle, end = [s["nodes"][0]["bounds"][2] for s in track["samples"]]
        self.assertTrue(start < middle < end, (start, middle, end))


if __name__ == "__main__":
    unittest.main()
