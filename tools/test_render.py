"""End-to-end agent tests. SDL dummy presents real software frames without a desktop."""
import json
import os
import struct
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
APP = TARGET / "debug/examples/counter"


class Render(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        subprocess.run(["cargo", "build", "--locked", "-p", "riteui", "--features", "agent",
                        "--example", "counter"], cwd=ROOT, check=True)

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.cwd = Path(tmp.name)

    def cli(self, *args, steps=None, ok=True):
        extra = ["--steps", "-"] if steps else []
        p = subprocess.run([ROOT / "rite", *args, "--app", APP, "--json", *extra],
                           input=json.dumps({"steps": steps}), cwd=self.cwd, text=True,
                           capture_output=True, timeout=30)
        self.assertEqual(p.returncode, 0 if ok else 1, p.stdout + p.stderr)
        report = json.loads(p.stdout)
        self.assertIs(report["ok"], ok, report)
        return report["results"][-1] if report["results"] else report

    def test_capture_uses_composited_pixels_and_rejects_empty_crops(self):
        file = self.cwd / "frames" / "frame.png"
        args = ("screenshot", "--output", file)
        full = self.cli(*args)
        self.assertEqual(full["pixelRect"], [0, 0, 320, 200])
        before = file.read_bytes()
        self.assertEqual(struct.unpack(">II", before[16:24]), (320, 200))
        self.assertNotIn("base64", json.dumps(full))
        self.cli(*args, steps=[{"click": "add"}])
        self.assertNotEqual(file.read_bytes(), before)
        rect = self.cli(*args, "--id", "add")["pixelRect"]
        self.assertEqual(tuple(rect[2:]), struct.unpack(">II", file.read_bytes()[16:24]))
        self.assertLess(rect[2], 320)
        self.assertEqual(self.cli(*args, "--region", "0", "5", "16", "8")["pixelRect"], [0, 5, 16, 8])
        self.assertEqual(self.cli(*args, "--id", "missing", ok=False)["code"], "not_found")
        self.assertEqual(self.cli(*args, "--region", "999", "0", "2", "2", ok=False)["code"], "capture_failed")

    def test_diff_keeps_baseline_and_reports_changed_pixels(self):
        base, out = self.cwd / "base", self.cwd / "compare"
        snapshot = ("snapshot", "--output", base)
        diff = ("diff", "--baseline", base, "--output", out)
        original = self.cli(*snapshot)
        self.assertIn("--update", self.cli(*snapshot, ok=False)["error"])
        self.assertEqual(self.cli(*diff)["comparison"]["changedPixels"], 0)
        changed = self.cli(*diff, steps=[{"click": "add"}], ok=False)
        self.assertEqual(changed["code"], "visual_mismatch")
        self.assertIn("changedBounds", changed["fix"])
        self.assertGreater(changed["comparison"]["ratio"], 0)
        self.assertEqual(len(changed["comparison"]["changedBounds"]), 4)
        self.assertTrue(all((out / f).is_file() for f in ("current.png", "diff.png", "report.json")))
        self.assertEqual((base / "baseline.png").read_bytes(), (out / "baseline.png").read_bytes())
        self.assertNotIn("base64", json.dumps(changed))
        self.assertEqual(self.cli(*diff, "--size", "400x300", ok=False)["code"], "incompatible_baseline")
        self.assertEqual(self.cli(*diff, "--tolerance", "256", ok=False)["code"], "invalid_argument")
        self.assertNotEqual(self.cli(*snapshot, "--update", steps=[{"click": "add"}])["pngSha256"],
                            original["pngSha256"])
        (base / "baseline.png").write_bytes(b"bad")
        self.assertIn("metadata", self.cli(*diff, ok=False)["error"])

    def test_mcp_snapshot_is_local_to_one_session(self):
        calls = [("diff", {}), ("snapshot", {}), ("diff", {}), ("act", {"steps": [{"click": "add"}]}),
                 ("diff", {})]
        requests = [json.dumps({"jsonrpc": "2.0", "id": i, "method": "tools/call",
                               "params": {"name": name, "arguments": args}}) for i, (name, args) in enumerate(calls)]
        p = subprocess.run([APP, "--agent"], input="\n".join(requests)+"\n", text=True, timeout=20,
                           capture_output=True, check=True, env=dict(os.environ, SDL_VIDEODRIVER="dummy",
                           SDL_RENDER_DRIVER="software", RITEUI_AGENT_EXIT_ON_EOF="1", RITEUI_AGENT_FIXED="1"))
        results = [json.loads(line)["result"] for line in p.stdout.splitlines()]
        self.assertEqual(results[0]["structuredContent"]["code"], "missing_baseline")
        self.assertEqual(results[2]["structuredContent"]["comparison"]["changedPixels"], 0)
        self.assertEqual(results[-1]["structuredContent"]["code"], "visual_mismatch")
        self.assertEqual([c["type"] for c in results[-1]["content"]], ["text", "image", "image"])

    def test_pointer_replay_and_cancellation(self):
        def inspect(steps):
            return self.cli("inspect", "--render", "--id", "add", steps=steps)["nodes"][0]

        self.assertTrue(inspect([{"hover": "add"}])["hovered"])
        self.assertFalse(inspect([{"hover": "add"}, {"leave": True}])["hovered"])
        pressed = self.cwd / "press.png"
        self.assertTrue(inspect([{"press": "add"}, {"screenshot": str(pressed)}])["pressed"])
        self.assertTrue(pressed.is_file())
        captured = self.cli("inspect", "--render", "--size", "1920x1280", "--id", "count",
                            steps=[{"press": "add"}, {"screenshot": str(pressed)}, {"release": "add"}])
        self.assertEqual(captured["nodes"][0]["name"], "1")
        finger = {"id": "add", "touch": True}
        outside = {"x": 215, "y": 105}
        steps = [{"press": "add"}, {"move": outside}, {"release": outside},
                 {"press": finger}, {"cancel": True}, {"expect": {"id": "count", "name": "0"}},
                 {"press": "add"}, {"release": "add"}, {"press": "add"}, {"release": "add"},
                 {"expect": {"id": "count", "name": "2"}}]
        node = inspect(steps)
        self.assertFalse(node["pressed"])
        self.assertEqual(self.cli("inspect", "--id", "add", steps=steps, ok=False)["code"], "unsupported")
        bad = self.cli("inspect", "--id", "add", "--render", steps=[{"click": "add"}, {"drag": {"id": "add"}}], ok=False)
        self.assertEqual((bad["code"], bad["completed"]), ("invalid_step", 0))
        self.assertIn('"steps"', bad["fix"])
        self.assertEqual(self.cli("inspect", "--id", "add", "--render",
                                  steps=[{"press": {"id": "add", "frame": 900000}}], ok=False)["code"], "stale_frame")

    def test_step_failure_preserves_earlier_pointer_and_image_evidence(self):
        steps = [{"press": "add"}, {"screenshot": "before.png"}, {"release": "add"},
                 {"expect": {"id": "count", "name": "2"}}, {"screenshot": "after.png"}]
        report = self.cli("inspect", "--render", "--id", "count", steps=steps, ok=False)
        self.assertEqual((report["failedStep"], report["completed"], report["actual"]), (4, 3, "1"))
        self.assertIn("binding", report["fix"])
        self.assertEqual([p["step"] for p in report["inputs"]], [1, 3])
        self.assertEqual(report["captures"][0]["step"], 2)
        self.assertTrue((self.cwd / "before.png").exists())
        self.assertFalse((self.cwd / "after.png").exists())

    def test_profile_replays_warmups_excludes_images_and_preserves_failures(self):
        steps = [{"press": "add"}, {"release": "add"}, {"wait": 100}]
        report = self.cli("profile", "--warmup", "1", "--repeat", "2", "--idle-ms", "50", steps=steps)
        self.assertEqual(report["inputToSubmit"]["count"], 4)
        self.assertGreaterEqual(report["work"]["count"], 4)
        self.assertGreater(report["work"]["medianMs"], 0)
        self.assertEqual([i["step"] for i in report["inputs"]], [1, 2, 1, 2])
        self.assertEqual(report["targetHz"], 60)
        self.assertNotIn("components", report)
        detail = self.cli("profile", "--components", steps=steps)["components"]
        self.assertLessEqual(len(detail["top"]), 10)
        self.assertGreater(detail["phases"]["draw"]["calls"], 0)
        self.assertTrue(any(row["source"] for row in detail["top"]))
        self.assertTrue(all(row["subtreeMs"] >= row["selfMs"] for row in detail["top"]))
        self.assertTrue(detail["worstFrame"])
        self.assertAlmostEqual(sum(p["selfMs"] for p in detail["phases"].values()), detail["measuredMs"])
        self.assertAlmostEqual(report["budgetMs"], 1000 / 60)
        bad = self.cli("profile", steps=[{"click": "add"}, {"expect": {"id": "count", "name": "10"}}], ok=False)
        self.assertEqual((bad["run"], bad["failedStep"], bad["completed"]), (1, 2, 1))
        self.assertEqual(self.cli("profile", steps=[{"screenshot": "bad.png"}], ok=False)["code"], "invalid_argument")
        same = self.cli("profile", steps=[{"press": "add"}, {"screenshot": "bad.png"}, {"release": "add"}])
        self.assertEqual([row["step"] for row in same["inputs"]], [1, 3])
        self.assertEqual(same["skippedCaptures"], [2])
        self.assertFalse((self.cwd / "bad.png").exists())

    def test_frame_comparison_reports_each_requested_panel_size(self):
        output = subprocess.check_output([sys.executable, ROOT / "tools/compare_frames.py", APP,
                                          "--size", "480x320", "--size", "800x480", "--json"], cwd=self.cwd)
        report = json.loads(output)
        self.assertEqual(report["sample"], "counter")
        self.assertEqual([m["size"] for m in report["measurements"]], ["480x320", "800x480"])
        for measurement in report["measurements"]:
            self.assertEqual(measurement["changedPixels"], 0)
            run, = measurement["runs"]["sdk"]
            self.assertEqual(run["work"]["medianMs"], measurement["medianWorkMs"]["sdk"])
            self.assertGreater(run["inputToSubmit"]["p95Ms"], 0)

    def test_timeline_checks_order_and_correlates_images(self):
        frames = self.cwd / "frames"
        result = self.cli("timeline", "--frames", "0,20,80", "--id", "add", "--output", frames,
                          steps=[{"press": "add"}])
        self.assertEqual(result["clock"], "virtual")
        samples = result["samples"]
        self.assertEqual([s["observedMs"] for s in samples], [0, 20, 80])
        self.assertEqual(len({s["frameInfo"]["frame"] for s in samples}), 3)
        for row in samples:
            self.assertTrue((frames / f'{row["requestedMs"]:05d}.png').exists())
            self.assertEqual(row["nodes"][0]["id"], "add")
        invalid = self.cli("timeline", "--frames", "100,50", steps=[{"click": "add"}], ok=False)
        self.assertEqual(invalid["code"], "invalid_argument")
        real = self.cli("timeline", "--frames", "0,25", "--realtime", "--id", "count")
        self.assertGreaterEqual(real["samples"][-1]["observedMs"], 25)

    def test_frame_identity_and_coordinates(self):
        logical = self.cli("capabilities")
        self.assertEqual(logical["mode"], "logical")
        self.assertNotIn("frameInfo", logical)
        live = self.cli("capabilities", "--render", "--size", "640x480")
        self.assertEqual(live["mode"], "offscreen")
        self.assertEqual(live["frameInfo"]["pixelSize"], [640, 480])
        tree = self.cli("inspect", "--render", "--id", "count", steps=[{"click": "add"}])
        self.assertEqual(tree["nodes"][0]["name"], "1")
        frame = tree["frameInfo"]
        self.assertEqual(frame["logicalSize"], [320, 200])
        self.assertEqual(frame["renderer"], "software")
        self.assertFalse(frame["gpuComposited"])
        self.assertGreater(frame["frame"], 0)
        self.assertGreater(frame["layout"], 0)
        self.assertFalse(self.cli("capabilities", "--render", "--size", "65535x1", ok=False)["ok"])


if __name__ == "__main__":
    unittest.main()
