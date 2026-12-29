# Testing UI behavior and delegating actions to agents

**English** · [한국어](agent-contracts.ko.md)

Store preconditions and expected results in the same scenario so developers and agents can repeat the same checks. These examples use the [RiteUI CLI](rite-cli.md) and the app's MCP server over stdio.

## Choosing a mode

An agent connects over stdio MCP to an app or the [built-in A2UI host](../app/examples/surface.rs). The client chooses the model and task. The app flags below are entry points implemented by the corresponding samples.

| Goal | Start with | What to inspect |
| --- | --- | --- |
| Test app state without a window | Counter with `--headless` | Summarize the screen with `observe`, read nodes with `tree`, interact with `act` and find layout issues with `check`. |
| Build a screen without compiling Rust | `./rite mcp` | Read `guide` and send A2UI messages to the `main` surface with `render`. |
| Test pointer hits and pixels | Counter with `--agent` or `./rite mcp --render` | Use pointer input, `screenshot`, `snapshot`, `diff`, `timeline` and `profile`. |
| Delegate specific actions | [v3 demos](../samples/ai-native/README.md) with `--delegated` | Request actions within the host's grant and check the outcome. Homi offers `render`. Open Cinema omits it. |

Start with `tools/list` for the argument schemas and `capabilities` for the current mode and tools. Both delegated demos omit `profile` and return `permission_denied` if called directly. Clicking by ID in `act` requires `ui.self`. Pointer input also requires `input.inject`. The host policy checks individual targets.

## A reproducible workflow

1. Find properties and callbacks in the [public API](../app/llms.txt). Assign distinct `id` values to the control and the element that displays the result.
2. In the app directory, find IDs with `./rite tree --limit 12 --json`. If you know the ID, read just that node with `./rite inspect --id count --json`.
3. Use `expect` to check the initial state and the outcome. Add `--compact` to omit the full screen on success.

