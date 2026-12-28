mod api;
mod assistant;
mod demo;
#[cfg(riteui_ai_native)]
#[path = "../../ai-native/host.rs"]
mod host;
mod model;
mod ui;

use riteui::prelude::*;

const SIZE: (u32, u32) = (1920, if cfg!(tizen) { 1080 } else { 1280 });

fn app(fullscreen: bool, audio_output: bool) -> App {
    let root = ui::Root {
        audio_output,
        #[cfg(riteui_ai_native)]
        shared: Default::default(),
    };
    ui!(App {
        root,
        title: "Homi  ·  우리 집",
        size: (SIZE.0, SIZE.1),
        fullscreen: cfg!(tizen) || fullscreen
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
    if flag("--headless") {
        #[cfg(feature = "agent")]
        {
            app(false, false).headless().serve(None);
            return Ok(());
        }
        #[cfg(not(feature = "agent"))]
        return Err("build with --features agent for --headless".into());
    }
    let app = app(flag("--fullscreen"), true);
    if flag("--agent") {
        #[cfg(feature = "agent")]
        {
            if std::env::var_os("RITEUI_AGENT_FIXED").is_some() {
                fastrand::seed(1);
            }
            return app.agent(None).run();
        }
        #[cfg(not(feature = "agent"))]
        return Err("build with --features agent for --agent".into());
    }
    app.run()
}

#[cfg(test)]
mod tests;
