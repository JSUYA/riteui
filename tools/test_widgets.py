"""Registry and project creation do not need an engine installation."""
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib
import unittest

from shared import selected_features
from widgets import ROOT, registry


def cli(*args, ok=True):
    result = subprocess.run([ROOT / "rite", *args], capture_output=True, text=True,
                            env=dict(os.environ, CARGO_NET_OFFLINE="true"), timeout=30)
    assert (result.returncode == 0) == ok, (args, result.stdout, result.stderr)
    return result.stdout


class WidgetSets(unittest.TestCase):
    def test_registry_covers_documented_components(self):
        sets = registry()
        self.assertEqual(json.loads(cli("widgets", "list", "--json")), list(sets.values()))
        self.assertEqual(json.loads(cli("widgets", "search", "inkbadge", "--json")), [sets["ink"]])
        page = (ROOT / "app/llms.txt").read_text().split("## Components\n")[1].split("### Every component")[0]
        documented = set(re.findall(r"^### (\w+)", page, re.M))
        self.assertTrue(documented)
        default = set().union(*sets["default"]["components"].values())
        ink = set().union(*sets["ink"]["components"].values())
        self.assertLessEqual(documented, default)
        self.assertEqual(ink, default | {"InkBadge"})

    def test_starter_selects_one_local_set(self):
        with tempfile.TemporaryDirectory() as tmp:
            app = Path(tmp) / "counter"
            cli("new", app, "--widget-set", "missing", ok=False)
            self.assertFalse(app.exists())
            cli("new", app, "--widget-set", "ink")
            manifest = app / "Cargo.toml"
            data = tomllib.loads(manifest.read_text())
            self.assertEqual(data["features"]["agent"], ["riteui/agent", "widgets/agent"])
            deps = data["dependencies"]
            self.assertFalse(deps["riteui"]["default-features"])
            self.assertEqual((app / deps["widgets"]["path"]).resolve(), ROOT / "widgetset/ink")
            self.assertEqual(deps["widgets"]["package"], "riteui-ink")
            self.assertIn("widgets::widget_set()", (app / "src/main.rs").read_text())
            starter = (app / "src/main.rs").read_text()
            self.assertIn("ui.app(Screen(", starter)
            self.assertIn("set.try_catalog()?", starter)
            target = "x86_64-unknown-linux-gnu"
            self.assertEqual(selected_features(manifest, target, []), {"accessibility"})
            self.assertEqual(selected_features(manifest, target, ["--features", "agent"]),
                             {"accessibility", "agent"})

    def test_components_select_renderer_capabilities(self):
        for name in ("default", "ink"):
            with self.subTest(widget_set=name):
                self.check_components(name)

    def check_components(self, name):
        with tempfile.TemporaryDirectory() as tmp:
            app = Path(tmp) / "reader"
            cli("new", app, "--widget-set", name)
            manifest = app / "Cargo.toml"
            manifest.write_text(manifest.read_text().replace(
                'widgets = { package', 'widgets = { default-features = false, package'))
            for key, expected in [("button", set()), ("markdown", {"markdown", "lottie"}),
                                  ("lottie", {"lottie"}), ("choices", {"lottie"}), ("chart", {"chart"}),
                                  ("webview", {"webview"}), ("media", {"webview"})]:
                with self.subTest(key=key):
                    actual = selected_features(manifest, "x86_64-unknown-linux-gnu",
                                               ["--features", "widgets/" + key])
                    self.assertEqual(actual, {"accessibility"} | expected)

    def test_add_validates_before_changing_dependencies(self):
        with tempfile.TemporaryDirectory() as tmp:
            app = Path(tmp) / "counter"
            cli("new", app, "--widget-set", "default")
            manifest = app / "Cargo.toml"
            original = manifest.read_bytes()
            cli("widgets", "add", "default", "--app", app, ok=False)
            cli("widgets", "add", "ink", "--app", app, "--components", "unknown", ok=False)
            self.assertEqual(manifest.read_bytes(), original)
            hint = cli("widgets", "add", "ink", "--app", app, "--components", "button,badge", "--agent")
            self.assertIn("riteui_ink::widget_set().try_catalog()?", hint)
            self.assertIn("ui.app(root)", hint)
            ink = tomllib.loads(manifest.read_text())["dependencies"]["riteui-ink"]
            self.assertFalse(ink["default-features"])
            self.assertEqual(set(ink["features"]), {"agent", "button", "badge"})
            self.assertEqual((app / ink["path"]).resolve(), ROOT / "widgetset/ink")


if __name__ == "__main__":
    unittest.main()