Try this in a [new counter app](../README.md#quick-start). You can also pass the JSON on stdin directly to MCP's `act` tool.

```sh
./rite check --steps - --compact --json <<'JSON'
{"steps":[
  {"expect":{"id":"count","name":"0"}},
  {"click":"add"},
  {"expect":{"id":"count","name":"1"}}
]}
JSON
```

On success, `act` reports `completed` as 3 and `expectations` as 2. `click` invokes the accessibility action. To test overlapping controls, hover, pressed states, or the release position, use [pointer input in rendering mode](rite-cli.md#test-pointer-input).

## Choosing what to check

| Condition | What it reads |
| --- | --- |
| `name` | Name or label exposed to a screen reader |
| `value` | Accessible value of an input control. Only masked values are compared for passwords. |
| `enabled` | Whether the control is enabled |
| `checked` | Whether a switch or checkbox is selected |
| `present` | Whether the ID exists in the current accessibility tree |

Check one condition per step. An open modal removes background controls from the set of targets. Virtual lists omit rows they haven't created yet. An absent row (`present: false`) alone cannot prove the underlying record was deleted.

## Diagnosing a failure

- The app validates step syntax before acting. A failed expectation stops the remaining steps. `failedStep` counts from 1 and `completed` counts finished steps.
- For duplicate targets, inspect `candidates` and give each target a unique ID. For a mismatch, check `field`, `expected`, `actual`, and the source location. Password errors omit the compared values.
- Earlier actions may already have had external effects. Each `./rite check` starts a fresh process. Confirm what happened before repeating a save or send.
- Use the [timeline](rite-cli.md#inspect-a-transition) to check positions during a transition and [visual diffs](rite-cli.md#compare-screenshots) to compare pixels. Captures can contain plain text and information visible in images.

## Rust tests and message-driven screens

App tests express the same condition as `Act::Expect("count".into(), Expect::Name("1".into()))`. Use `Expect::Value` for editable fields such as `note` in the [input example](../app/examples/agent.rs).

[A2UI messages](../app/agent-guide.md) reference children by ID starting at `root`. Once all fragments arrive, call `check` to find missing references and supply them with `updateComponents`. `updateDataModel` requires both `path` and `value`. An empty path replaces the whole model. An explicit `null` deletes a value.

In Rust, `AgentUi::unresolved()` finds unresolved references and `Harness::check()` detects layout and accessibility problems. Use `#[derive(Contract)]` to generate catalog entries from fields on custom components. The app's registered components can differ from the [default catalog](../app/agent-catalog.json).

## Custom validation

The catalog checks field names, types and required values. Add a domain rule to an entry when the type alone cannot express it. For example, a rating must be an integer from 0 to 5.

```rust
let rating = Entry::of::<Rating>().validate(|name, value| {
    if name == "stars" && !value.as_u64().is_some_and(|n| n <= 5) {
        return Err(("expected 0 to 5 whole stars", r#"use "stars": 3"#));
    }
    Ok(())
});
let catalog = Catalog::standard().with(rating);
```

An invalid literal rejects the message and preserves the current screen. If a binding later resolves to an invalid rating, the component waits for corrected data. The agent gets the field path, problem and hint in `messages[].error`.

Run the [agent regression tests](../app/tests/agent.rs) from the repository root. They cover missing references, rejected edits, stopping on a failed expectation and the rating rule above.

```sh
cargo test --locked -p riteui --features agent --test agent
```

## Delegating actions in a running app

The **v3 preview** requires a matching Rust SDK and an app that enables delegation. The r2 engine currently installed by `./rite setup` predates these APIs. In the v3 SDK, run `./rite api PolicyGate Lease PiP Contract` for the relevant interfaces.

### Verify the outcome in Homi

[Build the demos](../samples/ai-native/README.md) and connect to `iot-home --delegated`. Send these MCP `tools/call` requests in order in one session. Replace `264` with the `structuredContent.window` value from the first response.

| name | arguments | Expected outcome |
| --- | --- | --- |
| `present` | `{"role":"assistant","action":"open"}` | The host adjusts the window to fit and returns its `bounds` and ID. |
| `tree` | `{"id":"power-1","depth":0}` | The dashboard lamp reports `checked: true`. |
| `act` | `{"window":264,"steps":[{"click":"lamp-toggle"}]}` | The assistant window turns off the lamp. |
| `act` | `{"steps":[{"expect":{"id":"power-1","checked":false}}]}` | The expectation passes on the dashboard, confirming the shared state changed. |
| `act` | `{"steps":[{"click":"power-2"}]}` | The air conditioner request returns `permission_denied` and the switch stays on. |
| `present` | `{"role":"assistant","action":"close","window":264}` | Looking up the closed ID returns `unknown_window`. |

Omitting `window` targets the dashboard for `tree` and `act`. A request to click the lock ID `power-7` stops with `confirmation_required` before target lookup. The demo neither opens a consent dialog nor unlocks the door for this request. Homi uses simulated devices.

### Lifetime of suggestions and windows

The `lease` tool requires `ui.overlay`. Set `ttlMs` to 1–60,000 milliseconds. Send `value: null` for the same target and property to release it early.

- **Suggestions and edits** — Data suggestions also require `ui.render`. In Homi, a value typed while a suggestion is displayed at `/text` on the `note` surface survives release. For documents that reorder lists, use `AgentUi::replace_document_preserving_edits`. An edit follows an item only if its string or numeric `id` is unique in both lists and the value type still matches.
- **Visual effects** — Both demos dim a region with `dim`. After release or expiry, `diff` checks that zero pixels differ from the baseline.
- **Window selection** — `App::presentation` registers one window per role. Open Cinema uses `App::presentations` to allow two PiP windows. A third request returns `presentation_limit`. Closing without an ID while both are open returns `window_required`. Both demos use `LocalDisplay` to fit windows to an app-defined work area. This grants no OS privileges over other apps' windows.
- **Concurrent requests** — Host priority determines which override applies to the same element’s `bounds` or the same data path. Releasing the highest priority suggestion reveals the next one still in effect.
- **Audio** — Apps with an `AudioService` and an additional `media.session` grant can use `duck` to lower a session's volume temporarily. The demo clips are silent.
- **Revocation** — Expiry or revocation clears the connection's temporary effects and closes its auxiliary windows. Completed app commands still stand. For example, releasing a suggestion leaves the lamp off.

### Host responsibilities in production

The [demo policy](../samples/ai-native/host.rs) grants five minutes of access to the launching process. A production host authenticates the caller, issues an `InvocationContext` and passes it to `App::delegated_agent`. Check the target and action in `PolicyGate::verify`. When conditions change, update the state read by `active` and call `Revocation::notify()` to wake pending requests. The host handles consent and authorizes the final command. [Homi's command handler](../samples/iot-home/src/ui/delegated.rs) checks the caller through `InvocationContext::current()`.

Components using `#[derive(Contract)]` can require an additional capability such as `#[contract(Overlay)]`. A caller with only the render capability cannot create that component. Screen capture requires a separate `screen.capture` grant. The [demo checks](../samples/ai-native/verify.py) compare advertised tools with actual permissions.
