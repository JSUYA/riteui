"""Check single-window work and peak RSS with the same profile.json on both revisions."""
import argparse
import json
import os
from pathlib import Path
import statistics
import sys
import tempfile

SAMPLES = Path(__file__).resolve().parents[1]


def profile(app, sample):
    rite = SAMPLES.parent / "rite"
    cmd = [rite, "profile", "--app", app, "--size", "1920x1280", "--steps",
           SAMPLES / sample / "profile.json", "--warmup", "1", "--repeat", "4", "--json"]
    # wait4 includes the terminated app and keeps each run's peak independent.
    with tempfile.TemporaryFile() as out:
        pid = os.posix_spawn(rite, cmd, os.environ, file_actions=[(os.POSIX_SPAWN_DUP2, out.fileno(), 1)])
        _, status, usage = os.wait4(pid, 0)
        if status:
            raise SystemExit(f"{app} failed with {os.waitstatus_to_exitcode(status)}")
        out.seek(0)
        report = json.load(out)["results"][-1]
    if report["truncated"] or report["build"] != "release" or report["frameInfo"]["pixelSize"] != [1920, 1280]:
        raise SystemExit(f"Incomplete or incompatible profile for {app}")
    rss = usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024)
    return dict(medianMs=report["work"]["medianMs"], p95Ms=report["work"]["p95Ms"], peakBytes=rss)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sample", choices=["iot-home", "open-cinema"])
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    args = parser.parse_args()
    runs = {"before": [], "after": []}
    for i in range(3):
        for name in (reversed(runs) if i % 2 else runs):
            runs[name].append(profile(getattr(args, name), args.sample))
    medians = {k: {field: statistics.median(run[field] for run in rows) for field in rows[0]}
               for k, rows in runs.items()}
    before, after = medians.values()
    change = {key: (after[key] / value - 1) * 100 for key, value in before.items()}
    print(json.dumps(dict(sample=args.sample, runs=runs, medians=medians, percent=change), indent=2))
    if max(change.values()) > 2 or after["p95Ms"] > 16.67:
        raise SystemExit("Regression above 2% or p95 above the 60 Hz work budget")
