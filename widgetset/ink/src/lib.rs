//! Ink can be linked without the demo or the default widget library.
#[cfg(feature = "button")]
pub use riteui::Button;
#[cfg(any(feature = "button", feature = "progress", feature = "switch"))]
use riteui::Color;
#[cfg(feature = "progress")]
pub use riteui::ProgressIndicator;
#[cfg(feature = "progress")]
use riteui::ProgressIndicatorStyle;
#[cfg(feature = "switch")]
pub use riteui::Switch;
#[cfg(feature = "switch")]
use riteui::SwitchStyle;
use riteui::{App, WidgetSet};
#[cfg(feature = "button")]
use riteui::{ButtonStyle, CornerRadiusPolicy};
pub use riteui::{Column, Row, Text};

#[cfg(feature = "badge")]
mod badge;
#[cfg(feature = "badge")]
pub use badge::InkBadge;

#[cfg(any(feature = "badge", feature = "button"))]
const INK: u32 = 0x153933;
#[cfg(any(feature = "progress", feature = "switch"))]
const JADE: u32 = 0x007862;

fn install(app: App) -> App {
    #[cfg(feature = "button")]
    let app = app.style(ButtonStyle::default_key(), |_| {
        Some(
            ButtonStyle::default_preset()
                .configure()
                .background_color(Color::hex(INK))
                .text_color(Color::hex(0xffffff))
                .corner_radius_policy(CornerRadiusPolicy::Absolute)
                .corner_radius(8.)
                .ok()?
                .minimum_height(52.)
                .ok()?
                .build()
                .ok()?,
        )
    });
    #[cfg(feature = "switch")]
    let app = app.style(SwitchStyle::default_key(), |_| {
        Some(
            SwitchStyle::default_preset()
                .configure()
                .track_colors(Color::hex(0x687d78), Color::hex(JADE))
                .thumb_color(Color::hex(0xffffff))
                .track_size(48., 28.)
                .ok()?
                .build()
                .ok()?,
        )
    });
    #[cfg(feature = "progress")]
    let app = app.style(ProgressIndicatorStyle::default_key(), |_| {
        Some(
            ProgressIndicatorStyle::default_preset()
                .configure()
                .track_color(Color::hex(0xdcece5))
                .trail_color(Color::hex(JADE))
                .track_thickness(6.)
                .ok()?
                .build(),
        )
    });
    app
}

pub fn widget_set() -> WidgetSet {
    let set = WidgetSet::new("ink", install);
    #[cfg(feature = "agent")]
    let set = set.with_catalog(|catalog| {
        let styled = &[
            #[cfg(feature = "button")]
            "Button",
            #[cfg(feature = "switch")]
            "Switch",
            #[cfg(feature = "progress")]
            "ProgressIndicator",
        ];
        #[cfg(not(feature = "standard"))]
        let catalog = catalog.only(&[&["Column", "Row", "Text"][..], styled].concat());
        let catalog = catalog.styled(styled);
        #[cfg(feature = "badge")]
        let catalog = catalog.with(riteui::agent::Entry::of::<InkBadge>());
        catalog
    });
    set
}
