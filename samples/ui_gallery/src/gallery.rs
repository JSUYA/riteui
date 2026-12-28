use super::*;
use crate::demos::{DEMOS, Demo, GROUPS};
use riteui::{KeyState, ScrollDirection, linear_gradient};

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Catalog,
    Demo(usize),
}

#[derive(Clone, Copy, PartialEq)]
pub struct Nav {
    path: State<Vec<Page>>,
    group: State<&'static str>,
    query: State<String>,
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
        self.query.set(String::new());
        self.back();
    }

    pub fn bookmark(self, name: &'static str) -> Row {
        let marked = self.saved.read().contains(&name);
        let text = format!("{name} 즐겨찾기 {}", if marked { "해제" } else { "추가" });
        action(format!("save-{name}"), &text, move || {
            self.saved.update(|items| {
                if marked {
                    items.retain(|s| *s != name);
                } else {
                    items.push(name);
                }
            })
        })
        .width(36)
        .height(36)
        .padding(8)
        .accessible_state(riteui::AccessibleState::Selected, marked)
        .child(if marked {
            icon("saved", PRIMARY)
        } else {
            icon("bookmark", 0x8891a6)
        })
    }

    fn search(self) -> Row {
        Row::new()
            .height(46)
            .padding((0, 12))
            .spacing(8)
            .align(Align::Center)
            .background(Color::hex(WHITE))
            .border(1, Color::hex(LINE))
            .corner_radius(12)
            .child(icon("search", MUTED))
            .child(
                TextField::new(self.query)
                    .id("search")
                    .accessible_label("컴포넌트·이벤트 검색")
                    .placeholder("컴포넌트·이벤트 검색")
                    .placeholder_color(Color::hex(MUTED))
                    .font_size(15)
                    .vertical_text_align(TextAlign::Center)
                    .color(Color::hex(INK))
                    .background(Color::hex(WHITE))
                    .padding(0)
                    .height(36)
                    .weight(1)
                    .on_change(move |_| self.back()),
            )
            .child((!self.query.read().is_empty()).then(|| {
                tool(
                    "clear-search",
                    "close",
                    "검색 지우기",
                    false,
                    move || self.query.set(String::new()),
                )
                .width(26)
                .height(30)
                .padding((5, 3))
            }))
    }

    fn filter(self, group: &'static str, title: &str, glyph: &str, small: bool) -> Row {
        let active = self.group.get() == group;
        let color = if active { PRIMARY } else { 0x48516a };
        let mut row = action(format!("group-{group}"), title, move || self.show(group))
            .background(Color::hex(if active { LILAC } else { PAPER }))
            .accessible_state(riteui::AccessibleState::Selected, active)
            .height(if small { 38 } else { 46 })
            .spacing(12)
            .padding((0, 14))
            .child(icon(glyph, color));
        let caption = label(title, 15, color).font_weight(if active {
            FontWeight::Bold
        } else {
            FontWeight::Medium
        });
        if small {
            return row.child(caption);
        }
        row = row.child(caption.weight(1));
        let n = match group {
            "all" => DEMOS.len(),
            "saved" => self.saved.read().len(),
            _ => DEMOS.iter().filter(|d| d.group == group).count(),
        };
        row.child(label(n, 13, if active { PRIMARY } else { MUTED }))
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
            .child(self.search())
            .child(
                ScrollView::new(
                    Column::new()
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

    fn top(self) -> Column {
        Column::new()
            .padding((10, 16, 4, 16))
            .spacing(8)
            .align(Align::Fill)
            .child(
                Row::new()
                    .align(Align::Center)
                    .spacing(14)
                    .child(image_asset("mark", 34, 34))
                    .child(self.search().weight(1)),
            )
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
            query: cx.state(String::new),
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
            .on_key(move |key| {
                let back =
                    key.state == KeyState::Down && matches!(key.name.as_str(), "Escape" | "Back");
                if back && nav.path.read().len() == 1 && !nav.query.read().is_empty() {
                    nav.query.set(String::new());
                    true
                } else {
                    false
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
                        "컴포넌트를 직접 조작하고 코드와 이벤트를 확인하세요.",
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
        name, label: ko, ..
    } = DEMOS[index];
    let preview = Row::new()
        .align(Align::Center)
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
            image_asset(&format!("cards/{name}"), 184, 104)
                .width(Fill)
                .height(if row { 60 } else { 100 }),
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
    let mut container = Column::new()
        .align(Align::Fill)
        .spacing(13)
        .key(name)
        .on_click(move || nav.open(index))
        .id(format!("open-{name}"))
        .focusable(true)
        .accessible_role(Role::Button)
        .accessible_label(format!("{name} {ko}"))
        .background(Color::hex(WHITE))
        .border(1, Color::hex(LINE))
        .corner_radius(20)
        .interaction_style(
            Interaction::Hovered,
            Style::new().border(2, Color::hex(0x9e8afb)),
        )
        .interaction_style(
            Interaction::Focused,
            Style::new().border(2, Color::hex(PRIMARY)),
        )
        .interaction_style(Interaction::Pressed, Style::new().scale(0.975).opacity(0.8));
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
    container.into_element()
}

#[derive(PartialEq)]
struct Browse {
    nav: Nav,
    width: i32,
}

impl Component for Browse {
    fn view(&self, _: &Context) -> impl View {
        let Self { nav, width } = *self;
        let query = nav.query.get().trim().to_lowercase();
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
        let found: Vec<usize> = DEMOS
            .iter()
            .enumerate()
            .filter(|(_, d)| {
                (group == "all"
                    || d.group == group
                    || (group == "saved" && saved.contains(&d.name)))
                    && (d.name.to_lowercase().contains(&query)
                        || d.label.contains(&query)
                        || (query.starts_with("on_") && d.source().contains(&query)))
            })
            .map(|(i, _)| i)
            .collect();
        let heading = if !query.is_empty() {
            "검색 결과"
        } else if group == "saved" {
            "즐겨찾기"
        } else {
            GROUPS
                .iter()
                .find(|g| g.0 == group)
                .map_or("전체 컴포넌트", |g| g.1)
        };
        let header = Row::new()
            .align(Align::Center)
            .spacing(10)
            .child(title(heading, 23).id("heading"))
            .child(
                label(found.len(), 16, PRIMARY)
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
            .child((group == "all" && query.is_empty()).then(|| banner(inner)))
            .child(header);
        if found.is_empty() {
            let empty = if query.is_empty() {
                "카드의 북마크를 눌러 즐겨찾기에 추가하세요."
            } else {
                "일치하는 컴포넌트가 없습니다."
            };
            body = body.child(
                Column::new()
                    .spacing(16)
                    .align(Align::Center)
                    .padding((56, 0))
                    .child(label(empty, 16, MUTED).id("empty"))
                    .child(button("show-all", "전체 보기", move || nav.show("all"))),
            );
        }
        let height = if rows { 86 } else { 202 };
        // Keep the scroll position without measuring cards behind the detail page.
        let covered = nav.path.read().len() > 1;
        for chunk in found.chunks(cols) {
            if covered {
                body = body.child(Row::new().height(height));
                continue;
            }
            let mut row = Row::new().spacing(18).align(Align::Fill).height(height);
            for &index in chunk {
                row = row.child(card(nav, index, rows).weight(1));
            }
            for _ in chunk.len()..cols {
                row = row.child(Column::new().weight(1));
            }
            body = body.child(row);
        }
        ScrollView::new(body)
            .width(Fill)
            .height(Fill)
            .id("catalog")
            .key(format!("{group}/{query}/{rows}"))
    }
}
