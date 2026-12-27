//! An application that a language model can extend and use.
//!
//! `cargo run -p riteui --features agent --example agent` opens a window whose lower part belongs to
//! the agent. The program that started it speaks MCP on the standard input and output; add
//! `--headless` to do the same without a screen:
//!
//! ```sh
//! claude mcp add riteui-example -- target/debug/examples/agent --headless
//! ```
use riteui::{agent::AgentUi, prelude::*};

#[derive(PartialEq)]
struct Desk {
    ui: AgentUi,
}

impl Component for Desk {
    fn view(&self, cx: &Context) -> impl View {
        let note = cx.state(String::new);
        ui!(Column {
            padding: 24,
            spacing: 16,
            align: Align::Fill,
            children: [
                Text { text: "Desk", font_size: 28 },
                TextField { value: note, placeholder: "Note", id: "note" },
                Place { child: self.ui.surface("main"), weight: 1 },
            ],
        })
    }
}

fn main() -> Result<(), String> {
    let ui = AgentUi::new(|_| ());
    let app = ui!(App {
        root: Desk { ui: ui.clone() },
        title: "Desk",
        size: (480, 640)
    });
    if std::env::args().any(|a| a == "--headless") {
        app.headless().serve(Some(ui));
        return Ok(());
    }
    app.agent(Some(ui)).run()
}
