//! The counter project created by `rite new`.
//! With `--features agent`, pass `--headless` to expose it over MCP.
use riteui::prelude::*;

#[derive(PartialEq)]
struct Counter;

impl Component for Counter {
    fn view(&self, cx: &Context) -> impl View {
        let count = cx.state(|| 0);
        ui!(Column {
            padding: 24,
            spacing: 12,
            children: [
                Text { text: count, font_size: 32, id: "count" },
                Button {
                    text: "Add",
                    id: "add",
                    on_click: move || count.update(|n| *n += 1)
                },
            ],
        })
    }
}

fn main() -> Result<(), String> {
    let app = ui!(App {
        root: Counter,
        title: "Counter",
        size: (320, 200),
        icon: include_bytes!("../assets/icon.png"),
    });
    if std::env::args().any(|a| a == "--headless") {
        #[cfg(feature = "agent")]
        {
            app.headless().serve(None);
            return Ok(());
        }
        #[cfg(not(feature = "agent"))]
        return Err("build with --features agent for --headless".into());
    }
    #[cfg(feature = "agent")]
    if std::env::args().any(|a| a == "--agent") {
        return app.agent(None).run();
    }
    app.run()
}
