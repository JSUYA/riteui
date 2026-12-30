"""Select Rust API features. The precompiled engine has a fixed set of capabilities.

    python3 tools/package.py PATH...                    # sources: the parts and why
    python3 tools/package.py PATH... --build EXAMPLE    # also builds that example of `riteui`
    python3 tools/package.py --check                    # tests the rules below

A part that cannot be ruled out stays in: an address that is only known at run time keeps every
image format. `--without` and `--with` correct the result. Screen reader support is only ever
left out by `--without accessibility`.
"""
import argparse, json, os, pathlib, re, subprocess, sys, tomllib

root = pathlib.Path(__file__).resolve().parent.parent
FULL = tomllib.loads((root / "app/Cargo.toml").read_text())["features"]["full"]
OPTIONS = FULL
# The ready-made icon buttons are SVG files.
FORMATS = {"svg": r"\.svg|\bIconButtonStyle\b", "jpeg": r"\.jpe?g", "webp": r"\.webp"}
NAMES = {
    "canvas": r"\b(Canvas|CanvasView)\b",
    "webview": r"\b(WebView\w*|WebEngine\w*|web_engine|web_view|web_view_types)\b",
    "markdown": r"\b(Markdown|MarkdownView)\b",
    "chart": r"\b(Chart|ChartView)\b",
    # Task lists of Markdown are check boxes, whose icons are Lottie files.
    "lottie": r"\b(Lottie\w*|Checkbox|CheckBox|Radio|RadioGroup|RadioButton|Markdown|MarkdownView)\b",
    "hyphenation": r"\bLineWrapMode::(Hyphenation|Mixed)\b",
    "input-filter": r"\bInputFilter\b",
    "network": r"\bhttps?://",
}
# Everything that takes the address of a picture.
PICTURE = (r"\b(?:Image|AnimatedImage|IconButton|Background)::\w+\("
           r"|\.(placeholder|icon|mask_image|handle_image|set_resource_url)\("
           # The same as properties in `ui!`, but not as the fields of a struct.
           r"|\b(url|data|frames|placeholder|icon|mask_image|handle_image):"
           r"(?!:|\s*(?:String\b|&'|(?:Option|Vec|Rc|State|Binding)<))"
           r"|\b(?:Image|AnimatedImage|IconButton)\s*\{[^{}]*?\b(?:url|data|frames)\s*[,}]")


def code(source):
    """Skip common comment forms and stop at the first test module, preserving URL slashes."""
    source = re.sub(r"/\*.*?\*/", "", source, flags=re.S)
    source = re.sub(r"(?m)(^|[^:\"])//.*$", r"\1", source)
    # Types that an agent may use too, which does not mean that this application has one.
    source = re.sub(r'#\[cfg_attr\(feature = "agent".*?\)\]', "", source, flags=re.S)
    return re.split(r"(?m)^#\[cfg\(test\)\]\nmod \w+ \{", source)[0]


def parts(source):
    """The parts that the source uses, each with the first text that shows it."""
    source = code(source)
    found = {"accessibility": "always on"}
    for part, pattern in (NAMES | FORMATS).items():
        if match := re.search(pattern, source, re.I if part in FORMATS else 0):
            found[part] = match[0]
    for match in re.finditer(PICTURE, source):
        argument = source[match.end():].lstrip()
        if "placeholder" in (match[1], match[2]) and argument.startswith('"'):
            continue  # The hint of a text field, or a file that FORMATS has seen.
        if "icon" in (match[1], match[2]) and argument.startswith("include_bytes!"):
            continue  # App icons are embedded PNGs.
        if not re.match(r'"[^"{]*"', argument):
            for part in [*FORMATS, "network"]:
                found.setdefault(part, f"{match[0]}…) gets its address at run time")
    if re.search(r"\bAgentUi\b", source) and not re.search(r"\.only\(", source):
        # Messages may name every component. `Catalog::only` keeps the parts of the named ones.
        for part in ["chart", "lottie", "markdown", "network", *FORMATS]:
            found.setdefault(part, "AgentUi shows any component")
    return {part: found[part] for part in FULL if part in found}


