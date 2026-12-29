use riteui::{agent::AgentUi, prelude::*};
use std::env;

#[derive(PartialEq)]
struct Reading {
    ui: AgentUi,
}

impl Component for Reading {
    fn view(&self, _: &Context) -> impl View {
        let catalog = self.ui.catalog();
        ui!(Column {
            padding: 28,
            spacing: 20,
            align: Align::Fill,
            background: Color::hex(0xf1f4f3),
            children: [
                Text {
                    text: format!("RiteUI   /   {}", catalog.widget_set().name()),
                    id: "set",
                    font_size: 16,
                    font_weight: FontWeight::SemiBold,
                    color: Color::hex(0x405652),
                },
                self.ui.surface("main"),
                Text {
                    text: format!("{} agent components", catalog.names().count()),
                    id: "count",
                    color: Color::hex(0x405652),
                    font_size: 14,
                },
            ],
        })
    }
}

fn main() -> Result<(), String> {
    let set = match env::var("RITEUI_WIDGET_SET").as_deref() {
        Ok("default") | Err(env::VarError::NotPresent) => WidgetSet::default(),
        Ok("ink") => riteui_ink::ink(),
        _ => return Err("RITEUI_WIDGET_SET must be default or ink".into()),
    };
    let ui = AgentUi::with_catalog(set.catalog(), |_| ());
    let load = |message| ui.receive(message).map_err(|issues| format!("{issues:?}"));
    load(include_str!("reading.json"))?;
    if ui.catalog().names().any(|name| name == "InkBadge") {
        load(include_str!("badge.json"))?;
    }
    let app = App::new(Reading { ui: ui.clone() })
        .widget_set(ui.catalog().widget_set())
        .title("RiteUI widget sets")
        .size(440, 500);
    if env::args().any(|a| a == "--headless") {
        app.headless().serve(Some(ui));
        return Ok(());
    }
    if env::args().any(|a| a == "--agent") {
        return app.agent(Some(ui)).run();
    }
    app.run()
}
