use super::{ACCENT, PAPER, SIZE, TEXT, block, label, selected::*, tile};
use riteui::{
    Align, Color, Context, DialogDismissPolicy, FittingMode, FlexDirection, FlexWrap,
    LegendPosition, Shape, TextAlign, View,
    adapters::{ImageType, ImageUrl},
    px,
};

#[path = "../../ui_gallery/src/demos/hosts.rs"]
pub mod hosts;
mod platform;

fn svg(bytes: &'static [u8]) -> ImageUrl {
    ImageUrl::with_type(bytes, ImageType::Svg)
}

pub fn append(tiles: &mut Vec<Column>, cx: &Context, host: &hosts::Sandbox) {
    let landscapes = cx.memo((), |_| {
        [
            svg(include_bytes!("../../ui_gallery/assets/land-0.svg")),
            svg(include_bytes!("../../ui_gallery/assets/land-1.svg")),
            svg(include_bytes!("../../ui_gallery/assets/land-2.svg")),
        ]
    });
    let orbit = cx.memo((), |_| {
        ImageUrl::with_type(
            &include_bytes!("../../ui_gallery/assets/orbit.json")[..],
            ImageType::Lottie,
        )
    });
    let bookmark = cx.memo((), |_| {
        svg(include_bytes!("../../ui_gallery/assets/icons/bookmark.svg"))
    });
    let marked = cx.state(|| true);
    let mut icon = IconButton::new(bookmark.url());
    if !marked.get() {
        icon = icon.icon_color(Color::hex(0x718096));
    }
    let path = cx.state(|| vec![1]);
    let image = |n: usize| {
        Image::from_data(landscapes[n].clone())
            .width(156)
            .height(76)
            .fit(FittingMode::Cover)
            .load_synchronously(true)
            .corner_radius(10)
    };

    tiles.extend([
        tile(
            "IconButton",
            icon.accessible_label("Bookmark")
                .icon_width(28)
                .icon_height(28)
                .padding(14)
                .background(Color::hex(PAPER))
                .corner_radius(28)
                .width(56)
                .height(56)
                .on_click(move || marked.set(!marked.get())),
        ),
        tile(
            "Flex",
            Flex::new()
                .direction(FlexDirection::Row)
                .wrap(FlexWrap::Wrap)
                .width(146)
                .height(76)
                .children((0..5).map(|i| block(i, 40, 30).margin(3))),
        ),
        tile(
            "Grid",
            Grid::new()
                .columns([px(40); 3])
                .rows([px(32); 2])
                .spacing(5)
                .children((0..6).map(|i| block(i, 40, 32).cell(i as u32 / 3, i as u32 % 3))),
        ),
        tile(
            "ZStack",
            ZStack::new()
                .width(132)
                .height(80)
                .children((0..3).map(|i| block(i, 68, 52).at((i as i32 * 32, i as i32 * 14)))),
        ),
        tile(
            "TextField",
            TextField::new(cx.state(|| "RiteUI".to_owned()))
                .color(Color::hex(TEXT))
                .cursor_color(Color::hex(ACCENT))
                .accessible_label("Title")
                .width(160)
                .height(46)
                .padding((0, 12))
                .vertical_text_align(TextAlign::Center)
                .background(Color::hex(PAPER))
                .corner_radius(10),
        ),
        tile(
            "TextEditor",
            TextEditor::new(cx.state(|| "Notes\nSecond line".to_owned()))
                .color(Color::hex(TEXT))
                .cursor_color(Color::hex(ACCENT))
                .accessible_label("Notes")
                .width(160)
                .height(76)
                .font_size(16)
                .padding(10)
                .background(Color::hex(PAPER))
                .corner_radius(10),
        ),
        tile("Markdown", Markdown::new("**RiteUI** · `ui!()`").width(158)),
        tile(
            "Checkbox",
            Checkbox::new("Updates", cx.state(|| true)).id("updates"),
        ),
        tile(
            "List",
            List::new(
                vec!["1   Explore", "2   Read", "3   Save"],
                |s| *s,
                |s| Text::new(s).font_size(16),
            )
            .row_extent(26)
            .width(112)
            .height(78),
        ),
        tile(
            "Section",
            List::sections(
                vec![Section::new("Today", vec!["Read", "Write"])],
                |s| label(&s.key, 16, ACCENT),
                |s| *s,
                |s| Text::new(s).font_size(15),
            )
            .width(112)
            .height(76),
        ),
        tile(
            "ScrollView",
            ScrollView::new(
                Text::new("January\nFebruary\nMarch\nApril\nMay")
                    .multiline(true)
                    .font_size(16),
            )
            .scroll_bar(riteui::ScrollBarVisibility::Always)
            .width(116)
            .height(68),
        ),
        tile(
            "PageView",
            PageView::new(cx.state(|| 1_usize))
                .width(156)
                .height(76)
                .clip(true)
                .children((0..3).map(image)),
        ),
        tile(
            "NavigationStack",
            Column::new()
                .width(140)
                .height(56)
                .clip(true)
                .child(NavigationStack::new(path, move |&n| {
                    Button::new(if n == 1 { "Next  →" } else { "←  Back" }).on_click(move || {
                        path.update(|p| if n == 1 { p.push(2) } else { p.truncate(1) })
                    })
                })),
        ),
        tile("Radio", Radio::new(true).accessible_label("Selected")),
        tile(
            "RadioGroup",
            RadioGroup::new(cx.state(|| 0), [(0, "AM"), (1, "PM")])
                .id("period")
                .spacing(2)
                .horizontal(),
        ),
        tile("Image", image(0)),
        tile(
            "AnimatedImage",
            AnimatedImage::frames(landscapes.iter().rev().map(ImageUrl::url))
                .width(156)
                .height(76)
                .decode_at_view_size(true)
                .corner_radius(10)
                .loops(1)
                .frame_delay(750)
                .autoplay(),
        ),
        tile(
            "Lottie",
            Lottie::new(orbit.url())
                .autoplay()
                .width(86)
                .height(86)
                .loops(1),
        ),
        tile(
            "Canvas",
            Canvas::new(148., 80.).width(148).height(80).shapes(vec![
                Shape::circle((50., 40.), 35.).fill(Color::hex(ACCENT)),
                Shape::rounded_rect(70., 14., 66., 58., 14.).fill(Color::hex(0x49b8ac)),
            ]),
        ),
        tile(
            "Chart",
            Chart::pie([
                ("A", 50., Color::hex(ACCENT)),
                ("B", 32., Color::hex(0x49b8ac)),
                ("C", 18., Color::hex(0xffb55d)),
            ])
            .legend(LegendPosition::None)
            .width(152)
            .height(88),
        ),
    ]);
    platform::append(tiles, cx, host, &landscapes[..]);
    tiles.push(tile("Dialog", dialog(cx, false)));
    tiles.push(tile("AlertDialog", dialog(cx, true)));
    tiles.push(tile(
        "Toast",
        label("Changes saved", 16, 0xffffff)
            .id("show-toast")
            .background(Color::hex(TEXT))
            .padding((12, 20))
            .corner_radius(if cfg!(feature = "ink") { 8 } else { 24 })
            .on_click(|| Toast::show("Changes saved")),
    ));
}

