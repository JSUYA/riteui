mod catalog;
#[cfg(riteui_ai_native)]
#[path = "../../ai-native/host.rs"]
mod host;
#[cfg(not(tizen))]
mod media;
mod player;
mod ui;

use riteui::prelude::*;

const TITLE: &str = "오픈 시네마";
const W: i32 = 1440;
const H: i32 = if cfg!(tizen) { W * 9 / 16 } else { 900 };
const SIZE: (u32, u32) = if cfg!(tizen) {
    (1920, 1080)
} else {
    (W as u32, H as u32)
};

fn app(fullscreen: bool) -> App {
    let root = ui::Root {
        #[cfg(riteui_ai_native)]
        shared: Default::default(),
        #[cfg(tizen)]
        player: player::tizen::MmPlayer::open(),
    };
    ui!(App {
        root,
        size: (SIZE.0, SIZE.1),
        fullscreen: cfg!(tizen) || fullscreen,
        title: TITLE
    })
}

fn main() -> Result<(), String> {
    let flag = |name: &str| std::env::args().any(|arg| arg == name);
    if flag("--delegated") {
        #[cfg(riteui_ai_native)]
        return ui::delegated::run();
        #[cfg(not(riteui_ai_native))]
        return Err("build the delegated demo as shown in samples/ai-native/README.md".into());
    }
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
