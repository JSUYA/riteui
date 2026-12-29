//! An application can depend on this crate and use Ink without the demo.
use riteui::{ButtonStyle, CornerRadiusPolicy, ProgressIndicatorStyle, SwitchStyle, prelude::*};

const INK: u32 = 0x153933;
const JADE: u32 = 0x007862;

/// Dark, square buttons and a jade accent for state and progress.
pub fn ink() -> WidgetSet {
    let set = WidgetSet::new("ink", |app| {
        app.style(ButtonStyle::default_key(), |_| {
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
        })
        .style(SwitchStyle::default_key(), |_| {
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
        })
        .style(ProgressIndicatorStyle::default_key(), |_| {
            Some(
                ProgressIndicatorStyle::default_preset()
                    .configure()
                    .track_color(Color::hex(0xdcece5))
                    .trail_color(Color::hex(JADE))
                    .track_thickness(6.)
                    .ok()?
                    .build(),
            )
        })
    });
    #[cfg(feature = "agent")]
    let set = set.with_catalog(|catalog| {
        catalog
            .styled(&["Button", "Switch", "ProgressIndicator"])
            .with(riteui::agent::Entry::of::<InkBadge>())
    });
    set
}

/// A short status label on a mint background.
#[derive(PartialEq)]
#[cfg_attr(feature = "agent", derive(riteui::agent::Contract))]
pub struct InkBadge {
    pub text: String,
}

impl Component for InkBadge {
    fn view(&self, _: &Context) -> impl View {
        ui!(Text {
            text: &self.text,
            font_size: 14,
            font_weight: FontWeight::SemiBold,
            color: Color::hex(INK),
            background: Color::hex(0xcdf2e4),
            padding: (6, 12),
            corner_radius: 6,
        })
    }
}
