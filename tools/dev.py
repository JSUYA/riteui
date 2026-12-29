#!/usr/bin/env python3
"""Runs an application and shows every edit of its source in it, without ending it.

    python3 tools/dev.py -p my-app                       options of cargo choose the program
    python3 tools/dev.py -p riteui --example store
    python3 tools/dev.py -p my-app -- --its --options

The state of the components stays, unless the definition of a type changes. An error of the
compiler is shown and the application goes on. After a change of Cargo.toml, of a build script or
of RiteUI itself the application starts again.

Cargo builds everything once and this script notes how it calls the compiler. Fixed dependencies
stay loaded. With --link shared the engine and Rust runtime are bundled separately. After an edit
only the application is compiled, as a library that the running program loads.

Only macOS and Linux, and only for development: nothing of this is in a normal build.
"""
import argparse, difflib, itertools, json, os, re, select, shutil, signal, subprocess, sys, tempfile, termios, time, tty
from pathlib import Path

RESTART = 75
FRAMEWORK = {"riteui"}
SUFFIX = ".dylib" if sys.platform == "darwin" else ".so"
SEARCH = "DYLD_LIBRARY_PATH" if sys.platform == "darwin" else "LD_LIBRARY_PATH"

HOST = """
use std::{ffi::{CStr, CString, c_char, c_int, c_void}, os::unix::ffi::OsStrExt, path::Path};

extern crate riteui_dev as _;

unsafe extern "C" {
    fn dlopen(path: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}

fn load(path: &Path) -> Result<fn(), String> {
    let path = CString::new(path.as_os_str().as_bytes()).unwrap();
    // SAFETY: the script builds each library with the same compiler, and the function in it has
    // no parameters. Nothing closes a library.
    unsafe {
        let library = dlopen(path.as_ptr(), 2);
        let main = if library.is_null() { library } else { dlsym(library, c"riteui_dev_main".as_ptr()) };
        if main.is_null() {
            return Err(CStr::from_ptr(dlerror()).to_string_lossy().into_owned());
        }
        Ok(std::mem::transmute::<*mut c_void, fn()>(main))
    }
}

fn main() {
    riteui::reload::start(load)
}
"""
MAIN = """
#[unsafe(no_mangle)]
pub fn riteui_dev_main() {
    extern crate riteui_dev as _;
    ::std::process::Termination::report(main());
}
"""


def say(text):
    print(f"dev: {text}", file=sys.stderr, flush=True)


def note(directory, call):
    """Stands between Cargo and the compiler, and writes down each call."""
    if "--crate-name" in call and "-" not in call:
        name = call[call.index("--crate-name") + 1]
        extra = next((a for a in call if a.startswith("extra-filename=")), "=").split("=", 1)[1]
        known = set(os.environ["RITEUI_DEV_KNOWN"].split("\n"))
        env = {k: v for k, v in os.environ.items() if k not in known or k.startswith("CARGO")}
        env.pop("CARGO_MAKEFLAGS", None)
        file = Path(directory, f"{name}{extra}.json")
        file.write_text(json.dumps({"call": call, "cwd": os.getcwd(), "env": env}))
    os.execvp(call[0], call)


class Crate:
    """One call of the compiler."""

    def __init__(self, file):
        self.file = file
        known = json.loads(file.read_text())
        self.cwd, self.env = Path(known["cwd"]), {**os.environ, **known["env"]}
        self.rustc, *call = known["call"]
        self.kind, self.externs, self.args, self.incremental = "lib", {}, [], None
        call = iter(call)
        for a in call:
            if a == "--crate-name":
                self.name = next(call)
            elif a == "--crate-type":
                self.kind = next(call)
            elif a == "--extern":
                name, _, path = next(call).partition("=")
                self.externs[name] = path
            elif a in ("--out-dir", "--emit"):
                next(call)
            elif a.endswith(".rs") and not a.startswith("-"):
                self.root = Path(a)
            elif a == "-C" and self.dropped(value := next(call)):
                continue
            elif a == "-C":
                self.args += [a, value]
            elif not a.startswith(("--error-format", "--json", "--diagnostic-width", "--emit=")):
                self.args.append(a)
        self.manifest = Path(self.env.get("CARGO_MANIFEST_DIR", self.cwd))

    def dropped(self, value):
        if value.startswith("extra-filename="):
            self.extra = value.split("=", 1)[1]
        return value.startswith(("incremental=", "extra-filename="))

    @property
    def folder(self):
        return (self.cwd / self.root).parent

    def named(self, file):
        """A source file as the compiler calls it, or None when it is not below the root."""
        try:
            return str(self.root.parent / file.relative_to(self.folder))
        except ValueError:
            return None


