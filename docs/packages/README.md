# RiteUI SDK

**English** · [한국어](README.ko.md)

This guide covers standalone SDK bundles assembled for macOS and Linux.
For the public engine and MCP downloads, follow the [repository setup instructions](https://github.com/JSUYA/riteui#engine-setup).
Both bundles include the CLI, MCP host, schema and agent skill. Install Python 3.11+
and SDL2 (`brew install sdl2` on macOS, `sudo apt install libsdl2-dev libfontconfig-dev` on Ubuntu).

| Distribution | Additional contents | Intended use |
| --- | --- | --- |
| ai | Standalone host only | UI generation and inspection without Cargo |
| rust | Rust bindings, compiled UI library and macros | Native applications and stateful hot reload with Rust 1.99.0 |

Verify the bundle checksum from its distributor before unpacking. Use one installation
per platform and version.

## Try the agent

Configure a local stdio MCP client with the absolute path to `rite` and args `["mcp","--render"]`.
Call `guide` and send A2UI messages to surface `main`. For a quick test, run the following in the extracted directory.

```sh
echo '{"createSurface":{"surfaceId":"main","components":[{"id":"root","component":"Text","text":"Hello"}]}}' > screen.jsonl
./rite check --messages screen.jsonl --json
./rite screenshot --messages screen.jsonl --output hello.png
```

Use `./rite api guide` and `./rite api schema` for the component contract. Run `./rite link DIRECTORY`
to install the local agent skill in a project. Keep the installation in place while using its links.

## Rust apps

```sh
./rite new my-app
cd my-app
./rite check --steps steps.json --json
./rite dev
```

Save a Rust file to reload. Press q or Ctrl+C to quit. Use `cargo build --release` to build.
Run `./rite profile --steps steps.json --release --json` to measure the app's frame work.
Use `./rite api Button` for signatures. The Rust bundle pins rustc and the host target because
it uses precompiled Rust archives. These contain metadata and generic code. If you received a private
preview bundle, keep it within the approved group. The binary includes the software renderer.

## Existing C API clients

New SDK bundles omit the `session` client, C header and shared library.
For binaries that call the C API, check out [SDK 991e091](https://github.com/JSUYA/riteui/tree/991e091d6c993707a5155009029b5f3d60a09b64)
in a separate directory and run `./rite setup` to install `engine-v0.1.0-r2`.
Both r1 and r2 report ABI 1, but only r2 provides `riteui_run_surface`.
Full installs still include the old files while the SDK pins r2. When replacing that engine,
the installer saves the previous full installation in `.engine-backup-*`.

Send A2UI requests over stdio to `./rite mcp` and use `./rite mcp --render` for captures.
To embed an A2UI screen in a Rust app, use `AgentUi` with `App::new(ui.surface("main"))`.
Existing C binaries require a port to use these interfaces.

## Licensing

The SDK source is Apache-2.0 (see `LICENSE`). Before shipping binaries, check the release terms,
`engine/licenses/RiteUI.txt` and the notices for each dependency in `engine/licenses/`.
