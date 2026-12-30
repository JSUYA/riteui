from contextlib import redirect_stdout
from io import StringIO
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch
from zipfile import ZipFile

from tizen import PLATFORM_LIBRARIES, build_tpk, check_engine_loader, find_rootstrap, platform_stubs, scaffold, setup_engines


class CoreWaylandTests(unittest.TestCase):
    @patch("tizen.subprocess.check_output")
    def test_codec_dependencies_must_exist_in_target(self, elf):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            engine = root / "libriteui-demo.so"
            lib = root / "usr/lib64"
            lib.mkdir(parents=True)
            for name in ("libz.so.1", "libturbojpeg.so.0"):
                elf.return_value = f"(NEEDED) Shared library: [{name}]".encode()
                with self.assertRaisesRegex(ValueError, name):
                    check_engine_loader(engine, root, "lib64")
                (lib / name).touch()
                check_engine_loader(engine, root, "lib64")

    @patch("tizen.subprocess.check_output")
    def test_packed_engine_requires_target_loader_support(self, elf):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            engine = root / "libriteui-demo.so"
            elf.return_value = b"(RELA)"
            check_engine_loader(engine, root, "lib64")
            elf.return_value = b"(RELR)"
            with self.assertRaisesRegex(ValueError, "GLIBC_ABI_DT_RELR"):
                check_engine_loader(engine, root, "lib64")
            libc = root / "lib64/libc.so.6"
            libc.parent.mkdir()
            libc.touch()
            elf.side_effect = [b"(RELR)", b"GLIBC_2.31", b"(RELR)", b"GLIBC_ABI_DT_RELR"]
            with self.assertRaisesRegex(ValueError, "GLIBC_ABI_DT_RELR"):
                check_engine_loader(engine, root, "lib64")
            check_engine_loader(engine, root, "lib64")
            self.assertEqual(elf.call_args.args[0][-1], libc)

    def test_legacy_templates_are_rejected_before_writing(self):
        with TemporaryDirectory() as directory:
            app = Path(directory)
            for version in ("10.0", "invalid"):
                with self.assertRaisesRegex(ValueError, "11.0 or newer"):
                    scaffold(app, api_version=version)
            self.assertFalse((app / "tizen").exists())

    def test_exact_rootstrap_must_include_tizen_core(self):
        with TemporaryDirectory() as directory:
            sdk = Path(directory)
            root = sdk / "platforms/tizen-11.0/tizen/rootstraps/tizen-11.0-device64.core"
            lib = root / "usr/lib64"
            lib.mkdir(parents=True)
            with self.assertRaisesRegex(ValueError, "Tizen Core"):
                find_rootstrap(sdk, "11.0", "device64")
            (lib / "libtizen-core.so.0").touch()
            self.assertEqual(find_rootstrap(sdk, "11.0", "device64"), root)
            for version in ("10.0", "12.0"):
                with self.assertRaises(ValueError):
                    find_rootstrap(sdk, version, "device64")

    def test_missing_32_bit_rootstrap_uses_the_10_0_files(self):
        with TemporaryDirectory() as directory:
            sdk = Path(directory)
            roots = [sdk / f"platforms/tizen-{v}/tizen/rootstraps/tizen-{v}-device.core" for v in ("10.0", "11.0")]
            for root in roots:
                (root / "usr/lib").mkdir(parents=True)
                (root / "usr/lib/libtizen-core.so.0").touch()
                self.assertEqual(find_rootstrap(sdk, "11.0", "device"), root)
            with self.assertRaises(ValueError):
                find_rootstrap(sdk, "12.0", "device")

    @patch("tizen.subprocess.run")
    def test_only_missing_platform_libraries_are_stubbed(self, run):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            lib = root / "usr/lib64"
            lib.mkdir(parents=True)
            for name in PLATFORM_LIBRARIES:
                (lib / f"lib{name}.so").touch()
            self.assertEqual(platform_stubs(root / "gcc", root, "lib64", root / "stubs"), [])
            run.assert_not_called()
            (lib / "libtizen-core-imf.so").unlink()
            for _ in range(2):
                flags = platform_stubs(root / "gcc", root, "lib64", root / "stubs")
                self.assertIn(f"-Clink-arg=-L{root / 'stubs'}", flags)
                self.assertIn("-Wl,-soname,libtizen-core-imf.so.1", run.call_args.args[0])
            self.assertEqual(run.call_count, 2)
            self.assertEqual((root / "stubs/libtizen-core-imf.so").readlink(), Path("libtizen-core-imf.so.1"))


