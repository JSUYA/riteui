mod demos;
mod detail;
mod gallery;

use detail::EventLog;
use riteui::{DialogContainerStyle, prelude::*};
use std::time::Duration;

const SIZE: (u32, u32) = if cfg!(tizen) {
    (1920, 1080)
} else {
    (1360, 900)
};
// Let the last row scroll past the Tizen emulator's navigation buttons.
const BOTTOM_INSET: i32 = if cfg!(tizen) { 100 } else { 0 };
const INK: u32 = 0x1b2035;
const MUTED: u32 = 0x60697e;
const LINE: u32 = 0xe4e6ef;
const PRIMARY: u32 = 0x6446de;
const LILAC: u32 = 0xeeeaff;
const PAPER: u32 = 0xf7f8fc;
const WHITE: u32 = 0xffffff;

fn asset(file: &str) -> String {
    #[cfg(tizen)]
    return std::env::current_exe()
        .expect("app executable")
        .with_file_name("../res/assets")
        .join(file)
        .to_string_lossy()
        .into_owned();
    #[cfg(not(tizen))]
    {
        static ASSETS: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
        let base = ASSETS.get_or_init(|| {
            std::env::current_exe()
                .ok()
                .map(|exe| exe.with_file_name("assets"))
                .filter(|dir| dir.join("banner.svg").is_file())
                .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets"))
        });
        base.join(file).to_string_lossy().into_owned()
    }
}

fn label(text: impl ToString, size: i32, color: u32) -> Text {
    Text::new(text)
        .font_size(size)
        .color(Color::hex(color))
        .vertical_text_align(TextAlign::Center)
}

fn title(text: impl ToString, size: i32) -> Text {
    label(text, size, INK).font_weight(FontWeight::Bold)
}

fn image_asset(name: &str, w: i32, h: i32) -> Image {
    Image::new(asset(&format!("{name}.svg")))
        .width(w)
        .height(h)
        .decode_size(w * 2, h * 2)
        .fit(FittingMode::Fit)
        .load_synchronously(true)
        .release_policy(riteui::ReleasePolicy::Never)
        .accessible_hidden(true)
}

fn icon(name: &str, color: u32) -> Image {
    image_asset(&format!("icons/{name}"), 20, 20).tint(Color::hex(color))
}

fn button_style(background: u32, radius: f32) -> std::rc::Rc<riteui::ButtonStyle> {
    riteui::ButtonStyle::default_preset()
        .configure()
        .corner_radius_policy(riteui::CornerRadiusPolicy::Absolute)
        .corner_radius(radius)
        .unwrap()
        .background_color(Color::hex(background))
        .build()
        .unwrap()
}

fn action(
    id: impl Into<String>,
    text: &str,
    background: u32,
    click: impl Fn() + 'static,
) -> Button {
    Button::new(text)
        .id(id)
        .on_click(click)
        .height(36)
        .padding((0, 12))
        .font_size(15)
        .color(Color::hex(INK))
        .style(button_style(background, 10.))
}

fn tool(id: &str, glyph: &str, name: &str, active: bool, click: impl Fn() + 'static) -> IconButton {
    IconButton::new(asset(&format!("icons/{glyph}.svg")))
        .id(id)
        .accessible_label(name)
        .on_click(click)
        .width(36)
        .height(36)
        .icon_width(20)
        .icon_height(20)
        .padding(8)
        .corner_radius(10)
        .background(Color::hex(if active { LILAC } else { WHITE }))
        .icon_color(Color::hex(if active { PRIMARY } else { MUTED }))
}

fn button(id: &str, text: &str, click: impl Fn() + 'static) -> Button {
    Button::new(text)
        .id(id)
        .on_click(click)
        .font_size(15)
        .height(42)
        .padding((0, 18))
        .style(button_style(PRIMARY, 12.))
}

fn app() -> App {
    demos::application()
        // Keep the dimming layer without blurring the full Retina surface on every frame.
        .style(DialogContainerStyle::default_key(), |_| {
            Some(
                DialogContainerStyle::default_preset()
                    .configure()
                    .scrim_blur_radius(0.)
                    .unwrap()
                    .build(),
            )
        })
        .title("RiteUI Gallery")
        .size(SIZE.0, SIZE.1)
}

fn main() -> Result<(), String> {
    let app = app();
    let flag = |name: &str| std::env::args().any(|arg| arg == name);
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
    if cfg!(tizen) || flag("--fullscreen") {
        app.fullscreen()
    } else {
        app
    }
    .run()
}

#[cfg(test)]
mod tests;
