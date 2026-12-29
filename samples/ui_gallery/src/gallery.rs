use super::*;
use crate::demos::{DEMOS, Demo, GROUPS, Preview};
use riteui::{ScrollDirection, linear_gradient};

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Catalog,
    Demo(usize),
}

#[derive(Clone, Copy, PartialEq)]
pub struct Nav {
    path: State<Vec<Page>>,
    group: State<&'static str>,
    saved: State<Vec<&'static str>>,
    rows: State<bool>,
}

impl Nav {
    pub fn open(self, index: usize) {
        self.path.set(vec![Page::Catalog, Page::Demo(index)]);
    }

    pub fn back(self) {
        if self.path.read().len() > 1 {
            self.path.set(vec![Page::Catalog]);
        }
    }

    fn show(self, group: &'static str) {
        self.group.set(group);
        self.back();
    }

    pub fn bookmark(self, name: &'static str) -> IconButton {
        let marked = self.saved.read().contains(&name);
        let text = format!("{name} 즐겨찾기 {}", if marked { "해제" } else { "추가" });
        let glyph = if marked { "saved" } else { "bookmark" };
        tool(&format!("save-{name}"), glyph, &text, marked, move || {
            self.saved.update(|items| {
                if marked {
                    items.retain(|s| *s != name);
                } else {
                    items.push(name);
                }
            })
        })
        .accessible_state(riteui::AccessibleState::Selected, marked)
    }

    fn filter(self, group: &'static str, title: &str, glyph: &str, small: bool) -> Element {
        let active = self.group.get() == group;
        let color = if active { PRIMARY } else { 0x48516a };
        let select = action(
            format!("group-{group}"),
            title,
            if active { LILAC } else { PAPER },
            move || self.show(group),
        )
        .color(Color::hex(color))
        .accessible_state(riteui::AccessibleState::Selected, active);
        if small {
            return select.height(38).into_element();
        }
        let n = match group {
            "all" => DEMOS.len(),
            "saved" => self.saved.read().len(),
            _ => DEMOS.iter().filter(|d| d.group == group).count(),
        };
        ZStack::new()
            .height(46)
            .width(Fill)
            .child(
                select
                    .width(Fill)
                    .height(Fill)
                    .text_align(Align::Start)
                    .padding((0, 32, 0, 46)),
            )
            .child(
                Row::new()
                    .width(Fill)
                    .height(Fill)
                    .padding((0, 14))
                    .align(Align::Center)
                    .hit_test(false)
                    .accessible_hidden(true)
                    .child(icon(glyph, color))
                    .child(Row::new().weight(1))
                    .child(label(n, 13, if active { PRIMARY } else { MUTED })),
            )
            .into_element()
    }

    fn sidebar(self) -> Column {
        Column::new()
            .width(242)
            .height(Fill)
            .background(Color::hex(PAPER))
            .padding((28, 18))
            .spacing(23)
            .align(Align::Fill)
            .child(
                Row::new()
                    .align(Align::Center)
                    .spacing(10)
                    .padding((0, 10))
                    .child(image_asset("mark", 38, 38))
                    .child(title("RiteUI", 27)),
            )
            .child(
                ScrollView::new(
                    Column::new()
                        .width(Fill)
                        .spacing(4)
                        .align(Align::Fill)
                        .child(self.filter("all", "전체 보기", "grid", false))
                        .child(self.filter("saved", "즐겨찾기", "bookmark", false))
                        .child(
                            label("카테고리", 13, MUTED)
                                .font_weight(FontWeight::SemiBold)
                                .margin((25, 0, 8, 14)),
                        )
                        .children(
                            GROUPS
                                .iter()
                                .map(|&(k, t, g)| self.filter(k, t, g, false))
                                .collect::<Vec<_>>(),
                        ),
                )
                .weight(1),
            )
    }

    fn top(self) -> Row {
        Row::new()
            .padding((10, 16, 4, 16))
            .spacing(14)
            .align(Align::Center)
            .child(image_asset("mark", 34, 34))
            .child(
                ScrollView::new(
                    Row::new()
                        .spacing(6)
                        .child(self.filter("all", "전체", "grid", true))
                        .child(self.filter("saved", "즐겨찾기", "bookmark", true))
                        .children(
                            GROUPS
                                .iter()
                                .map(|&(k, t, g)| self.filter(k, t, g, true))
                                .collect::<Vec<_>>(),
                        ),
                )
                .height(42)
                .weight(1)
                .direction(ScrollDirection::Horizontal),
            )
    }
}

#[derive(PartialEq)]
pub struct Gallery;