class Failed(Exception):
    pass


def compile(crate, out, arguments):
    """Returns the files that the compiler read."""
    depends = out / f"{crate.name}.d"
    call = [crate.rustc, "--crate-name", crate.name, *crate.args, *arguments,
            "--out-dir", str(out), "-C", f"incremental={out / 'incremental'}",
            "--cap-lints", "warn", "--error-format=human", f"--emit=dep-info={depends}"]
    done = subprocess.run(call, cwd=crate.cwd, env=crate.env, stdout=sys.stderr, stderr=subprocess.PIPE, text=True)
    if done.returncode:
        raise Failed(done.stderr)
    files = re.findall(r"^((?:\\ |[^\s:])+):$", depends.read_text(), re.M)
    return {(crate.cwd / f.replace("\\ ", " ")).resolve() for f in files}


class Lines:
    """Where the lines and columns of a file were when the application started. State is found by them."""
    fresh = itertools.count(1_000_000)

    def __init__(self, text):
        self.lines = text.splitlines()
        self.ids = list(range(1, len(self.lines) + 1))
        self.columns = {}

    def update(self, text):
        new, ids, columns = text.splitlines(), [], {}

        def same(i, j):
            ids.append(self.ids[i])
            was = self.columns.get(i)
            if self.lines[i] != new[j]:
                was = was or range(1, len(self.lines[i]) + 1)
                now = [next(self.fresh) for _ in new[j]]
                for a, b, n in difflib.SequenceMatcher(None, self.lines[i], new[j], False).get_matching_blocks():
                    now[b:b + n] = was[a:a + n]
                was = now
            if was:
                columns[j] = was

        for op, i, i2, j, j2 in difflib.SequenceMatcher(None, self.lines, new, False).get_opcodes():
            while j < j2:
                # Of several edited lines, the next one that is similar is the same line.
                found = i if op == "equal" or i2 - i == j2 - j else next(
                    (k for k in range(i, i2)
                     if difflib.SequenceMatcher(None, self.lines[k].strip(), new[j].strip(), False).ratio() > 0.6), None)
                if found is None:
                    ids.append(next(self.fresh))
                else:
                    same(found, j)
                    i = found + 1
                j += 1
        self.lines, self.ids, self.columns = new, ids, columns

    def moved(self):
        lines = [f"{now} {was}" for now, was in enumerate(self.ids, 1) if now != was]
        return lines + [f"{line + 1}:{now} {was}" for line, all in self.columns.items()
                        for now, was in enumerate(all, 1) if now != was]


NOISE = re.compile(
    r"""(?P<text>\br(\#*)".*?"\2|"(?:\\.|[^"\\])*")|(?P<char>'(?:\\[^']+|[^'\\])')|//[^\n]*|/\*.*?\*/""", re.S)


def types(source):
    """The definitions that decide how values lie in memory, by kind and name."""
    source = NOISE.sub(lambda m: '""' if m["text"] else "' '" if m["char"] else " ", source)
    constants = {m[1]: " ".join(m[0].split()) for m in re.finditer(r"\b(?:const|static)\s+(\w+)\s*:[^;]*;", source)}
    found = {}
    for m in re.finditer(r"\b(struct|enum|union|trait|type|macro_rules!)\s+(\w+)", source):
        depth, end = 0, m.end()
        while end < len(source):
            c = source[end]
            end += 1
            depth += (c in "([{") - (c in ")]}")
            if depth <= 0 and c in ";}":
                break
        start = max(source.rfind(c, 0, m.start()) for c in ";{}") + 1
        text = " ".join(source[start:end].split())
        used, words = set(), set(re.findall(r"\w+", text))
        while more := {c for c in constants if c in words} - used:
            used |= more
            words |= {w for c in more for w in re.findall(r"\w+", constants[c])}
        found.setdefault((m[1], m[2]), []).append([text, *(constants[c] for c in sorted(used))])
    return found


