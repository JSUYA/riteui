"""Run with an Open Cinema binary built with --features agent. Uses real SDL and FFmpeg."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
APP = Path(sys.argv.pop(1)).resolve() if __name__ == "__main__" else None
SCALE = os.environ.get("RITEUI_TEST_SCALE")
RENDER = "--window" if SCALE else "--render"


@unittest.skipUnless(APP, "pass the Open Cinema binary")
class OpenCinema(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.cwd = Path(tmp.name)

    def cli(self, *args, steps=None, ok=True, env=None):
        command = [sys.executable, HERE / "rite", *args, "--app", APP, "--json"]
        if steps:
            command.extend(["--steps", "-"])
        run = subprocess.run(command, text=True, capture_output=True, timeout=55,
                             cwd=self.cwd, env=env, input=json.dumps({"steps": steps}))
        self.assertEqual(run.returncode, 0 if ok else 1, run.stdout[:1600] + run.stderr)
        report = json.loads(run.stdout)
        self.assertEqual(report["ok"], ok, report)
        return report["results"][-1]

    def test_agent_and_pointer_scenarios(self):
        self.cli("check", "--compact", "--steps", HERE / "steps.json")
        report = self.cli("check", RENDER, "--compact", "--steps", HERE / "pointer.json")
        frame = report["frameInfo"]
        self.assertEqual(frame["logicalSize"], [1440, 900])
        scale = float(SCALE or 1)
        self.assertEqual(frame["pixelSize"], [round(n * scale) for n in frame["logicalSize"]])

    def test_touch_scroll_moves_the_catalog_and_returns_to_the_top(self):
        steps = json.loads((HERE / "scroll.json").read_text())["steps"]

        def offset(actions):
            result = self.cli("timeline", "--size", "1920x1080", "--id", "browse",
                              "--frames", "0", steps=actions)
            return result["samples"][0]["nodes"][0]["scroll"][1]

        self.assertGreater(offset(steps[:2]), 0)
        self.assertAlmostEqual(offset(steps), 0)

    def test_tab_motion_and_visual_changes(self):
        move = [{"click": "tab-movies"}]
        track = self.cli("timeline", "--id", "tab-line", "--frames", "0,75,230", steps=move)
        left, middle, right = [frame["nodes"][0]["bounds"][0] for frame in track["samples"]]
        self.assertTrue(left < middle < right)
        slide = self.cli("timeline", "--id", "banner-art", "--frames", "0,75,230",
                         steps=[{"click": "next"}])
        start, middle, end = [s["nodes"][0]["children"][0]["bounds"][0] for s in slide["samples"]]
        self.assertTrue(start > middle > end)
        self.assertAlmostEqual(end, 0.)
        self.cli("snapshot", "--output", "home")
        diff = ("diff", "--baseline", "home", "--output", "result")
        self.assertEqual(self.cli(*diff)["comparison"]["changedPixels"], 0)
        changed = self.cli(*diff, steps=[{"click": "next"}, {"wait": 310}], ok=False)
        self.assertGreater(changed["comparison"]["ratio"], 0.2)

    def test_video_pixels_change_then_freeze_on_pause(self):
        # Crop out the controls so that clock updates cannot pass as video motion.
        paths = [self.cwd / f"{n}.png" for n in range(4)]
        self.cli("check", "--render", "--compact", steps=[
            {"click": "play"}, {"wait": 900}, {"expect": {"id": "toggle", "name": "일시 정지"}},
            {"screenshot": str(paths[0])}, {"wait": 360}, {"screenshot": str(paths[1])},
            {"click": "toggle"}, {"wait": 230}, {"screenshot": str(paths[2])},
            {"wait": 1150}, {"screenshot": str(paths[3])},
            {"expect": {"id": "toggle", "name": "계속 재생"}}, {"click": "exit"}
        ])
        def pixels(path):
            return subprocess.check_output(["ffmpeg", "-v", "error", "-i", path, "-vf",
                                            "crop=960:470", "-f", "framecrc", "-"], timeout=5)
        a, b, c, d = map(pixels, paths)
        self.assertNotEqual(a, b)
        self.assertEqual(c, d)

    def test_hls_seek_while_paused_then_replay_in_resized_window(self):
        self.cli("check", RENDER, "--compact", "--size", "1280x720", steps=[
            {"click": "previous"}, {"click": "play"}, {"wait": 800}, {"click": "toggle"},
            {"drag": {"id": "seek", "dx": 269, "duration": 150}}, {"wait": 650},
            {"expect": {"id": "time", "name": "00:21   /   00:28"}},
            {"expect": {"id": "toggle", "name": "계속 재생"}},
            {"click": "toggle"}, {"click": "forward"}, {"wait": 1900},
            {"expect": {"id": "again", "present": True}}, {"click": "again"}, {"wait": 700},
            {"expect": {"id": "toggle", "name": "일시 정지"}}, {"click": "exit"}
        ])

    def test_live_still_advances_after_a_complete_loop(self):
        result = self.cli("inspect", "--render", "--id", "time", steps=[
            {"click": "tab-live"}, {"click": "play"}, {"wait": 32000},
            {"expect": {"id": "error", "present": False}},
            {"expect": {"id": "seek", "present": False}}
        ])
        self.assertRegex(result["nodes"][0]["name"], r"00:(29|3\d)")

    def test_missing_decoder_can_retry_and_exit(self):
        if sys.platform == "darwin":
            # Hide FFmpeg only. The accessibility connection needs launchctl.
            (self.cwd / "launchctl").symlink_to(shutil.which("launchctl"))
        self.cli("check", "--compact", "--render", env=dict(os.environ, PATH=str(self.cwd)),
                 steps=[{"click": "play"}, {"wait": 450}, {"expect": {"id": "error", "present": True}},
                        {"click": "retry"}, {"wait": 450}, {"click": "exit"},
                        {"expect": {"id": "banner", "present": True}}])


if __name__ == "__main__":
    unittest.main()
