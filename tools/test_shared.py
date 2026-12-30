"""Fast packaging checks. Pass a real export to the CLI for end-to-end verification."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import tarfile
import tempfile
import unittest
from unittest.mock import patch
from zipfile import ZipFile

from check_shared_apps import measure_tpks
import shared


class SharedSDK(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.names = (shared.ENGINE,)
        files = {}
        for name in ("rust/libriteui.rlib", "rust/deps/libdemo.rlib", *("lib/" + n for n in self.names)):
            file = self.root / name
            file.parent.mkdir(exist_ok=True, parents=True)
            file.write_bytes(name.encode())
            files[name] = hashlib.sha256(file.read_bytes()).hexdigest()
        (self.root / "shared.json").write_text(json.dumps(dict(
            format=shared.FORMAT, dev=False, platform="tizen", target="x86_64", compiler="test",
            engine=shared.ENGINE, files=files)))
        self.libs = tuple(self.root / "lib" / name for name in self.names)

    def test_platform_compiler_and_arch_must_all_match(self):
        self.assertEqual(shared.validate(self.root, "tizen", "x86_64", "test"), self.libs)
        for args in [("linux", "x86_64", "test"), ("tizen", "arm", "test"), ("tizen", "x86_64", "new")]:
            with self.assertRaisesRegex(ValueError, "Incompatible"):
                shared.validate(self.root, *args)

    def test_tizen_uses_the_pinned_release_without_an_engine_checkout(self):
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            archive = work / "engine.tar.gz"
            with tarfile.open(archive, "w:gz") as tar:
                tar.add(self.root, ".")
            lock = work / "engine.lock.json"
            lock.write_text(json.dumps(dict(version="0.1.0", revision=5, packages={}, tizen=dict(
                x86_64=hashlib.sha256(archive.read_bytes()).hexdigest()))))
            with (patch("engine.LOCK", lock), patch("engine.cache", return_value=work / "archives"),
                  patch("engine.download", side_effect=lambda path, tag: shutil.copyfile(archive, path)) as get,
                  patch.object(shared, "ROOT", work / "sdk"), patch.dict("os.environ"),
                  patch("shared.subprocess.check_output", return_value="test")):
                for name in ("RITEUI_ENGINE_DIR", "RITEUI_ENGINE_ARCHIVE"):
                    os.environ.pop(name, None)
                for _ in range(2):
                    root, libs = shared.engine(None, "tizen", "x86_64", work / "cache")
                self.assertEqual([lib.read_bytes() for lib in libs], [lib.read_bytes() for lib in self.libs])
                get.assert_called_once()
                self.assertEqual((get.call_args.args[0].name, get.call_args.args[1]),
                                 ("riteui-tizen-x86_64.tar.gz", "engine-v0.1.0-r5"))
                with self.assertRaisesRegex(ValueError, "no Tizen engine for arm"):
                    shared.engine(None, "tizen", "arm", work / "cache")

    def test_prebuilt_engine_selects_its_own_compiler(self):
        path = self.root / "shared.json"
        compiler = "rustc 1.99.0 (abc)\nhost: x86_64-unknown-linux-gnu\nrelease: 1.99.0\n"
        path.write_text(json.dumps(dict(json.loads(path.read_text()), compiler=compiler)))
        with patch("shared.subprocess.check_output", side_effect=[compiler, "rustc 1.101.0"]):
            self.assertEqual(shared.toolchain(self.root), "stable")
            self.assertEqual(shared.toolchain(self.root), "1.99.0")

    def test_corrupt_runtime_and_extra_metadata_are_rejected(self):
        extra = self.root / "rust/deps/libstale.rlib"
        extra.touch()
        with self.assertRaisesRegex(ValueError, "unexpected"):
            shared.validate(self.root, "tizen", "x86_64", "test")
        extra.unlink()
        self.libs[0].write_bytes(b"bad")
        with self.assertRaisesRegex(ValueError, "checksum"):
            shared.validate(self.root, "tizen", "x86_64", "test")

    @patch("check_shared_apps.check_binary")
    def test_count_runtime_once_per_platform_and_once_per_bundled_app(self, check):
        size = sum(lib.stat().st_size for lib in self.libs)
        for mode, copies in [("platform", 1), ("shared", 2)]:
            for name in ("first", "second"):
                with ZipFile(self.root / f"{name}.tpk", "w") as archive:
                    archive.writestr(f"bin/{name}", b"ELF")
                    archive.writestr("res/data", b"asset")
                    if mode == "shared":
                        for lib in self.libs:
                            archive.write(lib, "lib/" + lib.name)
            report = measure_tpks(self.root, mode, self.libs)
            self.assertEqual(report["executables_and_runtime"], 6 + copies * size)
            self.assertEqual(report["unpacked_with_platform"], 16 + copies * size)
        self.assertEqual(check.call_count, 4)
        with self.assertRaisesRegex(ValueError, "Unexpected runtime"):
            measure_tpks(self.root, "platform", self.libs)
        self.libs[0].write_bytes(b"changed")
        with self.assertRaisesRegex(ValueError, "Wrong bundled"):
            measure_tpks(self.root, "shared", self.libs)

    def test_exports_of_the_rust_dylib_are_refused(self):
        path = self.root / "shared.json"
        path.write_text(json.dumps(dict(json.loads(path.read_text()), format=1)))
        with self.assertRaisesRegex(ValueError, "export format 2, not 1"):
            shared.validate(self.root, "tizen", "x86_64", "test")

    def test_reload_and_production_exports_cannot_be_interchanged(self):
        path = self.root / "shared.json"
        info = dict(json.loads(path.read_text()), platform="linux")
        path.write_text(json.dumps(info))
        with self.assertRaisesRegex(ValueError, "--dev"):
            shared.validate(self.root, "linux", "x86_64", "test", dev=True)
        info["dev"] = True
        path.write_text(json.dumps(info))
        self.assertEqual(shared.validate(self.root, "linux", "x86_64", "test", dev=True), self.libs)
        with self.assertRaisesRegex(ValueError, "production"):
            shared.validate(self.root, "linux", "x86_64", "test")

    @patch("shared.subprocess.check_output")
    def test_no_local_fallback_for_platform_and_no_build_paths(self, readelf):
        deps = "".join(f"(NEEDED) Shared library: [{name}]\n" for name in self.names)
        for mode, path in [("platform", ""), ("shared", "$ORIGIN/../lib")]:
            readelf.return_value = deps + (f"(RUNPATH) [{path}]" if path else "")
            self.assertEqual(shared.check_binary("app", mode, self.libs), set(self.names))
            for bad in (deps.replace("libriteui.so.1", "libriteui.so.2"), deps + "(RUNPATH) [/tmp]"):
                readelf.return_value = bad
                with self.assertRaises(ValueError):
                    shared.check_binary("app", mode, self.libs)


if __name__ == "__main__":
    unittest.main()