class Program:
    """The application as Cargo built it, and its newer versions."""

    def __init__(self, command, notes, bundle):
        self.notes = notes
        mark = f'riteui_dev="{time.time_ns()}"'
        env = {**os.environ, "RUSTC_WORKSPACE_WRAPPER": os.path.abspath(__file__), "RITEUI_DEV_NOTES": str(notes),
               "RITEUI_DEV_KNOWN": "\n".join(os.environ)}
        env.pop("RITEUI_SHARED_SDK", None)
        call = [*command, "--features", "riteui/reload", "--", "--cfg", mark]
        if bundle:
            env["RITEUI_SHARED_SDK"] = str(bundle[0])
            call.append("-Cprefer-dynamic")
        if subprocess.run(call, env=env, stdout=sys.stderr).returncode:
            raise Failed("")
        self.app = next(c for c in map(Crate, notes.glob("*.json")) if mark in c.args)
        if self.app.kind != "bin":
            sys.exit("dev: choose a program with --bin or --example")
        if "panic=abort" in self.app.args:
            sys.exit('dev: remove panic = "abort" from the profile `dev`')
        at = self.app.args.index(mark)
        del self.app.args[at - 1:at + 1]
        self.libraries = []
        self.collect(self.app)
        self.work = tempfile.TemporaryDirectory(prefix=f"{self.app.name}-", dir=notes.parent)
        self.out = Path(self.work.name)
        self.version = 0
        # Packages of the same workspace that are not reloaded: RiteUI itself, and macros.
        self.fixed = {c.folder for c in map(Crate, notes.glob("*.json"))
                      if c.name in FRAMEWORK or c.kind == "proc-macro"}
        self.lines, self.types = {}, {}
        self.share(bundle)

    def collect(self, crate):
        """The libraries of this workspace that the application uses, those it needs first."""
        self.others = {} if crate is self.app else self.others
        for name, path in crate.externs.items():
            path = Path(path)
            file = self.notes / f"{path.stem.removeprefix('lib')}.json"
            if path.suffix != ".rlib":
                continue
            if name in FRAMEWORK or not file.exists():
                self.others[path] = name
            elif all(path != l[0] for l in self.libraries):
                library = Crate(file)
                self.collect(library)
                self.libraries.append((path, library))

    def share(self, bundle):
        """Keep one copy of each dependency across application reloads."""
        app = self.app
        paths = [a for flag, value in zip(app.args, app.args[1:]) if flag == "-L" for a in (flag, value)]
        paths += [a for path in self.others for a in ("-L", f"dependency={path.parent}")]
        flags = ["-Cprefer-dynamic"]
        bindir = libdir = self.out
        if bundle:
            from shared import bundle_runtime, link_flags
            bindir = self.out / "bin"
            bindir.mkdir()
            libdir = bundle_runtime(self.out, bundle[1])
            flags = link_flags("shared")
        common = [app.rustc, "--edition=2024", *flags, *paths]
        both = dict(cwd=app.cwd, env=app.env, stdout=sys.stderr, check=True)
        source = self.out / "shared.rs"
        names = [f"other{i}" for i in range(len(self.others))]
        source.write_text("".join(f"pub extern crate {n};\n" for n in names))
        self.shared = libdir / f"libriteui_dev{SUFFIX}"
        externs = [a for n, path in zip(names, self.others) for a in ("--extern", f"{n}={path}")]
        subprocess.run([*common, "--crate-name", "riteui_dev", "--crate-type", "dylib", str(source), *externs,
                        "-o", str(self.shared)], **both)
        source = self.out / "host.rs"
        source.write_text(HOST)
        self.host = bindir / self.app.name
        riteui = next(path for path, name in self.others.items() if name == "riteui")
        subprocess.run([*common, "--crate-name", "riteui_dev_host", str(source), "--extern", f"riteui={riteui}",
                        "--extern", f"riteui_dev={self.shared}", "-o", str(self.host)], **both)
        if bundle:
            self.search = str(libdir)
            return
        found = subprocess.run([app.rustc, "--print", "target-libdir"], cwd=app.cwd, env=app.env,
                               stdout=subprocess.PIPE, text=True, check=True)
        self.search = found.stdout.strip()

    def shadow(self):
        """The folder of the package again, as links, with one more function in the root file."""
        app = self.app
        root = app.cwd / app.root
        try:
            inside = root.relative_to(app.manifest)
        except ValueError:
            app.manifest, inside = root.parent, Path(root.name)
        at, real = self.out / "source", app.manifest
        shutil.rmtree(at, ignore_errors=True)
        for part in inside.parts:
            at.mkdir()
            for entry in os.scandir(real):
                if entry.name != part:
                    (at / entry.name).symlink_to(entry.path)
            at, real = at / part, real / part
        at.write_text(root.read_text() + MAIN)
        written = str(app.root).removesuffix(str(inside)).rstrip("/")
        return at, f"{self.out / 'source'}={written}"

    def build(self):
        """Compiles the application and records the files read by the compiler."""
        externs, read = {}, set()
        for path, crate in self.libraries:
            made = self.out / path.name
            read |= compile(crate, self.out, self.uses(crate, externs) + [
                str(crate.root), "--crate-type", crate.kind, "-C", f"extra-filename={crate.extra}",
                f"--emit=link={made}"])
            externs[path] = made
        root, remap = self.shadow()
        version = self.version + 1
        library = self.out / str(version) / f"lib{self.app.name}{SUFFIX}"
        library.parent.mkdir(exist_ok=True)
        read |= compile(self.app, self.out, self.uses(self.app, externs) + [
            str(root), "--crate-type", "dylib", "-C", "prefer-dynamic", "--extern", f"riteui_dev={self.shared}",
            f"--remap-path-prefix={remap}", f"--emit=link={library}"])
        self.version = version
        self.read = {self.app.cwd / self.app.root if self.out.resolve() in f.parents else f for f in read}
        return library

    def uses(self, crate, externs):
        used = [("--extern", f"{name}={externs.get(Path(path), path)}" if path else name)
                for name, path in crate.externs.items()]
        return [a for pair in used for a in pair] + ["-L", f"dependency={self.out}"]

    def compare(self):
        crates, changed = [self.app, *(c for _, c in self.libraries)], False
        for file in self.read:
            name = next(filter(None, (c.named(file) for c in crates)), None)
            if file.suffix != ".rs" or not name:
                continue
            source = file.read_text()
            if name in self.lines:
                self.lines[name].update(source)
            else:
                self.lines[name] = Lines(source)
            for key, now in types(source).items():
                changed |= self.types.setdefault((name, *key), now) != now
        if changed:
            self.types = {}
            for file in self.read:
                name = next(filter(None, (c.named(file) for c in crates)), None)
                if file.suffix == ".rs" and name:
                    self.types.update({(name, *k): v for k, v in types(file.read_text()).items()})
        return changed

    def moved(self):
        return "".join(f"file {name}\n" + "".join(f"{m}\n" for m in moved)
                       for name, lines in self.lines.items() if (moved := lines.moved()))

    def watched(self):
        """The files of the application, and those that need a new start, each with its state."""
        crates = [self.app, *(c for _, c in self.libraries)]
        own = set(getattr(self, "read", ()))
        for c in crates:
            own |= set(c.folder.rglob("*.rs"))
        start = {c.manifest / n for c in crates for n in ("Cargo.toml", "build.rs")} | {self.app.cwd / "Cargo.lock"}
        for folder in self.fixed:
            start |= set(folder.rglob("*.rs"))
        return stamps(own - start), stamps(start)


