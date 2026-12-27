mod catalog;
mod media;
mod player;
mod ui;

use riteui::prelude::*;

const TITLE: &str = "오픈 시네마";
const W: i32 = 1440;
const H: i32 = 900;

fn app(fullscreen: bool) -> App {
    ui!(App {
        root: ui::Root,
        size: (W as u32, H as u32),
        fullscreen,
        title: TITLE
    })
}

fn main() -> Result<(), String> {
    let flag = |name: &str| std::env::args().any(|arg| arg == name);
    let app = app(flag("--fullscreen"));
    if flag("--headless") {
        #[cfg(feature = "agent")]
        {
            app.headless().serve(None);
            return Ok(());
        }
        #[cfg(not(feature = "agent"))]
        return Err("build with --features agent for --headless".into());
    }
    #[cfg(feature = "agent")]
    if flag("--agent") {
        return app.agent(None).run();
    }
    app.run()
}

#[cfg(test)]
mod tests;
