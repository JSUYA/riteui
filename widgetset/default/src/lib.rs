//! Standard controls. The selected Rust exports and the agent allowlist come from the same list.
use riteui::WidgetSet;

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
    [Column, Row, Text, Flex, Grid, ZStack],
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

pub fn widget_set() -> WidgetSet {
    let set = WidgetSet::new("default", |app| app);
    #[cfg(feature = "agent")]
    let set = set.with_catalog(select);
    set
}
