# RiteUI SDK

**English** · [한국어](README.ko.md)

This guide covers standalone SDK bundles assembled for macOS and Linux.
For the public engine and MCP downloads, follow the [repository setup instructions](https://github.com/JSUYA/riteui#engine-setup).
All three include the CLI, MCP host, schema and agent skill. Install Python 3.11+
and SDL2 (`brew install sdl2` on macOS, `sudo apt install libsdl2-dev libfontconfig-dev` on Ubuntu).

| Distribution | Additional contents | Intended use |
| --- | --- | --- |
| ai | Standalone host only | UI generation and inspection without Cargo |
| session | ABI 1 library, C header and safe Rust client | Headless sessions and A2UI windows without engine Rust libraries |
| rust | Rust bindings, compiled UI library and macros | Native applications and stateful hot reload with Rust 1.99.0 |

Verify the bundle checksum from its distributor before unpacking. Use one installation
per platform and version.

The session bundle includes `session/examples/window.rs`. Run
`cargo run --manifest-path session/Cargo.toml --example window`. Only pass `-- --agent`
when a trusted MCP client controls the window over stdio.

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

## Session client

In the session bundle, set `DYLD_LIBRARY_PATH="$PWD/engine/lib"` on macOS or
`LD_LIBRARY_PATH="$PWD/engine/lib"` on Linux in the environment of the consuming process.
Run `cargo test --manifest-path session/Cargo.toml --locked` and see `session/tests/transport.rs`.
Use `Session::new` on the UI thread and `Session::call` for MCP tools. Tool errors keep their structured
repair hints. Use the rendered MCP host for pixel captures and profiling.

The SDK source is Apache-2.0 (see `LICENSE`). Before shipping binaries, check the release terms,
`engine/licenses/RiteUI.txt` and the notices for each dependency in `engine/licenses/`.
