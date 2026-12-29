"""Exercise both widget sets with the same SDK CLI, app binary and inputs."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
RITE = HERE.parents[1] / "rite"


def run(app, name, command, *args, ok=True):
    result = subprocess.run(
        [RITE, command, "--app", app, "--json", *args],
        env=dict(os.environ, RITEUI_WIDGET_SET=name), text=True, capture_output=True, timeout=30,
    )
    report = json.loads(result.stdout)
    assert (result.returncode == 0) == report["ok"] == ok, (result.stderr, report)
    return report["results"]


def verify(app):
    default, = run(app, "default", "catalog")
    assert default["widgetSet"] == "default" and default["changes"] == {}
    assert "schema" not in default and "InkBadge" not in default["components"]
    ink, = run(app, "ink", "catalog", "--schema")
    assert ink["widgetSet"] == "ink"
    assert ink["changes"] == {"Button": "styled", "Switch": "styled",
                              "ProgressIndicator": "styled", "InkBadge": "added"}
    assert set(ink["components"]) == set(default["components"]) | {"InkBadge"}
    schema = ink["schema"]
    assert schema["x-riteui-widget-set"] == "ink" and schema["x-riteui-changes"] == ink["changes"]
    entries = {c["properties"]["component"]["const"]: c for c in schema["items"]["oneOf"]}
    assert set(entries) == set(ink["components"]) and "text" in entries["InkBadge"]["required"]
    assert "on_click" in entries["Button"]["required"]
    rejected, = run(app, "default", "check", "--messages", HERE / "src/badge.json", ok=False)
    assert "InkBadge" in str(rejected["issues"])
    with tempfile.TemporaryDirectory() as tmp:
        for name in ("default", "ink"):
            results = run(app, name, "check", "--steps", HERE / "steps.json", "--render")
            assert results[1]["expectations"] == 5
            for control in ("save", "reminder", "progress"):
                image = Path(tmp) / f"{name}-{control}.png"
                run(app, name, "screenshot", "--id", control, "--output", image)
                if name == "ink":
                    assert image.read_bytes() != (Path(tmp) / f"default-{control}.png").read_bytes(), control
    print("Default and Ink catalogs, contracts, interaction and three rendered controls passed")


if __name__ == "__main__":
    verify(Path(sys.argv[1]).resolve())
