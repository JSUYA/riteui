use riteui::{agent::AgentUi, prelude::*};
use std::env;

#[cfg(any(feature = "standard", feature = "ink"))]
mod gallery;
#[cfg(feature = "standard")]
use riteui_default as selected;
#[cfg(all(feature = "ink-controls", not(feature = "standard")))]
use riteui_ink as selected;

#[cfg(all(feature = "standard", feature = "ink-controls"))]
compile_error!("Choose one widget set. For Ink use --no-default-features --features ink");
#[cfg(not(any(feature = "standard", feature = "ink-controls")))]
compile_error!("Select --features standard, ink or ink-controls");

const SIZE: (u32, u32) = if cfg!(tizen) {
    (1920, 1080)
} else {
    (1500, 940)
};
#[cfg(feature = "standard")]
const TEXT: u32 = 0x20354c;
#[cfg(feature = "standard")]
const ACCENT: u32 = 0x2658be;
#[cfg(all(feature = "ink-controls", not(feature = "standard")))]
use selected::{INK as TEXT, JADE as ACCENT, PAPER};

const FULL: bool = cfg!(any(feature = "standard", feature = "ink"));
#[cfg(feature = "standard")]
const PAPER: u32 = 0xf0f4fa;
const COLUMNS: usize = if FULL { 7 } else { 3 };

fn label(text: impl ToString, size: i32, color: u32) -> Text {
    Text::new(text)
        .font_size(size)
        .font_weight(FontWeight::SemiBold)
        .color(Color::hex(color))
}

fn block(i: usize, width: i32, height: i32) -> Row {
    Row::new()
        .width(width)
        .height(height)
        .corner_radius(6)
        .background(Color::hex([ACCENT, 0x49b8ac, 0xffb55d][i % 3]))
}

fn tile(name: &'static str, body: impl View) -> Column {
    Column::new()
        .id(format!("tile-{name}"))
        .weight(1)
        .align(Align::Fill)
        .background(Color::hex(0xffffff))
        .corner_radius(16)
        .padding(12)
        .spacing(6)
        .child(label(name, if FULL { 17 } else { 22 }, TEXT).text_align(TextAlign::Center))
        .child(
            Row::new()
                .weight(1)
                .align(Align::Center)
                .child(Row::new().weight(1))
                .child(body)
                .child(Row::new().weight(1)),
        )
}

#[derive(PartialEq)]
struct Gallery {
    ui: AgentUi,
    #[cfg(any(feature = "standard", feature = "ink"))]
    host: gallery::hosts::Sandbox,
}

impl Component for Gallery {
    fn view(&self, cx: &Context) -> impl View {
        let reminder = cx.state(|| true);
        let saved = cx.state(|| false);
        let mut actions = Column::new().align(Align::Center).spacing(4).child(
            Button::new("Save changes")
                .id("save")
                .on_click(move || saved.set(true)),
        );
        if saved.get() {
            actions = actions.child(label("Saved", 15, ACCENT).id("status"));
        }
        let scale = if FULL { 1 } else { 2 };
        let tiles = vec![
            tile(
                "Column",
                Column::new()
                    .spacing(5)
                    .children((0..3).map(|i| block(i, (70 + i as i32 * 30) * scale, 22 * scale))),
            ),
            tile(
                "Row",
                Row::new()
                    .spacing(5)
                    .align(Align::Center)
                    .children((0..3).map(|i| block(i, 36 * scale, (44 + i as i32 * 16) * scale))),
            ),
            #[cfg(not(feature = "ink"))]
            tile("Text", self.ui.surface("main")),
            #[cfg(feature = "ink")]
            tile("Text", label("RiteUI", 30, TEXT)),
            tile("Button", actions),
            tile(
                "Switch",
                Switch::new(reminder)
                    .id("reminder")
                    .accessible_label("Daily reminder")
                    .on_change(move |_| saved.set(false)),
            ),
            tile(
                "ProgressIndicator",
                ProgressIndicator::new(0.6)
                    .id("progress")
                    .width(148 * scale)
                    .accessible_label("Weekly progress"),
            ),
        ];
        #[cfg(any(feature = "standard", feature = "ink"))]
        let tiles = {
            let mut tiles = tiles;
            gallery::append(&mut tiles, cx, &self.host);
            #[cfg(feature = "ink")]
            tiles.push(tile("InkBadge", self.ui.surface("main")));
            tiles
        };

        let catalog = self.ui.catalog();
        let mut screen = Column::new()
            .width(Fill)
            .height(Fill)
            .align(Align::Fill)
            .padding(if cfg!(tizen) {
                (28, 40, 104, 40)
            } else {
                (20, 24, 24, 24)
            })
            .spacing(14)
            .background(Color::hex(PAPER))
            .child(
                Row::new()
                    .align(Align::Center)
                    .spacing(14)
                    .child(label("RiteUI", 32, ACCENT))
                    .child(label(format!("/  {}", catalog.widget_set().name()), 32, TEXT).id("set"))
                    .child(Row::new().weight(1))
                    .child(label(format!("{} widgets", tiles.len()), 20, ACCENT).id("count"))
                    .child(label(
                        format!("{} Agent components", catalog.names().count()),
                        17,
                        0x526679,
                    )),
            );
        let mut tiles = tiles.into_iter();
        while tiles.len() > 0 {
            // Preserve the same positions when the last cell has no badge.
            let empty = COLUMNS.saturating_sub(tiles.len());
            screen = screen.child(
                Row::new()
                    .weight(1)
                    .align(Align::Fill)
                    .spacing(14)
                    .children(tiles.by_ref().take(COLUMNS))
                    .children((0..empty).map(|_| Row::new().weight(1))),
            );
        }
        screen
    }
}

fn main() -> Result<(), String> {
    let ui = AgentUi::with_catalog(selected::widget_set().try_catalog()?, |_| ());
    let load = |message| ui.receive(message).map_err(|issues| format!("{issues:?}"));
    load(include_str!("reading.json"))?;
    #[cfg(feature = "ink")]
    load(include_str!("badge.json"))?;
    #[cfg(any(feature = "standard", feature = "ink"))]
    let host = gallery::hosts::Sandbox::default();
    let app = ui
        .app(Gallery {
            ui: ui.clone(),
            #[cfg(any(feature = "standard", feature = "ink"))]
            host: host.clone(),
        })
        .title("RiteUI widget sets")
        .size(SIZE.0, SIZE.1);
    #[cfg(any(feature = "standard", feature = "ink"))]
    let app = app
        .widget_host(std::rc::Rc::new(host.clone()))
        .web_engine(std::rc::Rc::new(host));
    #[cfg(tizen)]
    let app = app.fullscreen();
    if env::args().any(|a| a == "--headless") {
        app.headless().serve(Some(ui));
        return Ok(());
    }
    if env::args().any(|a| a == "--agent") {
        return app.agent(Some(ui)).run();
    }
    app.run()
}
