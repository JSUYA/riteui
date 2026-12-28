# Contributing to RiteUI

**English** · [한국어](CONTRIBUTING.ko.md)

The public repository contains the CLI, installer, Rust bindings, session client, samples and tests. For a problem inside the precompiled engine, a small reproducible app or A2UI message helps isolate the issue.

## Report a problem

1. In the SDK checkout, record `git rev-parse HEAD` and `./rite version --json`. For a build problem, run `./rite doctor --json` in the linked app directory too.
2. Include the OS, architecture, command, expected result and actual output. For interaction issues, attach the smallest [steps file](../docs/agent-contracts.md) that reproduces the problem. Include the window size and scale for pointer issues.
3. Remove personal content from screenshots, logs and file paths before opening a [public issue](https://github.com/JSUYA/riteui/issues/new).

## Submit a change

Start a branch from `main`. Keep engine source and build products out of the SDK. Use the [public API](../app/llms.txt) in samples. Update both English and Korean instructions when commands change.

| Change | Run from the SDK root |
| --- | --- |
| Installer, metadata or packaging | `./rite test --stage boundary` |
| Agent behavior | `cargo test --locked -p riteui --features agent --test agent` |
| CLI rendering | `python3 tools/test_render.py` |
| Full SDK and samples | [Install dependencies](../README.md#test-the-sdk) and run `./rite test` |

In the pull request, describe how to reproduce the original behavior and list the checks and platforms you tried. A missing test result is worth noting if a runner could not start.

## Upgrade an app

Record the working SDK commit, engine tag, app toolchain and scenario results before upgrading. On a clean SDK `main`, `./rite upgrade` fast-forwards the checkout and installs its pinned engine. Use `./rite setup` to verify a specific checkout without advancing it.

- **Rust apps** — Compare the app's `rust-toolchain.toml` with the [SDK pin](../rust-toolchain.toml), rebuild and replay the app's tests. The engine's Rust archives depend on the compiler and host.
- **Session clients** — Check ABI 1 and the installed `engine/include/riteui.h`. The window entry point `riteui_run_surface` requires revision 2 or later even though revision 1 also exposes ABI 1.
- **MCP clients** — Compare `./rite api schema` and rerun saved messages. For a rollback, check out the recorded SDK commit in a separate directory, run `./rite setup` there and test with the matching app revision.

## Useful areas for contributions

Reproducible [on-device measurements](../docs/renderer-performance.md#measure-a-linux-panel) on low-power ARM64 Linux boards, accessibility scenarios and upgrade reports across SDK revisions would help evaluate the preview. Please distinguish physical device results from hosted runner measurements.
