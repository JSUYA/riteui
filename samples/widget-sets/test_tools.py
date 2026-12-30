"""Check the widget set selected when building the sample."""
import json
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
RITE = HERE.parents[1] / "rite"


def run(app, command, *args, ok=True):
    result = subprocess.run(
        [RITE, command, "--app", app, "--json", *args],
        text=True, capture_output=True, timeout=30,
    )
    report = json.loads(result.stdout)
    assert (result.returncode == 0) == report["ok"] == ok, (result.stderr, report)
    return report["results"]


def verify_engine(app, feature):
    engine, = (app.parent.parent / "lib").glob("libriteui-*.so")
    symbols = subprocess.check_output(["nm", "-D", "-C", "--defined-only", engine], text=True)
    assert "riteui::agent::" in symbols
    full = feature != "ink-controls"
    for module in ("chart", "markdown", "markdown_view", "pulldown_cmark", "web_view"):
        assert (module + "::" in symbols) == full, (engine, module, full)
    print(engine.name, engine.stat().st_size, "bytes, optional engine modules verified")


def verify_tiles(tree, name, feature):
    registry = json.loads(subprocess.check_output([RITE, "widgets", "list", "--json"]))
    groups = next(item["components"] for item in registry if item["name"] == name)
    expected = {widget for group, widgets in groups.items() for widget in widgets
                if feature != "ink-controls" or group in {"base", "button", "switch", "progress"}}
    assert tree["next"] is None
    width, height = tree["logicalSize"]
    tiles = {}
    for node in tree["nodes"]:
        if not node.get("id", "").startswith("tile-"):
            continue
        widget = node["id"].removeprefix("tile-")
        assert widget not in tiles
        x, y, w, h = node["bounds"]
        assert 0 <= x < x + w <= width and 0 <= y < y + h <= height, node
        assert any(child["parent"] == node["node"] and child.get("name") == widget
                   for child in tree["nodes"]), widget
        for other, (a, b, c, d) in tiles.items():
            assert x + w <= a or a + c <= x or y + h <= b or b + d <= y, (widget, other)
        tiles[widget] = node["bounds"]
    assert tiles.keys() == expected, tiles.keys() ^ expected
    print(feature, len(tiles), "widgets in one frame")


def verify(app, feature):
    name = "default" if feature == "standard" else "ink"
    catalog, = run(app, "catalog", "--schema")
    schema = catalog["schema"]
    assert catalog["widgetSet"] == name == schema["x-riteui-widget-set"]
    changes = {}
    if name == "ink":
        changes = dict.fromkeys(["Button", "Switch", "ProgressIndicator"], "styled")
    if feature == "ink":
        changes.update(dict.fromkeys(["IconButton", "Checkbox", "RadioGroup", "Dialog"], "styled"))
        changes["InkBadge"] = "added"
    assert catalog["changes"] == schema["x-riteui-changes"] == changes
    entries = {c["properties"]["component"]["const"]: c for c in schema["items"]["oneOf"]}
    assert entries.keys() == set(catalog["components"])
    assert "on_click" in entries["Button"]["required"]
    assert (b"InkBadge" in app.read_bytes()) == (feature == "ink")
    if feature == "ink":
        assert "text" in entries["InkBadge"]["required"]
    else:
        rejected, = run(app, "check", "--messages", HERE / "src/badge.json", ok=False)
        assert "InkBadge" in str(rejected["issues"])
    if feature == "ink-controls":
        assert set(entries) == {"Column", "Row", "Text"} | set(changes)
    else:
        assert len(entries.keys() - {"InkBadge"}) == 20 and "Chart" in entries
        assert ("InkBadge" in entries) == (feature == "ink")
    tree, = run(app, "tree", "--render", "--depth", "5", "--limit", "200")
    verify_tiles(tree, name, feature)
    results = run(app, "check", "--steps", HERE / "steps.json", "--render")
    assert results[1]["expectations"] == 5
    if feature != "ink-controls":
        results = run(app, "check", "--steps", HERE / "gallery-steps.json", "--render")
        assert results[1]["expectations"] == 6
    print(feature, "catalog, resources and interaction passed")


if __name__ == "__main__":
    from argparse import ArgumentParser

    parser = ArgumentParser()
    parser.add_argument("app", type=Path)
    parser.add_argument("--single", default="standard", choices=["standard", "ink", "ink-controls"])
    parser.add_argument("--check-engine", action="store_true",
                        help="check the module selection in a Linux shared build from source")
    args = parser.parse_args()
    if args.check_engine:
        verify_engine(args.app.resolve(), args.single)
    verify(args.app.resolve(), args.single)