impl Component for Gallery {
    fn view(&self, cx: &Context) -> impl View {
        let nav = Nav {
            path: cx.state(|| vec![Page::Catalog]),
            group: cx.state(|| "all"),
            saved: cx.state(Vec::new),
            rows: cx.state(|| false),
        };
        let size = cx.state(|| (SIZE.0 as i32, SIZE.1 as i32));
        cx.provide(size);
        let wide = size.get().0 >= 1000;
        let width = size.get().0 - if wide { 242 } else { 0 };
        let mut pane = Column::new().align(Align::Fill);
        if !wide {
            pane = pane.child(nav.top());
        }
        let motion = cx.memo((), |_| {
            let transition = riteui::NavigationTransitionSpec::new();
            transition.set_duration(0.16);
            let tracks = [
                transition.enter_signal().connect(|(anim, page)| {
                    anim.animate_position_y_between(
                        page,
                        14.,
                        0.,
                        riteui::TransitionEasing::EaseOut,
                    );
                    anim.animate_opacity_between(page, 0.6, 1.);
                }),
                transition.pop_enter_signal().connect(|(anim, page)| {
                    anim.animate_opacity_between(page, 0.6, 1.);
                }),
                transition
                    .exit_signal()
                    .connect(|(_, page)| page.set_visible(false)),
                transition
                    .pop_exit_signal()
                    .connect(|(_, page)| page.set_visible(false)),
            ];
            (transition, tracks)
        });
        let main = NavigationStack::new(nav.path, move |page| match *page {
            Page::Demo(index) => detail::Detail { nav, index, width }.into_element(),
            Page::Catalog => Browse { nav, width }.into_element(),
        })
        .transition(motion.0.clone());
        Row::new()
            .width(Fill)
            .height(Fill)
            .align(Align::Fill)
            .background(Color::hex(WHITE))
            .on_layout(move |r| {
                let next = (r.width as i32, r.height as i32);
                if size.get() != next {
                    size.set(next);
                }
            })
            .child(wide.then(|| nav.sidebar()))
            .child(
                pane.child(ZStack::new().width(Fill).weight(1).child(main))
                    .weight(1),
            )
    }
}

fn banner(width: i32) -> Row {
    let compact = width < 680;
    Row::new()
        .height(if compact { 132 } else { 182 })
        .align(Align::Center)
        .clip(true)
        .padding((0, if compact { 22 } else { 36 }))
        .corner_radius(24)
        .background(linear_gradient(
            (0., 0.),
            (1., 0.6),
            [(0., Color::hex(0xf0edff)), (1., Color::hex(0xdedbff))],
        ))
        .child(
            Column::new()
                .spacing(10)
                .weight(1)
                .child(
                    title("UI Gallery", if compact { 33 } else { 44 }).color(Color::hex(0x282353)),
                )
                .child(
                    label(
                        "RiteUI 위젯을 선택하고 동작과 소스 코드를 확인하세요.",
                        if compact { 14 } else { 16 },
                        0x514e75,
                    )
                    .multiline(true)
                    .width(Fill),
                ),
        )
        .child((!compact).then(|| image_asset("banner", (width * 2 / 5).min(450), 182)))
}

fn card(nav: Nav, index: usize, row: bool) -> Element {
    let Demo {
        name,
        label: ko,
        preview,
        ..
    } = DEMOS[index];
    let sample = match preview {
        Preview::Inline(widget) => widget(),
        Preview::Open(text) => Button::new(text)
            .on_click(move || nav.open(index))
            .into_element(),
        Preview::Example(api) => label(api, 14, INK).font_family("monospace").into_element(),
    };
    let preview = Row::new()
        .align(Align::Center)
        // The card and its bookmark are the only input and focus targets.
        .hit_test(false)
        .descendant_focus(false)
        .accessible_hidden(true)
        .clip(true)
        .width(if row { px(108) } else { Fill })
        .height(if row { 66 } else { 116 })
        .corner_radius(if row { 12 } else { 14 })
        .background(Color::hex(match index % 8 {
            0 => 0xeeeaff,
            1 => 0xdef7ef,
            2 => 0xe2efff,
            3 => 0xffebe3,
            4 => 0xffefd8,
            5 => 0xf8e7f4,
            6 => 0xe1f2fa,
            _ => 0xe8ebff,
        }))
        .child(
            Column::new().weight(1).align(Align::Center).child(
                Column::new()
                    .width(192)
                    .align(Align::Center)
                    .scale(if row { 0.56 } else { 1. })
                    .child(sample),
            ),
        );
    let caption = Column::new()
        .spacing(4)
        .child(title(name, 17))
        .child(label(ko, 14, MUTED));
    let info = Row::new()
        .align(Align::Center)
        .spacing(4)
        .padding(if row { (0, 4) } else { (0, 2) })
        .child(caption.weight(1))
        .child(nav.bookmark(name));
    let open = Button::new("")
        .id(format!("open-{name}"))
        .accessible_label(format!("{name} {ko}"))
        .on_click(move || nav.open(index))
        .style(button_style(WHITE, 20.))
        .border(1, Color::hex(LINE))
        .corner_radius(20)
        .width(Fill)
        .height(Fill);
    let mut container = Column::new()
        .width(Fill)
        .height(Fill)
        .align(Align::Fill)
        .spacing(13);
    if row {
        container = container.padding(10).child(
            Row::new()
                .align(Align::Center)
                .spacing(16)
                .child(preview)
                .child(info.weight(1)),
        );
    } else {
        container = container
            .padding((10, 10, 15, 10))
            .child(preview)
            .child(info);
    }
    ZStack::new()
        .key(name)
        .width(Fill)
        .height(Fill)
        .child(open)
        .child(container)
        .into_element()
}

