"""Rendered Homi regression checks. Pass the path of a binary built with --features agent."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

APP = Path(sys.argv.pop(1)).resolve() if __name__ == "__main__" else None
HERE = Path(__file__).resolve().parent


@unittest.skipUnless(APP, "pass an iot-home agent binary")
class Motion(unittest.TestCase):
    def cli(self, *args, steps=None):
        with tempfile.TemporaryDirectory() as directory:
            command = [HERE / "rite", *args, "--app", APP, "--json"]
            if steps is not None:
                command.extend(["--steps", "-"])
            process = subprocess.run(command, cwd=directory, text=True, input=json.dumps({"steps": steps}),
                                     timeout=45, capture_output=True)
        self.assertEqual(process.returncode, 0, process.stderr + process.stdout[:1000])
        return json.loads(process.stdout)["results"]

    def sample(self, ids, steps, frames="0,50,160"):
        query = [arg for key in ids for arg in ("--id", key)]
        result = self.cli("timeline", "--frames", frames, *query, steps=steps)[-1]
        self.assertEqual(result["clock"], "virtual")
        return [s["nodes"] for s in result["samples"]]

    def test_switch_reversal(self):
        def thumb(steps):
            return [row[0]["children"][1]["bounds"][0] for row in self.sample(["power-1"], steps)]
        tap = {"click": "power-1"}
        right, middle, left = thumb([tap])
        self.assertTrue(right > middle > left)
        self.assertAlmostEqual(right - left, 28)
        start, returning, end = thumb([tap, {"wait": 50}, tap])
        self.assertAlmostEqual(start, middle)
        self.assertTrue(start < returning < end)
        self.assertAlmostEqual(right, end)

    def test_room_scroll_and_lottie(self):
        room = self.sample(["room-photos"], [{"click": "room-2"}], "0,100,500")
        start, mid, end = [r[0]["scroll"][0] for r in room]
        self.assertTrue(start < mid < end, (start, mid, end))
        self.assertAlmostEqual(end-start, room[0][0]["bounds"][2])
        nav = self.sample(["nav-bolt"], [{"click": "nav-bolt"}], "0,160,320")
        frames = [n[0]["children"][0]["lottie"]["frame"] for n in nav]
        self.assertTrue(frames[0] < frames[1] < frames[2], frames)

    def test_page_direction_and_fixed_control(self):
        steps = [{"click": "nav-bolt"}, {"wait": 500}]
        ids = ["next"] + [f"usage-{i}" for i in range(1, 8)]
        for action, sign in [("next", 1), ("prev", -1)]:
            steps.append({"click": action})
            samples = self.sample(ids, steps, "0,60,500")
            self.assertEqual(len({r[0]["bounds"][0] for r in samples}), 1)
            item = next(i for i, node in enumerate(samples[-1][1:], 1) if "bounds" in node)
            x, y, z = [row[item]["bounds"][0] for row in samples]
            self.assertTrue((x-y)*sign > 0 and (y-z)*sign > 0, (action, x, y, z))
            steps.append({"wait": 500})

    def test_power_and_zoomed_drag(self):
        mode = "--window" if "RITEUI_TEST_SCALE" in os.environ else "--render"
        report = self.cli("check", mode, "--compact", "--steps", HERE / "pointer.json")
        frame = report[-1]["frameInfo"]
        self.assertEqual(frame["logicalSize"], [1920, 1280])
        scale = float(os.environ.get("RITEUI_TEST_SCALE", 1))
        self.assertEqual(frame["pixelSize"], [round(n * scale) for n in frame["logicalSize"]])
        act = report[1]
        self.assertEqual(act["completed"], 19)
        self.assertEqual(act["inputs"][1]["pressed"]["id"], "spot-power-1")
        self.assertEqual(act["inputs"][-1]["start"]["handler"]["id"], "room-photos")
        timed = self.cli("profile", "--steps", HERE / "pointer.json")[-1]
        self.assertEqual(timed["skippedCaptures"], [act["captures"][0]["step"]])
        self.assertEqual([i["step"] for i in timed["inputs"][:3]], [2, 3, 6])

    def test_repeatable_home_snapshot(self):
        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory) / "base"
            steps = [{"click": "spot-power-1"}, {"wait": 200}]
            self.cli("snapshot", "--output", base, steps=steps)
            result = self.cli("diff", "--baseline", base, "--output", Path(directory) / "diff", steps=steps)
            self.assertEqual(result[-1]["comparison"]["changedPixels"], 0)

    def test_profile_tracks_room_images_and_energy_motion(self):
        for button, source in [("expand-room", "room.rs"), ("nav-bolt", "energy.rs")]:
            steps = [{"click": button}, {"wait": 420}]
            costs = self.cli("profile", "--components", steps=steps)[-1]["components"]
            self.assertTrue(any(source in (n["source"] or "") for n in costs["top"]), costs["top"])
            for phase in ["rebuild", "measure", "arrange", "draw", "image", "lottie"]:
                self.assertGreater(costs["phases"][phase]["calls"], 0)

    def test_profile_finds_decorative_progress_without_exposing_it_to_screen_readers(self):
        steps = [{"click": "nav-grid"}, {"wait": 480}, {"click": "power-5"}, {"click": "power-6"},
                 {"wait": 600}, {"expect": {"id": "power-6", "checked": True}},
                 {"expect": {"id": "progress-5", "present": False}}]
        report = self.cli("profile", "--id", "progress-5", "--id", "progress-6", "--id", "absent", steps=steps)
        costs = report[-1]["components"]
        self.assertEqual(costs["unobserved"], ["absent"])
        self.assertEqual({n["target"] for n in costs["top"] if n["phases"].get("lottie")},
                         {"progress-5", "progress-6"})

    def test_registered_speaker_has_one_switch(self):
        steps = json.loads((HERE / "steps.json").read_text())["steps"]
        added = next(i for i, step in enumerate(steps) if step.get("expect", {}).get("id") == "power-9")
        result = self.cli("inspect", "--id", "power-9", steps=steps[:added+1])[-1]
        self.assertEqual(result["total"], 1)


if __name__ == "__main__":
    unittest.main()