def stamps(files):
    found = {}
    for f in files:
        try:
            found[f] = f.stat().st_mtime_ns
        except FileNotFoundError:
            pass
    return found


class Session:
    """One start of the program."""

    def __init__(self, program, arguments, keys):
        self.program = program
        self.dir = program.out / "answers"
        self.dir.mkdir()
        self.count, self.answered, self.error = 0, 0, None
        library = program.build()
        program.compare()
        self.own, self.start = program.watched()
        self.tell("swap", f"{library}\n", 0)
        env = {**os.environ, "RITEUI_DEV": str(self.dir),
               SEARCH: ":".join(filter(None, [str(program.out), program.search, os.environ.get(SEARCH)]))}
        self.process = subprocess.Popen([program.host, *arguments], env=env,
                                        stdin=subprocess.DEVNULL if keys else None)

    def close(self):
        if self.process.poll() is not None:
            return
        self.process.terminate()
        # Wake an idle SDL event loop so it can process the pending quit.
        self.repeat(self.answered)
        try:
            self.process.wait(timeout=2)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()

    def tell(self, what, text, request):
        self.count += 1
        file = self.dir / "next"
        file.write_text(f"{what} {request}\n{text}")
        file.rename(self.dir / str(self.count))
        self.answered = max(self.answered, request)

    def repeat(self, request):
        self.tell("error" if self.error else "same", self.error or "", request)

    def step(self):
        """Answers an edit or a request, if there is one."""
        try:
            asked = int((self.dir / "ask").read_text())
        except (FileNotFoundError, ValueError):
            asked = 0
        own, start = self.program.watched()
        if start != self.start:
            self.start = start
            say("starting again")
            return self.tell("restart", "a file changed that needs a new start", asked)
        if own != self.own:
            self.own = own
            began = time.time()
            try:
                library = self.program.build()
                error = None
            except Failed as e:
                error = str(e)
            # Another save during compilation needs a fresh build against the last applied types.
            if self.program.watched() != (own, start):
                return
            self.error = error
            if error is not None:
                print(error, file=sys.stderr)
                return self.tell("error", error, asked)
            changed = self.program.compare()
            self.tell("reset" if changed else "swap", f"{library}\n{self.program.moved()}", asked)
            say(f"new code after {time.time() - began:.1f} s" + (", with new state" if changed else ""))
        elif asked > self.answered:
            self.repeat(asked)