def check():
    assert list(parts("Text::new(name)")) == ["accessibility"]
    assert list(parts("// Chart\nButton::new(\"a\") /* Canvas */")) == ["accessibility"]
    assert "chart" in parts("Chart::bar(all)") and "canvas" in parts("Canvas::new(1., 1.)")
    assert "webview" in parts("WebView::new()") and "webview" in parts("app.web_engine(e)")
    assert "markdown" in parts("Markdown::new(s)")
    assert "lottie" in parts('Checkbox::new("a", on)') and "lottie" in parts("Markdown::new(s)")
    assert list(parts('Image::new("a.svg")')) == ["accessibility", "svg"]
    assert list(parts('Image::new("a.JPG")')) == ["accessibility", "jpeg"]
    assert "network" in parts('Image::new("https://a.b/c.png")')
    assert {*FORMATS, "network"} <= parts("Image::new(url)").keys()
    assert {*FORMATS, "network"} <= parts('Image::new("{dir}/a.png")').keys()
    assert {"chart", "lottie", "svg"} <= parts("AgentUi::new(send)").keys()
    assert list(parts('AgentUi::with_catalog(all.only(&["Text", "Chart"]), send)')) == ["accessibility", "chart"]
    assert list(parts('TextField::new(a).placeholder("Name")')) == ["accessibility"]
    assert list(parts('ui!(Image { url: "a.svg" })')) == ["accessibility", "svg"]
    assert list(parts('ui!(App { root: Main, icon: include_bytes!("icon.png") })')) == ["accessibility"]
    assert {*FORMATS, "network"} <= parts("Toast::show(msg).icon(url)").keys()
    assert {*FORMATS, "network"} <= parts("ui!(Image { url: art(name) })").keys()
    assert {*FORMATS, "network"} <= parts("ui!(Image { data })").keys()
    assert {"chart"} <= parts("ui!(Chart { bar: all })").keys()
    assert list(parts('struct A { url: String } ui!(TextField { value, placeholder: "Name" })')) == ["accessibility"]
    assert "agent" not in code('#[cfg_attr(feature = "agent", derive(riteui::agent::Arg))]\nstruct A;')
    assert set(parts("")) <= set(FULL) and {*NAMES, *FORMATS, "accessibility"} | {"jpeg"} == set(FULL)


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("paths", nargs="*", type=pathlib.Path)
    args.add_argument("--build", metavar="EXAMPLE", help="build a RiteUI SDK example with these features")
    args.add_argument("--profile", default="compact")
    args.add_argument("--with", dest="add", action="append", default=[], choices=OPTIONS)
    args.add_argument("--without", action="append", default=[], choices=OPTIONS)
    args.add_argument("--check", action="store_true")
    args = args.parse_args()
    if args.check:
        return check()
    files = [f for p in args.paths for f in (sorted(p.rglob("*.rs")) if p.is_dir() else [p])]
    if not files:
        sys.exit("no Rust source given")
    found = parts("\n".join(f.read_text() for f in files))
    found |= {part: "--with" for part in args.add}
    kept = [part for part in OPTIONS if part in found and part not in args.without]
    for part in OPTIONS:
        print(f"{'+' if part in kept else '-'} {part:14}{found.get(part, '')}")
    agent = any(re.search(r"\bagent::|\.agent\(", code(f.read_text())) for f in files)
    features = ["window", *(["agent"] if agent else []), *kept]
    listed = ", ".join(f'"{f}"' for f in features)
    path = json.dumps(os.path.relpath(root / "app"), ensure_ascii=False)
    print(f"\nriteui = {{ path = {path}, default-features = false, features = [{listed}] }}")
    if args.build:
        output = subprocess.check_output(
            ["cargo", "build", "--locked", "-p", "riteui", "--example", args.build, "--profile",
             args.profile, "--no-default-features", "--features", ",".join(features),
             "--message-format=json-render-diagnostics"], cwd=root, text=True)
        for line in output.splitlines():
            artifact = json.loads(line)
            if artifact.get("executable") and artifact["target"]["name"] == args.build:
                built = pathlib.Path(artifact["executable"])
                print(f"{os.path.relpath(built)}: {built.stat().st_size / 1e6:.2f} MB")
                return
        sys.exit(f"package: Cargo reported no executable for {args.build}")


try:
    main()
except subprocess.CalledProcessError as error:
    sys.exit(error.returncode)
except (OSError, UnicodeError) as error:
    sys.exit(f"package: {error}")
