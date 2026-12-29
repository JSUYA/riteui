from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from tizen import find_rootstrap, scaffold


class CoreWaylandTests(unittest.TestCase):
    def test_legacy_templates_are_rejected_before_writing(self):
        with TemporaryDirectory() as directory:
            app = Path(directory)
            for version in ("10.0", "invalid"):
                with self.assertRaisesRegex(ValueError, "11.0 or newer"):
                    scaffold(app, api_version=version)
            self.assertFalse((app / "tizen").exists())

    def test_exact_rootstrap_must_include_core_wayland(self):
        with TemporaryDirectory() as directory:
            sdk = Path(directory)
            root = sdk / "platforms/tizen-11.0/tizen/rootstraps/tizen-11.0-device64.core"
            lib = root / "usr/lib64"
            lib.mkdir(parents=True)
            (lib / "libtizen-core.so.0").touch()
            with self.assertRaisesRegex(ValueError, "Core Wayland"):
                find_rootstrap(sdk, "11.0", "device64")
            (lib / "libtizen-core-wl.so.0").touch()
            self.assertEqual(find_rootstrap(sdk, "11.0", "device64"), root)
            for version in ("10.0", "12.0"):
                with self.assertRaises(ValueError):
                    find_rootstrap(sdk, version, "device64")
