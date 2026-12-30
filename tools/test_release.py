"""No network or credentials are needed for release failure and promotion tests."""
import json
from pathlib import Path
import shutil
import tempfile
import tomllib
import unittest
from unittest.mock import patch

import release_engine as release
from assemble import ROOT, sha


class Release(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.lock = self.root / "engine.lock.json"
        self.out = self.root / "release"
        self.src = self.root / "candidate"
        target = "aarch64-apple-darwin"
        compiler = tomllib.loads((ROOT / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
        self.lock.write_text(json.dumps({"version": "0.1.0", "revision": 1, "packages": {target: {}}}))
        ctx = patch.object(release, "LOCK", self.lock)
        ctx.start()
        self.addCleanup(ctx.stop)
        files = {}
        for name in ["bin/riteui-mcp", "rust/libriteui.rlib", "rust/rustc.txt"]:
            file = self.src / name
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(f"host: {target}\nrelease: {compiler}\n" if name.endswith(".txt") else name)
            files[name] = sha(file)
        self.manifest = {"version": "0.1.0", "protocol": "2025-06-18", "commit": "a" * 40,
                         "catalog": sha(ROOT / "app/agent-catalog.json"), "target": target, "files": files}
        (self.src / "manifest.json").write_text(json.dumps(self.manifest))

    def test_preview_requires_private_repo_and_exact_remote_assets(self):
        prepared = release.prepare([self.src], self.out)
        with patch("subprocess.check_output", return_value="false") as git:
            with self.assertRaisesRegex(ValueError, "private"):
                release.publish(self.out)
            git.assert_called_once()
        with patch("subprocess.check_output", return_value="true") as git:
            with self.assertRaisesRegex(ValueError, "Remote assets"):
                release.publish(self.out)
            self.assertNotIn("edit", str(git.call_args_list))
            self.assertEqual(json.loads(self.lock.read_text())["revision"], 1)

        def remote(cmd, **kwargs):
            if "download" in cmd:
                for file in self.out.glob("*.tar.gz"):
                    shutil.copy(file, cmd[-1])
            return "true"
        with patch("subprocess.check_output", side_effect=remote):
            release.publish(self.out)
            self.assertEqual(json.loads(self.lock.read_text()), prepared)
            with self.assertRaisesRegex(ValueError, "Stale"):
                release.publish(self.out)

    def test_no_modified_artifact_is_uploaded(self):
        release.prepare([self.src], self.out)
        next(self.out.glob("riteui-mcp-*.tar.gz")).write_bytes(b"changed")
        with patch("subprocess.check_output") as git, self.assertRaisesRegex(ValueError, "Archive changed"):
            release.publish(self.out)
        git.assert_not_called()

    def test_missing_or_incomplete_linux_evidence_blocks_release(self):
        with self.assertRaisesRegex(ValueError, "REA"):
            release.check_linux(self.src, self.manifest, None)
        report = self.root / "inventory.json"
        report.write_text('{"errors":["failed"],"elfs":[]}')
        with self.assertRaisesRegex(ValueError, "REA"):
            release.check_linux(self.src, self.manifest, report)

    def test_linux_requires_audited_mcp_executable(self):
        self.manifest["target"] = "x86_64-unknown-linux-gnu"
        report = self.root / "inventory.json"
        items = []
        for name in ("rust/deps/macro.so", "bin/riteui-mcp"):
            path = self.src / name
            path.parent.mkdir(exist_ok=True)
            path.write_bytes(b"\x7fELF" + name.encode())
            self.manifest["files"][name] = sha(path)
            items.append({"sha256": sha(path), "legacy_dali": False, "machine": 62, "needed": []})
            report.write_text(json.dumps({"errors": [], "elfs": items}))
            if name != "bin/riteui-mcp":
                with self.assertRaisesRegex(ValueError, "REA"):
                    release.check_linux(self.src, self.manifest, report)
        release.check_linux(self.src, self.manifest, report)
        for change in ({"sha256": "0" * 64}, {"machine": 183}, {"legacy_dali": True},
                       {"needed": ["libriteui.so.1"]}):
            report.write_text(json.dumps({"errors": [], "elfs": [items[0], dict(items[1], **change)]}))
            with self.assertRaisesRegex(ValueError, "REA"):
                release.check_linux(self.src, self.manifest, report)
        engine = self.src / "bin/libriteui.so.1"
        engine.write_bytes(b"\x7fELF engine")
        self.manifest["files"]["bin/libriteui.so.1"] = sha(engine)
        items[1]["needed"] = ["libriteui.so.1"]
        items.append({"sha256": sha(engine), "legacy_dali": False, "machine": 62, "needed": []})
        report.write_text(json.dumps({"errors": [], "elfs": items}))
        release.check_linux(self.src, self.manifest, report)

    def test_mixed_revisions_are_rejected(self):
        second = self.root / "second"
        shutil.copytree(self.src, second)
        (second / "manifest.json").write_text(json.dumps(dict(self.manifest, commit="b" * 40)))
        with self.assertRaisesRegex(ValueError, "same engine commit"):
            release.prepare([self.src, second], self.out)


if __name__ == "__main__":
    unittest.main()
