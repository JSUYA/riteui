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
    let app = App::new(Counter).widget_set(set);
    #[cfg(feature = "agent")]
    let ui = riteui::agent::AgentUi::with_catalog(set.try_catalog()?, |_| ());
    #[cfg(feature = "agent")]
    let app = ui.app(Screen(ui.clone()));
    let app = app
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
