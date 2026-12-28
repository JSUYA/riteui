# Testing UI behavior with an agent

**English** · [한국어](agent-contracts.ko.md)

Store preconditions and expected results in the same scenario so developers and agents can repeat the same checks. These examples use the [RiteUI CLI](rite-cli.md) and the app's MCP server over stdio.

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
- Earlier actions may already have had external effects. Each `check` starts a fresh process. Confirm what happened before repeating a save or send.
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
