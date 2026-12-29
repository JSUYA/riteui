#!/usr/bin/env python3
"""Edits an application while tools/dev.py runs it, and asks it over MCP what the user sees.

    python3 tools/test_dev.py            # needs no screen
    RITEUI_TEST_DEV_ENGINE=/path/to/linux-dev-sdk python3 tools/test_dev.py
"""
import importlib.util, json, os, select, signal, subprocess, tempfile, termios, time, unittest
from pathlib import Path
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
DEV = [HERE.parent / "rite", "dev"]
if engine := os.environ.get("RITEUI_TEST_DEV_ENGINE"):
    DEV.extend(["--link", "shared", "--engine", Path(engine).resolve()])
spec = importlib.util.spec_from_file_location("dev", HERE / "dev.py")
dev = importlib.util.module_from_spec(spec)
spec.loader.exec_module(dev)

MANIFEST = f"""
[package]
name = "notes"
version = "0.1.0"
edition = "2024"

[workspace]

[dependencies]
riteui = {{ path = "{HERE.parent}/app", features = ["agent"] }}
serde_json = "1"
"""
LIB = """
//! Another crate of the package.
#[derive(Clone, PartialEq)]
pub struct Note {
    pub text: String,
}

pub fn title() -> &'static str {
    "Notes"
}
"""
ROW = """
use notes::Note;
use riteui::prelude::*;

#[derive(PartialEq)]
pub struct Row {
    pub note: Note,
}

impl Component for Row {
    fn view(&self, cx: &Context) -> impl View {
        let stars = cx.state(|| 0);
        let id = format!("star-{}", self.note.text);
        ui!(Button { text: format!("{} {}", self.note.text, stars.get()), on_click: move || stars.update(|n| *n += 1), id })
    }
}
"""
MAIN = """
//! An application with a crate of its own, a module, a file and a package from elsewhere.
use notes::Note;
use riteui::{agent::AgentUi, prelude::*};

mod row;

#[derive(PartialEq)]
struct Notes(State<u32>);

impl Component for Notes {
    fn view(&self, cx: &Context) -> impl View {
        let opened = self.0;
        let notes = cx.state(Vec::<Note>::new);
        let add = move || notes.update(|all| {
            let text = format!("n{}", all.len());
            all.push(Note { text })
        });
        let json = serde_json::json!({"file": include_str!("../words.txt").trim()});
        ui!(Column {
            padding: 16,
            spacing: 8,
            children: [
                Text { text: notes::title(), id: "title" },
                Text { text: json.to_string(), id: "json" },
                Text { text: opened, id: "opened" },
                Button { text: "Add", on_click: add, id: "add" },
                Button { text: "Open", on_click: move || opened.update(|n| *n += 1), id: "open" },
                for note in notes.read().iter() {
                    row::Row { note: note.clone() }
                },
            ],
        })
    }
}

fn main() {
    let (opened, ui) = (State::new(0), AgentUi::new(|_| ()));
    let app = ui!(App { root: Notes(opened), title: "Notes", size: (400, 600),
                         icon: include_bytes!("../icon.png") });
    if std::env::args().any(|a| a == "--window") {
        app.agent(Some(ui)).run().unwrap()
    } else {
        app.headless().serve(Some(ui))
    }
}
"""


class Running:
    """The application under tools/dev.py, spoken to as an agent does."""

    def __init__(self, directory, *arguments):
        self.dir = directory
        call = [*DEV, "--bin", "notes", "--", *arguments]
        self.process = subprocess.Popen(call, cwd=directory, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
                                        start_new_session=True)

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.process.stdin.close()
        self.process.stdout.close()
        self.process.terminate()
        self.process.wait(timeout=10)
        try:
            os.killpg(self.process.pid, 0)
        except ProcessLookupError:
            return
        raise AssertionError("rite dev left the app running")

    def tool(self, name, **arguments):
        message = {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}}
        print(json.dumps(message), file=self.process.stdin, flush=True)
        # The script waits for an edit when the application cannot start, so nothing would ever come.
        assert select.select([self.process.stdout], [], [], 120)[0], "the application does not answer"
        line = self.process.stdout.readline()
        assert line, "the application ended"
        result = json.loads(line)["result"]
        return result["content"][0]["text"], result["isError"]

    def click(self, *ids):
        text, failed = self.tool("act", steps=[{"click": i} for i in ids])
        assert not failed, text

    def edit(self, file, old, new):
        path = self.dir / file
        text = path.read_text()
        assert old in text, old
        path.write_text(text.replace(old, new))

    def reload(self):
        return self.tool("reload")

    def screen(self):
        return self.tool("observe")[0].replace(" [focused]", "")


