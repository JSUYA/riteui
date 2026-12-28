use super::*;
use crate::{demos::DEMOS, gallery::Nav};

#[derive(Default, Clone)]
struct History {
    sequence: usize,
    last_size: String,
    recent: Vec<(&'static str, String)>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct EventLog(State<History>);

impl EventLog {
    pub fn record(self, event: &'static str, value: impl ToString) {
        let value = value.to_string();
        // Updating the event list can itself cause a layout pass.
        if event == "on_layout" && self.0.read().last_size == value {
            return;
        }
        self.0.update(|h| {
            if event == "on_layout" {
                h.last_size.clone_from(&value);
            }
            if matches!(
                event,
                "on_scroll" | "on_hover" | "on_hover_event" | "on_layout"
            ) && let Some((previous, last)) = h.recent.first_mut()
                && *previous == event
            {
                *last = value;
                return;
            }
            h.sequence += 1;
            h.recent.insert(0, (event, value));
            h.recent.truncate(32);
        });
    }
}

#[derive(PartialEq)]
pub struct Detail {
    pub nav: Nav,
    pub index: usize,
    pub width: i32,
}

impl Component for Detail {
    fn view(&self, cx: &Context) -> impl View {
        let Self { nav, index, width } = *self;
        let demo = &DEMOS[index];
        let generation = cx.state(|| 0);
        let source = cx.state(|| false);
        let log = EventLog(cx.state(History::default));
        let clear = move || log.0.set(History::default());
        let narrow = width < 650;
        let pad = if narrow { 18 } else { 36 };
        let header = Row::new()
            .align(Align::Center)
            .spacing(8)
            .child(
                action("back", "목록으로", move || nav.back())
                    .height(38)
                    .padding((0, 8))
                    .spacing(6)
                    .child(icon("back", PRIMARY))
                    .child(label("목록으로", 15, PRIMARY)),
            )
            .child(Row::new().weight(1))
            .child(nav.bookmark(demo.name).id("save-current"))
            .child(tool(
                "previous",
                "left",
                "이전 예제",
                false,
                move || nav.open((index + DEMOS.len() - 1) % DEMOS.len()),
            ))
            .child(tool("next", "right", "다음 예제", false, move || {
                nav.open((index + 1) % DEMOS.len())
            }));
        let preview = Preview { index, log }.key(generation.get());
        let max_width = match demo.name {
            "Chart" | "WebView" | "AppWidget" => 650,
            "Switch" => 350,
            _ => 440,
        };
        let stage = Column::new()
            .align(Align::Center)
            .spacing(10)
            .padding(16)
            .background(Color::hex(PAPER))
            .border(1, Color::hex(LINE))
            .corner_radius(20)
            .child(
                Row::new()
                    .width(Fill)
                    .align(Align::Center)
                    .spacing(8)
                    .child(
                        label(demo.label, 15, MUTED)
                            .font_weight(FontWeight::SemiBold)
                            .weight(1),
                    )
                    .child(
                        action("reset", "예제 초기화", move || {
                            clear();
                            generation.update(|n| *n += 1);
                        })
                        .padding((0, 10))
                        .height(36)
                        .spacing(6)
                        .child(icon("reset", MUTED))
                        .child(label("초기화", 14, MUTED)),
                    ),
            )
            .child(
                Row::new()
                    .align(Align::Center)
                    .height(272)
                    .width((width - pad * 2 - 38).clamp(270, max_width))
                    .child(Column::new().align(Align::Center).weight(1).child(preview)),
            );
        let tab = |id: &str, icon_name: &str, caption: &str, code: bool| {
            let active = source.get() == code;
            let color = if active { PRIMARY } else { MUTED };
            action(id, caption, move || source.set(code))
                .accessible_state(riteui::AccessibleState::Selected, active)
                .padding((0, 12))
                .spacing(7)
                .height(40)
                .background(Color::hex(if active { LILAC } else { WHITE }))
                .child(icon(icon_name, color))
                .child(label(caption, 15, color).font_weight(FontWeight::SemiBold))
        };
        let tabs = Row::new()
            .align(Align::Center)
            .spacing(4)
            .child(tab("events", "pulse", "이벤트", false))
            .child(tab("source", "code", "소스 코드", true))
            .child(Row::new().weight(1))
            .child((!source.get()).then(|| tool("clear", "clear", "이벤트 지우기", false, clear)));
        let mut body = Column::new()
            .align(Align::Fill)
            .width(Fill)
            .padding((22, pad, 30 + BOTTOM_INSET, pad))
            .spacing(18)
            .child(header)
            .child(
                Column::new()
                    .spacing(8)
                    .align(Align::Fill)
                    .child(title(demo.name, if narrow { 29 } else { 36 }).id("demo-title"))
                    .child(label(demo.guide, 16, MUTED).multiline(true).id("guide")),
            )
            .child(stage)
            .child(tabs);
        if source.get() {
            body = body.child(
                ScrollView::new(
                    Text::new(demo.source())
                        .font_family("monospace")
                        .font_size(14)
                        .color(Color::hex(0xdce6ff))
                        .multiline(true)
                        .padding(20)
                        .width(1120)
                        .id("rust"),
                )
                .direction(riteui::ScrollDirection::Both)
                .height(380)
                .id("source-scroll")
                .background(Color::hex(0x20243a))
                .corner_radius(16)
                .clip(true),
            );
        } else {
            body = body.child(Events { log, narrow });
        }
        ScrollView::new(body).id("detail").width(Fill).height(Fill)
    }
}

#[derive(PartialEq)]
struct Preview {
    index: usize,
    log: EventLog,
}

impl Component for Preview {
    fn view(&self, cx: &Context) -> impl View {
        (DEMOS[self.index].draw)(cx, self.log)
    }
}

#[derive(PartialEq)]
struct Events {
    log: EventLog,
    narrow: bool,
}

impl Component for Events {
    fn view(&self, _: &Context) -> impl View {
        let h = self.log.0.read();
        let mut list = Column::new()
            .width(Fill)
            .align(Align::Fill)
            .corner_radius(14)
            .border(1, Color::hex(LINE))
            .padding(10);
        if h.recent.is_empty() {
            list = list.child(
                label("예제를 조작하면 여기에 이벤트가 표시됩니다.", 15, MUTED)
                    .multiline(true)
                    .padding(18)
                    .text_align(TextAlign::Center)
                    .id("no-events"),
            );
        }
        for (i, (name, value)) in h.recent.iter().enumerate() {
            let event = label(name, 14, PRIMARY)
                .font_weight(FontWeight::SemiBold)
                .id(format!("event-{i}"));
            let data = label(value.replace('\n', " ↵ "), 14, INK)
                .overflow(TextOverflow::Ellipsis)
                .id(format!("value-{i}"));
            if self.narrow {
                list = list.child(
                    Column::new()
                        .padding(6)
                        .align(Align::Fill)
                        .child(event)
                        .child(data),
                );
            } else {
                list = list.child(
                    Row::new()
                        .align(Align::Center)
                        .height(40)
                        .padding((0, 12))
                        .corner_radius(8)
                        .background(Color::hex(if i == 0 { PAPER } else { WHITE }))
                        .child(label(format!("#{}", h.sequence - i), 13, MUTED).width(74))
                        .child(event.width(226))
                        .child(data.weight(1)),
                );
            }
        }
        ScrollView::new(list)
            .height(206)
            .width(Fill)
            .id("event-log")
    }
}
