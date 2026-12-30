"""Exercise the offline installer at the same trust boundary as a network download."""
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

from engine import ROOT, cache, clean_cache, host, install, pack_files, package, sha


class Engine(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = root = Path(temp.name)
        (root / "app").mkdir()
        (root / "app/Cargo.toml").write_text('[package]\nversion="0.1.0"')
        src = root / "build"
        files = {}
        for name in ["bin/riteui-mcp", "bin/libriteui.so.1", "rust/libriteui.rlib", "rust/rustc.txt"]:
            file = src / name
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(name)
            files[name] = sha(file)
        (src / "manifest.json").write_text(json.dumps({
            "target": host(), "version": "0.1.0", "protocol": "2025-06-18",
            "catalog": sha(ROOT / "app/agent-catalog.json"), "files": files}))
        self.lock = {"version": "0.1.0", "revision": 1, "packages": package(src, root)}
        self.pin = self.lock["packages"][host()]
        self.save()
        self.archive, = root.glob("*.tar.gz")
        ctx = patch.dict(os.environ, RITEUI_ENGINE_ARCHIVE=str(self.archive), XDG_CACHE_HOME=str(root / "cache"))
        ctx.start()
        self.addCleanup(ctx.stop)

    def save(self):
        (self.root / "engine.lock.json").write_text(json.dumps(self.lock))

    def test_first_install_and_reuse(self):
        self.assertEqual(install(self.root), ("engine-v0.1.0-r1", host()))
        self.archive.unlink()
        binary = self.root / "engine/bin/riteui-mcp"
        binary.rename(self.root / "copy")
        binary.symlink_to(self.root / "copy")
        with self.assertRaisesRegex(ValueError, "checksum"):
            install(self.root, quick=True)
        binary.unlink()
        (self.root / "copy").rename(binary)
        install(self.root)
        (self.root / "engine/bin/riteui-mcp").write_text("changed")
        with self.assertRaisesRegex(ValueError, "checksum"):
            install(self.root, quick=True)
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            install(self.root)

    def test_host_pin_keeps_its_tag_and_catalog(self):
        from assemble import api_dir, compatible
        from engine import release, selection
        from environment import versions

        shutil.copyfile(ROOT / "rust-toolchain.toml", self.root / "rust-toolchain.toml")
        current = self.root / "app"
        prior = current / "r1"
        prior.mkdir()
        (prior / "agent-catalog.json").write_text("old")
        (current / "agent-catalog.json").write_text("new")
        self.lock.update(revision=2, commit="b" * 40)
        self.pin.update(revision=1, commit="a" * 40, ai={})
        self.save()
        with patch("assemble.ROOT", self.root), patch("environment.ROOT", self.root):
            self.assertEqual(release(self.lock), "engine-v0.1.0-r2")
            for ai in (True, False):
                self.assertEqual(selection(self.root, ai)[1], "engine-v0.1.0-r1")
            self.assertEqual(versions()["pinned"], "engine-v0.1.0-r1")
            self.assertEqual(api_dir(host()), prior)
            manifest = dict(target=host(), protocol="2025-06-18", commit=self.pin["commit"],
                            catalog=sha(prior / "agent-catalog.json"))
            compatible(manifest)
            manifest["commit"] = self.lock["commit"]
            with self.assertRaisesRegex(ValueError, "schema"):
                compatible(manifest)
            compatible(dict(manifest, catalog=sha(current / "agent-catalog.json")))
            self.pin["revision"] = True
            self.save()
            with self.assertRaisesRegex(ValueError, "revision"):
                selection(self.root)

    def test_bad_pin_does_not_replace_previous_version(self):
        install(self.root)
        self.pin.update(archive="a" * 64, manifest="b" * 64)
        self.save()
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            install(self.root)
        self.assertEqual((self.root / "engine/bin/riteui-mcp").read_text(), "bin/riteui-mcp")

    def test_legacy_abi_upgrade_and_rollback(self):
        from environment import versions

        shutil.copyfile(ROOT / "rust-toolchain.toml", self.root / "rust-toolchain.toml")
        src = self.root / "build"
        meta = src / "manifest.json"
        manifest = json.loads(meta.read_text())
        for name in ("include/riteui.h", "lib/libriteui.so", "lib/libriteui.so.1"):
            file = src / name
            file.parent.mkdir(exist_ok=True)
            file.write_text(name)
            manifest["files"][name] = sha(file)
        meta.write_text(json.dumps(manifest))
        with self.assertRaisesRegex(ValueError, "Unexpected file"):
            package(src, self.root / "next")
        for abi in (2, None, True):
            meta.write_text(json.dumps(dict(manifest, abi=abi)))
            with self.assertRaisesRegex(ValueError, "Incompatible"):
                package(src, self.root / "next")
        meta.write_text(json.dumps(dict(manifest, abi=1)))
        with self.assertRaisesRegex(ValueError, "Cannot republish"):
            package(src, self.root / "next")
        archive = self.root / "legacy.tar.gz"
        pin = pack_files(src, archive, manifest["files"], meta)
        current = dict(self.lock, revision=3)
        legacy = dict(self.lock, revision=2, packages={host(): pin})
        for lock, source in ((legacy, archive), (current, self.archive), (legacy, archive)):
            self.lock = lock
            self.save()
            with patch.dict(os.environ, RITEUI_ENGINE_ARCHIVE=str(source)), patch("environment.ROOT", self.root):
                install(self.root)
                install(self.root, quick=True)
                self.assertEqual((self.root / "engine/lib").exists(), lock == legacy)
                self.assertEqual("abi" in versions(), lock == legacy)
        backup, = self.root.glob(".engine-backup-*")
        self.assertEqual(sha(backup / "manifest.json"), pin["manifest"])
        self.assertEqual(sha(backup / "lib/libriteui.so"), manifest["files"]["lib/libriteui.so"])

    def test_upgrade_after_catalog_change_and_rollback(self):
        install(self.root)
        catalog = self.root / "app/agent-catalog.json"
        catalog.write_text('{"components":["NewWidget"]}')
        path = self.root / "build/manifest.json"
        changed = {**json.loads(path.read_text()), "catalog": sha(catalog)}
        path.write_text(json.dumps(changed))
        first = self.lock
        with patch("assemble.ROOT", self.root):
            self.lock = dict(first, revision=2, packages=package(path.parent, self.root / "next"))
            self.save()
            with patch.dict(os.environ, RITEUI_ENGINE_ARCHIVE=str(next((self.root / "next").glob("*.gz")))):
                self.assertEqual(install(self.root)[0], "engine-v0.1.0-r2")
                self.assertEqual(json.loads((self.root / "engine/manifest.json").read_text()), changed)
        self.lock = first
        self.save()
        self.assertEqual(install(self.root)[0], "engine-v0.1.0-r1")

    def test_repair_preserves_unknown_files_and_never_follows_links(self):
        install(self.root)
        engine = self.root / "engine"
        (engine / "notes").write_text("mine")
        (engine / "manifest.json").unlink()
        with self.assertRaises((ValueError, OSError)):
            install(self.root)
        original = self.archive.read_bytes()
        self.archive.write_bytes(b"broken")
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            install(self.root, repair=True)
        self.assertEqual((engine / "notes").read_text(), "mine")
        self.archive.write_bytes(original)
        install(self.root, repair=True)
        self.assertEqual(next(self.root.glob(".engine-backup-*/notes")).read_text(), "mine")
        self.assertFalse((engine / "notes").exists())
        engine.rename(self.root / "other")
        engine.symlink_to("other")
        with self.assertRaisesRegex(ValueError, "linked"):
            install(self.root, repair=True)

    def test_interrupted_swap_restores_previous_directory(self):
        install(self.root)
        original = Path.rename
        def interrupt(path, dest):
            if dest == self.root / "engine" and path.name == "engine":
                raise KeyboardInterrupt()
            return original(path, dest)
        with patch.object(Path, "rename", interrupt), self.assertRaises(KeyboardInterrupt):
            install(self.root, repair=True)
        self.assertEqual(sha(self.root / "engine/manifest.json"), self.pin["manifest"])

    def test_archive_paths_are_confined(self):
        with tarfile.open(self.archive, "w:gz") as tar:
            tar.addfile(tarfile.TarInfo("engine/../../outside"), io.BytesIO())
        self.pin["archive"] = sha(self.archive)
        self.save()
        with self.assertRaisesRegex(ValueError, "Unsafe"):
            install(self.root)
        self.assertFalse((self.root / "outside").exists())

    def test_cache_shared_offline_and_checked_before_reuse(self):
        del os.environ["RITEUI_ENGINE_ARCHIVE"]
        os.environ.pop("CARGO_NET_OFFLINE", None)
        with patch("engine.urlopen", return_value=io.BytesIO(self.archive.read_bytes())) as request:
            install(self.root)
            request.assert_called_once_with(
                f"https://github.com/riteui/riteui/releases/download/engine-v0.1.0-r1/{self.archive.name}",
                timeout=90)
        other = self.root / "clone"
        shutil.copytree(self.root / "app", other / "app")
        shutil.copyfile(self.root / "engine.lock.json", other / "engine.lock.json")
        os.environ["CARGO_NET_OFFLINE"] = "true"
        install(other)
        only, = cache().glob("*.tar.gz")
        only.write_bytes(b"damaged")
        with self.assertRaisesRegex(ValueError, "Offline"):
            install(other, repair=True)
        (cache() / "unrelated.tar.gz").touch()
        self.assertEqual(clean_cache(), 1)
        self.assertTrue((cache() / "unrelated.tar.gz").exists())
        install(other)

    def test_ai_profile_and_diagnostics_without_cargo(self):
        tool = self.root / "tools"
        tool.mkdir()
        for name in ("assemble.py", "environment.py", "engine.py"):
            shutil.copyfile(ROOT / "tools" / name, tool / name)
        for name in ("rite", "app/agent-catalog.json", "rust-toolchain.toml"):
            shutil.copyfile(ROOT / name, self.root / name)
        self.lock.update(packages=package(self.root / "build", self.root / "next", include_ai=True))
        self.save()
        os.environ.update(PATH="", RITEUI_ENGINE_ARCHIVE=str(next((self.root / "next").glob("riteui-mcp-*"))))
        def run(*args):
            return subprocess.run([sys.executable, "rite", *args], cwd=self.root, capture_output=True, text=True)
        missing = run("doctor", "--json")
        self.assertEqual(missing.returncode, 1)
        self.assertIn("./rite setup", missing.stdout)
        self.assertFalse((self.root / "engine").exists())
        self.assertEqual(run("setup", "--only", "ai").returncode, 0)
        self.assertFalse((self.root / ".engine-ai/rust").exists())
        info = json.loads(run("version", "--json").stdout)
        self.assertEqual(info["mode"], "ai")
        self.assertNotIn("abi", info)
        # The fixture host is deliberately not executable. MCP must fail without probing Rust.
        report = json.loads(run("doctor", "--json").stdout)
        self.assertFalse(report["ok"])
        self.assertEqual([r["name"] for r in report["checks"] if not r["ok"]], ["mcp"])
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            install(self.root)

    def test_upgrade_never_merges_local_changes(self):
        from environment import upgrade
        with patch.dict(os.environ, CARGO_NET_OFFLINE="false"), patch(
                "environment.subprocess.check_output", side_effect=["main", " M rite"]) as git:
            with self.assertRaisesRegex(ValueError, "clean"):
                upgrade()
            self.assertEqual(git.call_count, 2)

    def test_unknown_target_or_mismatched_sdk(self):
        self.lock.update(packages={})
        self.save()
        with self.assertRaisesRegex(ValueError, "no verified build"):
            install(self.root)
        self.lock.update(version="9.0.0")
        self.save()
        with self.assertRaisesRegex(ValueError, "versions differ"):
            install(self.root)


if __name__ == "__main__":
    unittest.main()
