"""Compare a source-built and a binary SDK counter with the same size and input."""
import argparse
import json
import statistics
import subprocess
import tempfile
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("source", type=Path)
parser.add_argument("sdk", type=Path)
args = parser.parse_args()
root = Path(__file__).resolve().parents[1]
steps = json.dumps({"steps": [{"press": "add"}, {"release": "add"}, {"wait": 80}]})


def run(app, size, command, *flags):
    out = subprocess.check_output([root / "rite", command, "--app", app, "--size", size, "--steps", "-",
                                   "--json", *flags], input=steps, text=True)
    return json.loads(out)["results"][-1]


with tempfile.TemporaryDirectory() as tmp:
    for size in ("1920x1280", "3840x2560"):
        baseline = Path(tmp) / size
        run(args.source, size, "snapshot", "--output", baseline)
        diff = run(args.sdk, size, "diff", "--baseline", baseline, "--output", Path(tmp) / "actual", "--tolerance", "0")
        assert diff["comparison"]["changedPixels"] == 0, diff["comparison"]
        results = {"source": [], "sdk": []}
        for i in range(3):
            for name in (list(results) if i % 2 == 0 else reversed(results)):
                report = run(getattr(args, name), size, "profile", "--warmup", "1", "--repeat", "5")
                assert report["inputToSubmit"]["count"] == 10
                assert report["frameInfo"]["pixelSize"] == list(map(int, size.split("x")))
                results[name].append(report["work"]["medianMs"])
        medians = {key: statistics.median(values) for key, values in results.items()}
        print(size, "same pixels, median work (ms)", medians, flush=True)
        # Allow for timer noise on short frames. This guards the SDK overhead, not display FPS.
        assert medians["sdk"] <= medians["source"] * 1.25 + 0.5, results
