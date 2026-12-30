//! Ink can be linked without the demo or the default widget library.
use riteui::{App, WidgetSet};

macro_rules! widgets {
    ($($(#[$feature:meta])? [$($name:ident),+]),+ $(,)?) => {
        $($(#[$feature])? pub use riteui::{$($name),+};)+
        #[cfg(feature = "agent")]
        fn select(catalog: riteui::agent::Catalog) -> riteui::agent::Catalog {
            let mut names = Vec::new();
            $($(#[$feature])? names.extend([$(stringify!($name)),+]);)+
            catalog.only(&names)
        }
    };
}

widgets! {
    [Column, Row, Text],
    #[cfg(feature = "layout")] [Flex, Grid, ZStack],
    #[cfg(feature = "button")] [Button],
    #[cfg(feature = "icon-button")] [IconButton],
    #[cfg(feature = "switch")] [Switch],
    #[cfg(feature = "progress")] [ProgressIndicator],
    #[cfg(feature = "input")] [TextField, TextEditor],
    #[cfg(feature = "collections")] [List, Section, ScrollView, PageView, NavigationStack],
    #[cfg(feature = "dialogs")] [Dialog, AlertDialog, Toast],
    #[cfg(feature = "image")] [Image, AnimatedImage],
    #[cfg(feature = "media")] [GlSurface, AppWidget, VideoPlayer, MediaSurface],
    #[cfg(feature = "webview")] [WebView],
    #[cfg(feature = "canvas")] [Canvas],
    #[cfg(feature = "chart")] [Chart],
    #[cfg(feature = "choices")] [Checkbox, Radio, RadioGroup],
    #[cfg(feature = "markdown")] [Markdown],
    #[cfg(feature = "lottie")] [Lottie],
}

pub const INK: u32 = 0x153933;
pub const JADE: u32 = 0x007862;
pub const MINT: u32 = 0xcdf2e4;
pub const PAPER: u32 = 0xeffaf5;

#[cfg(any(
    feature = "button",
    feature = "icon-button",
    feature = "switch",
    feature = "progress",
    feature = "choices",
    feature = "dialogs"
))]
use riteui::Color;
#[cfg(feature = "progress")]
use riteui::ProgressIndicatorStyle;
#[cfg(feature = "switch")]
use riteui::SwitchStyle;
#[cfg(feature = "button")]
use riteui::{ButtonStyle, CornerRadiusPolicy};

#[cfg(feature = "badge")]
mod badge;
#[cfg(feature = "badge")]
pub use badge::InkBadge;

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
    #[cfg(feature = "icon-button")]
    let app = app.style(riteui::IconButtonStyle::default_key(), |_| {
        Some(
            riteui::IconButtonStyle::default_preset()
                .configure()
                .icon_color(Color::hex(JADE))
                .build(),
        )
    });
    #[cfg(feature = "choices")]
    let app = app
        .style(riteui::CheckboxStyle::default_key(), |_| {
            Some(
                riteui::CheckboxStyle::default_preset()
                    .configure()
                    .selected_icon_color(Color::hex(JADE))
                    .text_color(Color::hex(INK))
                    .build(),
            )
        })
        .style(riteui::RadioStyle::default_key(), |_| {
            Some(
                riteui::RadioStyle::default_preset()
                    .configure()
                    .selected_icon_color(Color::hex(JADE))
                    .build(),
            )
        });
    #[cfg(feature = "dialogs")]
    let app = app
        .style(riteui::DialogStyle::default_key(), |_| {
            Some(
                riteui::DialogStyle::default_preset()
                    .configure()
                    .background_color(Color::hex(PAPER))
                    .corner_radius([12.; 4])
                    .ok()?
                    .build(),
            )
        })
        .style(riteui::AlertDialogStyle::default_key(), |_| {
            Some(
                riteui::AlertDialogStyle::default_preset()
                    .configure()
                    .title_text_color(Color::hex(INK))
                    .message_text_color(Color::hex(JADE))
                    .build(),
            )
        })
        .style(riteui::ToastStyle::default_key(), |_| {
            Some(
                riteui::ToastStyle::default_preset()
                    .configure()
                    .background_color(Color::hex(INK))
                    .text_color(Color::hex(MINT))
                    .corner_radius([8.; 4])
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
        let catalog = select(catalog).styled(&[
            "Button",
            "IconButton",
            "Switch",
            "ProgressIndicator",
            "Checkbox",
            "RadioGroup",
            "Dialog",
        ]);
        #[cfg(feature = "badge")]
        let catalog = catalog.with(riteui::agent::Entry::of::<InkBadge>());
        catalog
    });
    set
}
