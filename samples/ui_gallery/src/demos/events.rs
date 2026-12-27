use super::*;

pub fn pointer(cx: &Context, log: EventLog) -> impl View {
    let count = cx.state(|| 0);
    let small = cx.state(|| false);
    let visible = cx.state(|| true);
    let pad = action("pad", "입력 영역", move || {
        count.update(|n| *n += 1);
        log.record("on_click", count.get());
    })
    .focus_on_touch(true)
    .background(Color::hex(LILAC))
    .width(Fill)
    .height(if small.get() { 84 } else { 138 })
    .interaction_style(
        Interaction::Hovered,
        Style::new().background(Color::hex(0xdad4ff)),
    )
    .on_press_change(move |v| log.record("on_press_change", v))
    .on_focus_change(move |v| log.record("on_focus_change", v))
    .on_hover_change(move |v| log.record("on_hover_change", v))
    .on_long_press(move || log.record("on_long_press", "hold"))
    .on_layout(move |r| log.record("on_layout", format!("{} × {}", r.width, r.height)))
    .on_touch_event(move |e| {
        log.record(
            "on_touch_event",
            format!("{:?} · {:?}", e.state, e.point.position),
        );
        false
    })
    .on_hover_event(move |e| {
        log.record(
            "on_hover_event",
            format!("{:?} · {:?}", e.state, e.point.position),
        );
        false
    })
    .on_key(move |e| {
        log.record("on_key", format!("{} · {:?}", e.name, e.state));
        false
    })
    .on_wheel(move |e| {
        log.record("on_wheel", format!("axis {} · {}", e.direction, e.delta));
        true
    })
    .child(
        title(format!("입력 영역  ·  {}", count.get()), 18)
            .width(Fill)
            .id("pointer-count")
            .text_align(TextAlign::Center)
            .color(Color::hex(PRIMARY)),
    );
    Column::new()
        .width(Fill)
        .align(Align::Center)
        .spacing(20)
        .child(pad.visible(visible.get()))
        .child(
            Row::new()
                .spacing(12)
                .child(button("resize", "크기 변경", move || {
                    small.set(!small.get())
                }))
                .child(button(
                    "visibility",
                    if visible.get() {
                        "숨기기"
                    } else {
                        "보이기"
                    },
                    move || {
                        visible.set(!visible.get());
                        log.record(
                            "on_click",
                            if visible.get() {
                                "보이기"
                            } else {
                                "숨기기"
                            },
                        );
                    },
                )),
        )
}

pub fn drag(cx: &Context, log: EventLog) -> impl View {
    let delivered = cx.state(|| false);
    Row::new()
        .align(Align::Center)
        .spacing(20)
        .child(
            title("RiteUI", 20)
                .width(116)
                .height(112)
                .text_align(TextAlign::Center)
                .background(Color::hex(PRIMARY))
                .color(Color::hex(WHITE))
                .corner_radius(18)
                .draggable("RiteUI")
                .id("from")
                .accessible_label("드래그할 RiteUI"),
        )
        .child(
            title(
                if delivered.get() {
                    "RiteUI"
                } else {
                    "여기에 놓기"
                },
                16,
            )
            .width(136)
            .height(112)
            .text_align(TextAlign::Center)
            .id("to")
            .background(Color::hex(if delivered.get() { 0xc6f4e4 } else { WHITE }))
            .border(2, Color::hex(0x71bda8))
            .corner_radius(18)
            .on_drop(
                |s: &&'static str| *s == "RiteUI",
                move |s| {
                    delivered.set(true);
                    log.record("on_drop", s);
                },
            ),
        )
}

pub fn motion(cx: &Context, log: EventLog) -> impl View {
    let large = cx.state(|| false);
    let to = large.get();
    Column::new()
        .align(Align::Center)
        .spacing(16)
        .child(
            ZStack::new().width(280).height(156).child(
                Row::new()
                    .id("shape")
                    .accessible_label("모션")
                    .at((0, 12))
                    .offset(if to { 124 } else { 20 }, if to { 4 } else { 32 })
                    .width(if to { 124 } else { 68 })
                    .height(if to { 124 } else { 68 })
                    .corner_radius(if to { 24 } else { 34 })
                    .rotate(if to { 90. } else { 0. })
                    .background(Color::hex(if to { 0x18aa90 } else { PRIMARY }))
                    .animate(riteui::Motion::new(0.48).easing(riteui::Easing::EaseInOutSine))
                    .on_layout(move |r| {
                        log.record("on_layout", format!("{:.0} × {:.0}", r.width, r.height))
                    }),
            ),
        )
        .child(button("animate", "전환", move || {
            large.set(!to);
            log.record("on_click", !to);
        }))
}