class Reload(unittest.TestCase):
    maxDiff = None

    def package(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        root = Path(directory.name).resolve()
        (root / "src").mkdir()
        for name, text in [("Cargo.toml", MANIFEST), ("src/lib.rs", LIB), ("src/row.rs", ROW), ("src/main.rs", MAIN),
                           ("words.txt", "one\n")]:
            (root / name).write_text(text)
        (root / "rust-toolchain.toml").write_bytes((HERE.parent / "rust-toolchain.toml").read_bytes())
        (root / "icon.png").write_bytes((HERE.parent / "brand/icons/round-32.png").read_bytes())
        os.environ.setdefault("CARGO_TARGET_DIR", str(HERE.parent / "target"))
        return root

    def check_edits(self, *arguments):
        with Running(self.package(), *arguments) as app:
            app.click("add", "add", "star-n0", "open")
            before = app.screen()
            self.assertIn('Button "n0 1" #star-n0', before)
            self.assertEqual(app.reload(), ("this is already the newest code\nno mistakes found", False))

            kept = ("reloaded; the state is kept\nno mistakes found", False)
            with self.subTest("a text"):
                app.edit("src/main.rs", 'text: "Open"', 'text: "Open it"')
                self.assertEqual(app.reload(), kept)
                self.assertEqual(app.screen(), before.replace('"Open"', '"Open it"'))
            with self.subTest("lines above, a new state and a new child"):
                app.edit("src/main.rs", "        let opened = self.0;\n",
                         "        let opened = self.0;\n        let more = cx.state(|| 7);\n\n")
                app.edit("src/main.rs", "                Text { text: opened,",
                         '                Text { text: more, id: "more" },\n                Text { text: opened,')
                self.assertEqual(app.reload(), kept)
                self.assertIn('Label "7" #more', app.screen())
                self.assertIn('Button "n0 1" #star-n0', app.screen())
            with self.subTest("a handler in a module"):
                app.edit("src/row.rs", "*n += 1", "*n += 10")
                self.assertEqual(app.reload(), kept)
                app.click("star-n0", "star-n1")
                self.assertIn('Button "n0 11" #star-n0', app.screen())
                self.assertIn('Button "n1 10" #star-n1', app.screen())
            with self.subTest("the library of the package, and a file"):
                app.edit("src/lib.rs", '"Notes"', '"My notes"')
                app.edit("words.txt", "one", "two")
                self.assertEqual(app.reload(), kept)
                self.assertIn('Label "My notes" #title', app.screen())
                self.assertIn("two", app.screen())
            with self.subTest("an error"):
                app.edit("src/main.rs", 'padding: 16', 'paddin: 16')
                text, failed = app.reload()
                self.assertTrue(failed)
                self.assertIn("src/main.rs:", text)
                self.assertIn("no method named `paddin`", text)
                self.assertEqual(app.reload(), (text, True))
                app.click("add")
                self.assertIn('"n2 0"', app.screen())
                app.edit("src/main.rs", 'paddin: 16', 'padding: 16')
                self.assertEqual(app.reload(), kept)
                self.assertIn('Button "n0 11" #star-n0', app.screen())
            with self.subTest("a mistake on the screen"):
                app.edit("src/main.rs", 'Text { text: more, id: "more" }', 'Text { text: more, id: "add" }')
                text, failed = app.reload()
                self.assertFalse(failed)
                self.assertRegex(text, r"src/main.rs:\d+: #add is the `id` of several elements")
                app.edit("src/main.rs", 'Text { text: more, id: "add" }', 'Text { text: more, id: "more" }')
                self.assertEqual(app.reload(), kept)
            with self.subTest("a type"):
                app.edit("src/lib.rs", "pub text: String,", "pub text: String,\n    pub day: u32,")
                app.edit("src/main.rs", "Note { text }", "Note { text, day: 1 }")
                again = ("reloaded; a type changed, so all state starts again\nno mistakes found", False)
                self.assertEqual(app.reload(), again)
                self.assertNotIn("n0", app.screen())
                app.click("add", "star-n0")
                app.edit("src/main.rs", "day: 1", "day: 2")
                self.assertEqual(app.reload(), kept)
                self.assertIn('Button "n0 10" #star-n0', app.screen())
            with self.subTest("the embedded application icon"):
                (app.dir / "icon.png").write_bytes((HERE.parent / "brand/icons/night-32.png").read_bytes())
                self.assertIn("starts again", app.reload()[0])
                self.assertNotIn("n0", app.screen())
                app.click("add")
            with self.subTest("the window"):
                app.edit("src/main.rs", "size: (400, 600)", "size: (500, 600)")
                self.assertIn("starts again", app.reload()[0])
                self.assertNotIn("n0", app.screen())
                app.click("add")
                self.assertIn('Button "n0 0" #star-n0', app.screen())

    def test_without_a_screen(self):
        self.check_edits()

    def test_in_a_window(self):
        os.environ["SDL_VIDEODRIVER"] = "dummy"
        self.check_edits("--window")

    def test_type_edit_during_build(self):
        root = self.package()
        calls = Path(os.environ["CARGO_TARGET_DIR"]) / "riteui-dev" / "calls"
        calls.mkdir(parents=True, exist_ok=True)
        command = ["cargo", "rustc", "--manifest-path", str(root / "Cargo.toml"), "--bin", "notes"]
        program = dev.Program(command, calls, None)
        self.addCleanup(program.work.cleanup)
        session = dev.Session(program, [], True)
        self.addCleanup(session.close)

        # Save the matching edit and ask for a reload between compiling the library and the app.
        shadow = program.shadow

        def save_main():
            (root / "src/main.rs").write_text(MAIN.replace("Note { text }", "Note { text, day: 1 }"))
            (session.dir / "ask").write_text("1")
            return shadow()

        (root / "src/lib.rs").write_text(LIB.replace("pub text: String,", "pub text: String, pub day: u32,"))
        with patch.object(program, "shadow", save_main):
            session.step()
        session.step()
        self.assertEqual((session.dir / "2").read_text().splitlines()[0], "reset 1")
        self.assertEqual(session.count, 2)

    def test_terminal_quit(self):
        root = self.package()
        (root / "src/main.rs").write_text(MAIN.replace(
            "let opened = self.0;", 'cx.task((), || async { println!("{}", std::process::id()) }); let opened = self.0;'))
        master, terminal = os.openpty()
        self.addCleanup(os.close, master)
        self.addCleanup(os.close, terminal)
        flags = termios.ICANON | termios.ECHO | termios.ISIG
        original = termios.tcgetattr(terminal)[3] & flags
        for key in ("q", "double Ctrl+C"):
            with self.subTest(key), tempfile.TemporaryFile(mode="w+") as log:
                dev = subprocess.Popen([*DEV, "--bin", "notes", "--", "--window"],
                                       cwd=root, env={**os.environ, "SDL_VIDEODRIVER": "dummy"},
                                       stdin=terminal, stdout=subprocess.PIPE, stderr=log, start_new_session=True)
                try:
                    self.assertTrue(select.select([dev.stdout], [], [], 120)[0])
                    child = int(dev.stdout.readline())
                    if engine:
                        proc = Path(f"/proc/{child}")
                        libs = (proc / "exe").resolve().parent.parent / "lib"
                        maps = (proc / "maps").read_text()
                        for pattern in ("libriteui-*.so", "libstd-*.so"):
                            runtime, = libs.glob(pattern)
                            self.assertIn(str(runtime), maps)
                    if key == "q":
                        os.write(master, b"q")
                    else:
                        # Hold the host open until the second interrupt reaches the waiting CLI.
                        os.kill(child, signal.SIGSTOP)
                        dev.send_signal(signal.SIGINT)
                        time.sleep(0.1)
                        dev.send_signal(signal.SIGINT)
                        os.kill(child, signal.SIGCONT)
                    self.assertEqual(dev.wait(timeout=8), 0)
                    with self.assertRaises(ProcessLookupError):
                        os.killpg(dev.pid, 0)
                    self.assertEqual(termios.tcgetattr(terminal)[3] & flags, original)
                    log.seek(0)
                    output = log.read()
                    self.assertIn("q or Ctrl+C", output)
                    self.assertNotIn("Traceback", output)
                    self.assertFalse(list(root.glob("*.rcgu.o")))
                finally:
                    dev.stdout.close()
                    try:
                        os.killpg(dev.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    dev.wait()

    def test_places_follow_edits(self):
        lines = dev.Lines("a = state(1)\nb\nc\n")
        lines.update("new\na = state(100); x\nb\nc\n")
        self.assertEqual(lines.ids[1:], [1, 2, 3])
        self.assertGreater(lines.ids[0], 999_999)
        self.assertEqual(list(lines.columns[1][:10]), list(range(1, 11)))
        lines.update("a = state(100); x\nb\nc\n")
        self.assertEqual(lines.ids, [1, 2, 3])
        self.assertEqual(lines.columns[0][15:18], lines.columns[0][15:18])

    def test_which_edits_change_types(self):
        before = dev.types('const N: usize = 2; struct A { a: [u8; N] } fn f() { let x = "struct B;"; }')
        self.assertEqual(list(before), [("struct", "A")])
        other = 'const N: usize = 3; struct A { a: [u8; N] }'
        self.assertNotEqual(dev.types(other)[("struct", "A")], before[("struct", "A")])
        same = 'const M: u8 = 1; const N: usize = 2; /* { */ struct A {\n  // text\n  a: [u8; N] }'
        self.assertEqual(dev.types(same)[("struct", "A")], before[("struct", "A")])
        self.assertIn(("trait", "T"), dev.types("trait T { fn f(&self) { } }"))


if __name__ == "__main__":
    unittest.main()
