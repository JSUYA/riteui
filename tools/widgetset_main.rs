#[cfg(feature = "agent")]
#[derive(PartialEq)]
struct Screen(riteui::agent::AgentUi);

#[cfg(feature = "agent")]
impl Component for Screen {
    fn view(&self, _: &Context) -> impl View {
        ui!(Column {
            children: [Counter, self.0.surface("main")]
        })
    }
}

fn main() -> Result<(), String> {
    let set = widgets::widget_set();
    #[cfg(not(feature = "agent"))]
    let root = Counter;
    #[cfg(feature = "agent")]
    let ui = riteui::agent::AgentUi::with_catalog(set.catalog(), |_| ());
    #[cfg(feature = "agent")]
    let root = Screen(ui.clone());
    let app = App::new(root)
        .widget_set(set)
        .title("Counter")
        .size(320, 200)
        .icon(include_bytes!("../assets/icon.png"));
    #[cfg(feature = "agent")]
    if std::env::args().any(|a| a == "--headless") {
        app.headless().serve(Some(ui));
        return Ok(());
    }
    #[cfg(feature = "agent")]
    if std::env::args().any(|a| a == "--agent") {
        return app.agent(Some(ui)).run();
    }
    #[cfg(not(feature = "agent"))]
    if std::env::args().any(|a| a == "--headless" || a == "--agent") {
        return Err("build with --features agent".into());
    }
    app.run()
}
