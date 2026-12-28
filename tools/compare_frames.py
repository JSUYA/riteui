"""Replay fixed inputs at selected resolutions, optionally comparing against a reference executable."""
import argparse
import json
import platform
import statistics
import subprocess
import tempfile
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("source", type=Path, nargs="?", help="reference executable for pixel and timing regressions")
parser.add_argument("sdk", type=Path)
parser.add_argument("--sample", choices=["ui_gallery", "iot-home", "open-cinema"])
parser.add_argument("--size", action="append", metavar="WIDTHxHEIGHT",
                    help="repeat for multiple sizes (default: 1920x1280 and 3840x2560)")
parser.add_argument("--json", action="store_true", help="report host, renderer and timing distributions")
args = parser.parse_args()
root = Path(__file__).resolve().parents[1]
control = {None: "add", "ui_gallery": "toggle", "iot-home": "spot-power-1", "open-cinema": "next"}[args.sample]
actions = [{"click": "open-Switch"}, {"wait": 260}] if args.sample == "ui_gallery" else []
actions += [{"press": control}, {"release": control}]
# Sample the deferred release before the recoil ends on scrollable controls.
actions += [{"wait": 120}, {"wait": 230}] if args.sample else [{"wait": 80}]
steps = json.dumps({"steps": actions})


def run(app, size, command, *flags):
    proc = subprocess.run([root / "rite", command, "--app", app, "--size", size, "--steps", "-",
                           "--json", *flags], input=steps, text=True, stdout=subprocess.PIPE)
    result = json.loads(proc.stdout)
    if proc.returncode or not result["ok"]:
        message = result.get("error") or result["results"][-1]["text"]
        raise SystemExit(f"{app} {size} {command}: {message}")
    return result["results"][-1]


measurements = []
for size in args.size or ("1920x1280", "3840x2560"):
    with tempfile.TemporaryDirectory() as tmp:
        baseline = Path(tmp) / "baseline"
        run(args.source or args.sdk, size, "snapshot", "--output", baseline)
        diff = run(args.sdk, size, "diff", "--baseline", baseline, "--output", Path(tmp) / "actual", "--tolerance", "0")
        assert diff["comparison"]["changedPixels"] == 0, diff["comparison"]
        results = {"source": [], "sdk": []} if args.source else {"sdk": []}
        for i in range(3 if args.source else 1):
            for name in (list(results) if i % 2 == 0 else reversed(results)):
                flags = [] if args.sample else ["--warmup", "1", "--repeat", "5"]
                report = run(getattr(args, name), size, "profile", *flags)
                count = report["inputToSubmit"]["count"]
                assert (count >= 2 if args.sample else count == 10), report
                assert report["frameInfo"]["pixelSize"] == list(map(int, size.split("x")))
                results[name].append({k: report[k] for k in (
                    "build", "frameInfo", "work", "inputToSubmit", "submissionInterval", "budgetMs")})
        medians = {key: statistics.median(r["work"]["medianMs"] for r in runs) for key, runs in results.items()}
        if args.json:
            measurements.append({"size": size, "changedPixels": diff["comparison"]["changedPixels"],
                                 "medianWorkMs": medians, "runs": results})
        else:
            print(size, "same pixels, median work (ms)", medians, flush=True)
        # Allow for timer noise on short frames. This guards the SDK overhead, not display FPS.
        if args.source:
            assert medians["sdk"] <= medians["source"] * 1.25 + 0.5, medians

if args.json:
    print(json.dumps({"system": platform.system(), "machine": platform.machine(),
                      "sample": args.sample or "counter", "measurements": measurements}))