class SetupTests(unittest.TestCase):
    @patch("tizen.shared.validate")
    @patch("tizen.shared.released")
    def test_setup_downloads_the_requested_engine_and_lists_the_rest(self, released, validate):
        with TemporaryDirectory() as directory, patch("tizen.SDK_ROOT", Path(directory)):
            root = Path(directory)
            released.return_value = root
            (root / "shared.json").write_text('{"compiler": "rustc"}')
            (root / "engine.lock.json").write_text(json.dumps({"tizen": {
                "armv7-unknown-linux-gnueabi": "", "aarch64-unknown-linux-gnu": ""}}))
            with redirect_stdout(StringIO()) as out:
                setup_engines(["arm"])
            self.assertEqual(released.call_args.args[0], "armv7-unknown-linux-gnueabi")
            self.assertEqual(validate.call_args.args[1:], ("tizen", "armv7-unknown-linux-gnueabi", "rustc"))
            self.assertIn("--tizen arm64\n", out.getvalue())


class PackagingTests(unittest.TestCase):
    def test_modes_coexist_and_only_bundled_apps_carry_libraries(self):
        with TemporaryDirectory() as directory:
            app = Path(directory)
            (app / "src").mkdir()
            (app / "Cargo.toml").write_text(
                '[package]\nname="demo"\nversion="1.0.0"\n[dependencies]\nriteui = { path = "../app" }\n'
                'riteui-ink = { path = "../widgetset/ink" }\n')
            (app / "assets").mkdir()
            (app / "assets/example.txt").write_text("resource")
            scaffold(app, arch="x86_64")
            libs = (app / "libriteui-demo.so", app / "libstd-123.so")
            for lib in libs:
                lib.write_bytes(b"library")
            binary = app / "target/x86_64-unknown-linux-gnu/release/demo"
            binary.parent.mkdir(parents=True)
            binary.write_bytes(b"executable")
            with (patch("tizen.find_tizen_sdk", return_value=app),
                  patch("tizen.find_rootstrap", return_value=app),
                  patch("tizen.find_gcc", return_value=app / "gcc"),
                  patch("tizen.platform_stubs", return_value=[]),
                  patch("tizen.find_engine_app", return_value=app / "app"),
                  patch("tizen.shared.engine", return_value=(app, libs)),
                  patch("tizen.shared.toolchain", return_value="1.99.0"),
                  patch("tizen.check_engine_loader") as loader,
                  patch("tizen.shared.check_binary", return_value=set()),
                  patch("tizen.subprocess.run") as run):
                paths = {}
                for mode in ("shared", "platform", "static"):
                    path, _ = build_tpk(app, link_mode=mode, target_dir=app / "target", no_sign=True)
                    paths[mode] = path
                    self.assertEqual("-Cprefer-dynamic" in run.call_args.args[0], mode != "static")
                    self.assertEqual("RITEUI_SHARED_SDK" in run.call_args.kwargs["env"], mode != "static")
                    self.assertEqual(run.call_args.args[0][1], "+stable" if mode == "static" else "+1.99.0")
                    if mode != "static":
                        cmd = run.call_args.args[0]
                        self.assertEqual(Path(cmd[cmd.index("--manifest-path") + 1]), app / "Cargo.toml")
                        self.assertEqual(cmd[cmd.index("--features") + 1], "riteui/gles")
                    else:
                        # Tizen 11 refuses dlopen, so a static app must link the platform itself.
                        cmd = run.call_args.args[0]
                        self.assertEqual(cmd[cmd.index("--features") + 1], "riteui/gles,riteui/tizen-linked")
                        self.assertTrue(any("--no-as-needed,-ltizen-core-wl," in str(arg) for arg in cmd))
                self.assertEqual(loader.call_count, 2)
            self.assertEqual(len(set(paths.values())), 3)
            for mode, path in paths.items():
                with ZipFile(path) as package:
                    self.assertEqual(package.read("bin/demo"), b"executable")
                    self.assertEqual(package.read("res/assets/example.txt"), b"resource")
                    self.assertEqual({name for name in package.namelist() if name.startswith("lib/")},
                                     {f"lib/{lib.name}" for lib in libs} if mode == "shared" else set())
