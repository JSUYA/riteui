---
name: riteui
description: Build, change and verify Rust apps using RiteUI, its ui! macro, or A2UI messages. Use for RiteUI component selection, binding and layout errors, headless interaction tests and MCP screens.
---

# RiteUI

Run `./rite` from the project root. Check `./rite --help` first. If it omits `new`,
this is the agent bundle. Use A2UI messages or an installed app with `--app`.
The Rust SDK pins rustc. Keep the generated toolchain file and use high-level
properties and handlers. If available, use `./rite doctor --json` to diagnose setup
before changing app code. Follow the failing check's `fix`. The standalone SDK has no
`native-compat` feature.
In another checkout use the path to the RiteUI SDK's
`rite` executable. Use the same checkout as the app's Cargo dependency.

## Rust apps

- Use `./rite api` to list the sections for this host and `./rite api TOPIC` to read them.
  Query `./rite api Rules Button "Every component"` for the relevant contracts.
  Choose one complete set of required properties. Use only names from this API.
- For a new app, `./rite new my-app` creates the Cargo project, local skill links and a
  working `steps.json`. For an existing app preserve its structure and feature choices.
- Read state in `view`, write it in handlers. Bind inputs to `State`. Give controls and
  results stable ids. Use `key` for rows that move and `id` to target a row in tests.
- Use `./rite dev` for interactive edits. `./rite package src` explains which runtime
  features the sources use. Check the selected features before changing Cargo.toml.

## A2UI

- Read `./rite api guide` or the connected MCP server's `guide` for its actual catalog.
  `./rite api schema` describes the standard **component array** only.
- `./rite mcp` serves a headless surface named `main`. After `createSurface` send just the
  changed definitions or paths. Check unresolved ids after the last update.
  Use `./rite check --messages screen.jsonl --size 360x640` for a fresh run.

## Verify the behavior

`./rite check` builds and starts the generated Rust app without a window. With
`--json`, read stdout for the report and stderr for progress. On `build_failed`, no
UI steps have run. For build errors and `runtime_failed`, read `error`, `source` and
`fix` when available. Use `--app PATH` for a
trusted executable that serves RiteUI MCP on `--headless`. If the app has no server,
use its Rust tests with `App::headless` and `assert_eq!(app.check(), [])`.

Use `./rite check --steps steps.json --compact --json` for small results. Find ids with
`./rite tree --limit 12 --json`. Read one control with `./rite inspect --id add --json` or a subtree with
`./rite tree --id list --depth 1 --limit 12` (MCP `tree`). Use `next` as `offset`.
Prefer declared ids. Numeric `@node` handles are local to one running session.
Read `code`, `failedStep`, `completed`, `expected`, `actual` and `source` on failure.
For layout issues inspect `bounds` and `fix`. For A2UI inspect `path` and `hint` in
`issues[]` or `messages[].error`. Adapt example values to the app before retrying.
Put a precondition and the intended
result around the action. For example, the starter accepts these MCP `act` arguments
with `./rite check --steps steps.json --json`.

```json
{"steps":[{"expect":{"id":"count","name":"0"}},{"click":"add"},{"expect":{"id":"count","name":"1"}}]}
```

Use `name` for label text, `value` for inputs, and `present`, `checked` or `enabled`
for booleans. Wait explicitly for timers. Fix the first failed step or layout issue,
then verify the original scenario. Each CLI check starts fresh, but effects outside the
app can persist. Inspect completed steps before repeating any external action.

## Rendered checks

Use MCP `capabilities` or `./rite capabilities --render --json` to see supported tools.
For A2UI, start `./rite mcp --render`. For a Rust app, run its binary with `--agent`.
Use structured results when supported. CLI commands below start fresh, offscreen by default.

- Replay `{"steps":[{"hover":"add"},{"press":"add"},{"release":"add"}]}` with
  `./rite check --render --steps pointer.json --compact --json`. Check `inputs` and
  the resulting state. Use `click` for accessibility activation. Keep a drag or press
  and release in one call. Coordinates are logical window pixels.
- Capture only the relevant area with `./rite screenshot --id add --output button.png`.
  Check `partial`, `masked` and `frameInfo` before comparing. MCP returns image content.
- Inspect motion with `./rite timeline --steps tap.json --frames 0,50,160 --id add --json`.
  Add `--output frames` only if you need the images. Use `snapshot --output base` and
  `diff --baseline base --output actual` with matching steps. Preserve existing baselines.
- Measure a repeatable scenario with `./rite profile --release --steps steps.json --json`.
  Keep screenshots separate. Use `--components` or `--id` to isolate expensive views.
  Submission intervals describe the app's work and scheduling. See `docs/rite-cli.md`.
