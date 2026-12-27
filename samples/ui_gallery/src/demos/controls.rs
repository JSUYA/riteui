use super::*;
use riteui::Radio;

pub fn button(cx: &Context, log: EventLog) -> impl View {
    let clicks = cx.state(|| 0);
    let disabled = cx.state(|| false);
    Column::new()
        .spacing(22)
        .align(Align::Center)
        .child(title(format!("{}회 클릭", clicks.get()), 24).id("clicks"))
        .child(
            Button::new("눌러 보세요")
                .id("press-me")
                .font_size(17)
                .on_click(move || {
                    clicks.update(|n| *n += 1);
                    log.record("on_click", clicks.get());
                })
                .width(184)
                .height(54)
                .enabled(!disabled.get())
                .on_long_press(move || log.record("on_long_press", "길게 누름"))
                .on_press_change(move |v| log.record("on_press_change", v))
                .on_hover_change(move |v| log.record("on_hover_change", v))
                .on_focus_change(move |v| log.record("on_focus_change", v)),
        )
        .child(
            Checkbox::new("버튼 비활성화", disabled)
                .id("disable")
                .on_change(move |v| log.record("on_change", v)),
        )
}

pub fn switch(cx: &Context, log: EventLog) -> impl View {
    let on = cx.state(|| true);
    Row::new()
        .align(Align::Center)
        .width(Fill)
        .background(Color::hex(WHITE))
        .padding(22)
        .corner_radius(16)
        .spacing(16)
        .child(icon("bell", if on.get() { PRIMARY } else { MUTED }))
        .child(
            Column::new()
                .weight(1)
                .spacing(6)
                .child(title("알림", 18))
                .child(label(if on.get() { "켜짐" } else { "꺼짐" }, 15, MUTED).id("status")),
        )
        .child(
            Switch::new(on)
                .accessible_label("알림")
                .id("toggle")
                .on_change(move |value| log.record("on_change", value)),
        )
}

pub fn icon_button(cx: &Context, log: EventLog) -> impl View {
    let saved = cx.state(|| false);
    let (glyph, text) = if saved.get() {
        ("saved", "저장 취소")
    } else {
        ("bookmark", "저장")
    };
    Column::new()
        .align(Align::Center)
        .spacing(16)
        .child(
            IconButton::new(asset(&format!("icons/{glyph}.svg")))
                .id("mark")
                .accessible_label(text)
                .width(72)
                .height(72)
                .padding(20)
                .corner_radius(36)
                .icon_width(32)
                .icon_height(32)
                .icon_color(Color::hex(PRIMARY))
                .background(Color::hex(LILAC))
                .interaction_style(Interaction::Hovered, Style::new().scale(1.06))
                .interaction_style(Interaction::Pressed, Style::new().scale(0.92))
                .on_click(move || {
                    saved.set(!saved.get());
                    log.record("on_click", text);
                }),
        )
        .child(title(text, 18).id("mark-label"))
}

pub fn checkbox(cx: &Context, log: EventLog) -> impl View {
    let news = cx.state(|| true);
    let updates = cx.state(|| false);
    Column::new()
        .spacing(18)
        .child(
            title(
                format!("{}개 선택", news.get() as u8 + updates.get() as u8),
                20,
            )
            .id("total"),
        )
        .child(
            Checkbox::new("새 소식", news)
                .id("news")
                .on_change(move |v| log.record("on_change", format!("새 소식 · {v}"))),
        )
        .child(
            Checkbox::new("업데이트", updates)
                .id("updates")
                .on_change(move |v| log.record("on_change", format!("업데이트 · {v}"))),
        )
}

pub fn radio(cx: &Context, log: EventLog) -> impl View {
    let choice = cx.state(|| "오전");
    let mut options = Column::new()
        .spacing(18)
        .child(title(choice.get(), 21).id("choice"));
    for (id, text) in [("am", "오전"), ("pm", "오후")] {
        options = options.child(
            Row::new()
                .align(Align::Center)
                .spacing(12)
                .child(
                    Radio::new(choice.get() == text)
                        .id(id)
                        .accessible_label(text)
                        .on_select(move || {
                            choice.set(text);
                            log.record("on_select", text);
                        }),
                )
                .child(label(text, 17, INK)),
        );
    }
    options
}

pub fn radio_group(cx: &Context, log: EventLog) -> impl View {
    let size = cx.state(|| 22);
    Column::new()
        .align(Align::Center)
        .spacing(24)
        .child(
            title(format!("Aa  {size} px"), size.get())
                .id("size-label")
                .height(52),
        )
        .child(
            RadioGroup::new(size, [(16, "작게"), (22, "보통"), (30, "크게")])
                .horizontal()
                .spacing(12)
                .id("size")
                .on_change(move |v| log.record("on_change", v)),
        )
}

pub fn progress(cx: &Context, log: EventLog) -> impl View {
    let percent = cx.state(|| 40_i32);
    let mode = cx.state(|| 0);
    let step = move |delta: i32| {
        percent.update(|n| *n = (*n + delta).clamp(0, 100));
        log.record("on_click", percent.get());
    };
    Column::new()
        .align(Align::Center)
        .spacing(18)
        .width(Fill)
        .child(
            title(
                if mode.get() == 2 {
                    "처리 중".into()
                } else {
                    format!("{}%", percent.get())
                },
                24,
            )
            .id("percent"),
        )
        .child(
            ProgressIndicator::new(percent.get() as f32 / 100.)
                .id("progress")
                .padding(0)
                .width(Fill)
                .height(16)
                .color(Color::hex(PRIMARY))
                .track_color(Color::hex(0xdeddf2))
                .thickness(12)
                .dividers(if mode.get() == 1 { 10 } else { 0 })
                .determinate(mode.get() != 2),
        )
        .child(
            Row::new()
                .spacing(12)
                .child(
                    crate::button("less", "− 10", move || step(-10))
                        .enabled(percent.get() > 0 && mode.get() != 2),
                )
                .child(
                    crate::button("more", "+ 10", move || step(10))
                        .enabled(percent.get() < 100 && mode.get() != 2),
                ),
        )
        .child(
            RadioGroup::new(mode, [(0, "연속"), (1, "구간"), (2, "대기")])
                .id("mode")
                .spacing(12)
                .horizontal()
                .on_change(move |v| log.record("on_change", v)),
        )
}