def stop(sig=signal.SIGINT, _frame=None):
    # A second Ctrl+C must not interrupt child cleanup or terminal restoration.
    signal.signal(signal.SIGINT, signal.SIG_IGN)
    signal.signal(signal.SIGTERM, signal.SIG_IGN)
    if sys.stdin.isatty():
        say("Stopping...")
    sys.exit(1 if sig == signal.SIGTERM else 0)


def pause(keys):
    if select.select([sys.stdin] if keys else [], [], [], 0.2)[0]:
        if os.read(sys.stdin.fileno(), 1) in (b"q", b"Q", b""):
            stop()


def wait(program, keys):
    """Until some file of the program changes."""
    before = program.watched()
    while program.watched() == before:
        pause(keys)


def main(arguments):
    signal.signal(signal.SIGINT, stop)
    signal.signal(signal.SIGTERM, stop)
    at = arguments.index("--") if "--" in arguments else len(arguments)
    options, arguments = arguments[:at], arguments[at + 1:]
    parser = argparse.ArgumentParser(prog="rite dev", add_help=False, allow_abbrev=False)
    parser.add_argument("--link", choices=["shared"])
    parser.add_argument("--engine")
    args, options = parser.parse_known_args(options)
    cargo = ["cargo", "+stable"] if args.link or args.engine else ["cargo"]
    about = subprocess.run([*cargo, "metadata", "--no-deps", "--format-version=1"], stdout=subprocess.PIPE, check=True)
    bundle = None
    if args.link or args.engine:
        from shared import ROOT, engine, linux_target
        bundle = engine(args.engine, "linux", linux_target(), ROOT / "target/linux/shared", dev=True)
    command = [*cargo, "rustc", *options]
    notes = Path(json.loads(about.stdout)["target_directory"], "riteui-dev", "calls")
    notes.mkdir(parents=True, exist_ok=True)
    keys = sys.stdin.isatty() and "--headless" not in arguments
    if not keys:
        return run(command, arguments, notes, keys, bundle)
    before = termios.tcgetattr(sys.stdin)
    try:
        tty.setcbreak(sys.stdin, termios.TCSANOW)
        return run(command, arguments, notes, keys, bundle)
    finally:
        termios.tcsetattr(sys.stdin, termios.TCSADRAIN, before)


def run(command, arguments, notes, keys, bundle):
    program = None
    while True:
        try:
            program = Program(command, notes, bundle)
        except Failed:
            if not program:
                return 1
            wait(program, keys)
            continue
        session = None
        try:
            session = Session(program, arguments, keys)
            if keys:
                say("Hot reload on save. Press q or Ctrl+C to quit.")
            while (code := session.process.poll()) is None:
                session.step()
                pause(keys)
            if code and code != RESTART:
                say(f"the application ended with {code}; it starts again after the next edit")
                wait(program, keys)
            elif not code:
                return 0
        finally:
            if session:
                session.close()
            program.work.cleanup()


if __name__ == "__main__":
    if notes := os.environ.get("RITEUI_DEV_NOTES"):
        note(notes, sys.argv[1:])
    try:
        sys.exit(main(sys.argv[1:]))
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
    except (OSError, ValueError, KeyError) as error:
        sys.exit(f"dev: {error}")
