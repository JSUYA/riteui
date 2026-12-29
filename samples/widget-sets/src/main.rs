use riteui::{agent::AgentUi, prelude::*};
use std::env;

#[cfg(not(any(feature = "standard", feature = "ink-controls")))]
compile_error!("Select --features standard, ink or ink-controls");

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
    let selection = match env::var("RITEUI_WIDGET_SET") {
        Ok(name) => name,
        Err(env::VarError::NotPresent) if cfg!(feature = "standard") => "default".into(),
        Err(env::VarError::NotPresent) => "ink".into(),
        Err(e) => return Err(e.to_string()),
    };
    let set: WidgetSet = match selection.as_str() {
        #[cfg(feature = "standard")]
        "default" => riteui_default::widget_set(),
        #[cfg(feature = "ink-controls")]
        "ink" => riteui_ink::widget_set(),
        _ => return Err(format!("widget set '{selection}' is not in this build")),
    };
    let ui = AgentUi::with_catalog(set.catalog(), |_| ());
    let load = |message| ui.receive(message).map_err(|issues| format!("{issues:?}"));
    load(include_str!("reading.json"))?;
    #[cfg(feature = "ink")]
    if selection == "ink" {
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
