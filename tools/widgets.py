"""Read the local widget set registry without loading Rust code or installing packages."""
import json
from pathlib import Path
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def registry():
    result = {}
    for manifest in sorted((ROOT / "widgetset").glob("*/Cargo.toml")):
        data = tomllib.loads(manifest.read_text())
        package = data["package"]
        info = package["metadata"]["riteui"]
        name = info["widgetset"]
        components = info["components"]
        if (name != manifest.parent.name or package["name"] != f"riteui-{name}"
                or components.keys() - data["features"].keys() - {"base"}):
            raise ValueError(f"Inconsistent widget set metadata in {manifest}")
        result[name] = dict(name=name, package=package["name"], version=package["version"],
                            description=package["description"], path=str(manifest.parent.relative_to(ROOT)),
                            components=components)
    return result


def lookup(name):
    sets = registry()
    if name not in sets:
        raise ValueError(f"Unknown widget set {name!r}. Choose from {', '.join(sets)}")
    return sets[name]


def command(args):
    if args.action == "add":
        item = lookup(args.name)
        manifest = args.app.resolve() / "Cargo.toml"
        deps = tomllib.loads(manifest.read_text()).get("dependencies", {})
        if any(key == item["package"] or isinstance(dep, dict) and dep.get("package") == item["package"]
               for key, dep in deps.items()):
            raise ValueError(f"{item['package']} is already present. Edit its features in {manifest}")
        cmd = ["cargo", "+stable", "add", "--manifest-path", manifest, "--path", ROOT / item["path"]]
        features = []
        if args.components is not None:
            features = args.components.split(",")
            unknown = set(features) - (item["components"].keys() - {"base"})
            if unknown:
                raise ValueError(f"Unknown optional components for {args.name}: {sorted(unknown)}")
            cmd.append("--no-default-features")
        if args.agent:
            features.append("agent")
        if features:
            cmd.extend(["--features", ",".join(features)])
        subprocess.run(cmd, cwd=manifest.parent, check=True)
        factory = item["package"].replace("-", "_") + "::widget_set()"
        if args.agent:
            print(f"Create AgentUi with {factory}.try_catalog()? and build the app with ui.app(root)")
        else:
            print(f"Apply with App::new(root).widget_set({factory})")
        return
    query = getattr(args, "query", "").casefold()
    items = [item for item in registry().values()
             if query in json.dumps([item["name"], item["description"], item["components"]]).casefold()]
    if args.json:
        print(json.dumps(items, ensure_ascii=False))
    else:
        for item in items:
            print(item["name"], item["version"], item["path"], "-", item["description"])
            for feature, names in item["components"].items():
                print("  ", feature, " ".join(names))