// Window overlays would obscure the gallery. Keep their content visible and post on tap.
fn dialog(cx: &Context, alert: bool) -> Column {
    let open = cx.state(|| false);
    let title = if alert {
        "Discard changes?"
    } else {
        "Reading list"
    };
    let mut panel = Column::new()
        .width(166)
        .align(Align::Center)
        .spacing(8)
        .padding(12)
        .background(Color::hex(PAPER))
        .corner_radius(12)
        .id(if alert { "show-alert" } else { "show-dialog" })
        .accessible_label(title)
        .on_click(move || open.set(true))
        .child(label(title, 15, TEXT))
        .child(label(
            if alert { "Cancel     Discard" } else { "Close" },
            14,
            ACCENT,
        ));
    if open.get() {
        let (x, y) = (SIZE.0 as i32 / 2 - 180, SIZE.1 as i32 / 2 - 95);
        panel = if alert {
            panel.child(
                AlertDialog::new(title)
                    .id("alert")
                    .width(360)
                    .offset(x, y)
                    .dismiss_policy(DialogDismissPolicy::BackAndScrim)
                    .action("Cancel", move || open.set(false))
                    .action("Discard", move || open.set(false))
                    .on_dismiss(move || open.set(false)),
            )
        } else {
            panel.child(
                Dialog::new(
                    Button::new("Close")
                        .id("close-dialog")
                        .on_click(move || open.set(false)),
                )
                .id("dialog")
                .header(label(title, 20, TEXT))
                .width(360)
                .offset(x, y)
                .dismiss_policy(DialogDismissPolicy::BackAndScrim)
                .on_dismiss(move || open.set(false)),
            )
        };
    }
    panel
}
