//! An example MCP host. The CLI ships the precompiled engine host.
use riteui::{App, agent::AgentUi};

fn main() -> Result<(), String> {
    let size = std::env::args().nth(1).unwrap_or_else(|| "480x640".into());
    let (width, height) = size
        .split_once('x')
        .and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)))
        .filter(|&(w, h)| w > 0 && h > 0)
        .ok_or("expected a positive size such as 480x640")?;
    let ui = AgentUi::new(|_| ());
    let app = App::new(ui.surface("main")).size(width, height);
    #[cfg(feature = "window")]
    if std::env::args().any(|a| a == "--agent") {
        return app.agent(Some(ui)).run();
    }
    app.headless().serve(Some(ui));
    Ok(())
}