#[derive(PartialEq)]
struct Browse {
    nav: Nav,
    width: i32,
}

impl Component for Browse {
    fn view(&self, _: &Context) -> impl View {
        let Self { nav, width } = *self;
        let group = nav.group.get();
        let rows = nav.rows.get();
        let saved = nav.saved.read();
        let padding = if width < 800 { 18 } else { 36 };
        let inner = width - padding * 2;
        let cols = if rows {
            1
        } else {
            ((inner + 18) / 246).clamp(1, 6) as usize
        };
        let (widgets, examples): (Vec<_>, Vec<_>) = DEMOS
            .iter()
            .enumerate()
            .filter(|(_, d)| {
                group == "all" || d.group == group || (group == "saved" && saved.contains(&d.name))
            })
            .map(|(i, _)| i)
            .partition(|&i| !matches!(DEMOS[i].preview, Preview::Example(_)));
        let count = widgets.len() + examples.len();
        let heading = if group == "saved" {
            "즐겨찾기"
        } else {
            GROUPS
                .iter()
                .find(|g| g.0 == group)
                .map_or("전체 보기", |g| g.1)
        };
        let header = Row::new()
            .align(Align::Center)
            .spacing(10)
            .child(title(heading, 23).id("heading"))
            .child(
                label(count, 16, PRIMARY)
                    .font_weight(FontWeight::Bold)
                    .id("result-count")
                    .weight(1),
            )
            .child(
                Row::new()
                    .spacing(2)
                    .padding(3)
                    .corner_radius(12)
                    .border(1, Color::hex(LINE))
                    .child(tool(
                        "view-grid",
                        "grid",
                        "그리드 보기",
                        !rows,
                        move || nav.rows.set(false),
                    ))
                    .child(tool(
                        "view-list",
                        "list",
                        "목록 보기",
                        rows,
                        move || nav.rows.set(true),
                    )),
            );
        let mut body = Column::new()
            .width(Fill)
            .align(Align::Fill)
            .padding((padding, padding, 32 + BOTTOM_INSET, padding))
            .spacing(20)
            .child((group == "all").then(|| banner(inner)))
            .child(header);
        if count == 0 {
            body = body.child(
                Column::new()
                    .spacing(16)
                    .align(Align::Center)
                    .padding((56, 0))
                    .child(
                        label("카드의 북마크를 눌러 즐겨찾기에 추가하세요.", 16, MUTED).id("empty"),
                    )
                    .child(button("show-all", "전체 보기", move || nav.show("all"))),
            );
        }
        let height = if rows { 86 } else { 202 };
        // Keep the scroll position without measuring cards behind the detail page.
        let covered = nav.path.read().len() > 1;
        for (name, items) in [("RiteUI 위젯", widgets), ("API 활용 예제", examples)] {
            if items.is_empty() {
                continue;
            }
            body = body.child(
                label(format!("{name}  {}", items.len()), 15, MUTED)
                    .font_weight(FontWeight::SemiBold),
            );
            let visible: &[usize] = if covered { &[] } else { &items };
            let grid = Grid::new()
                .width(Fill)
                .columns(vec![Fill; cols])
                .rows(vec![px(height); items.len().div_ceil(cols)])
                .column_spacing(18)
                .row_spacing(20)
                .children(visible.iter().enumerate().map(|(i, &index)| {
                    card(nav, index, rows).cell((i / cols) as u32, (i % cols) as u32)
                }));
            body = body.child(grid);
        }
        ScrollView::new(body)
            .width(Fill)
            .height(Fill)
            .id("catalog")
            .key(format!("{group}/{rows}"))
    }
}
