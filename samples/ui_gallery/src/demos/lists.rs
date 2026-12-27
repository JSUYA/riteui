use super::*;
use riteui::{ScrollBarVisibility, Section};

fn item(n: usize, log: EventLog) -> Row {
    let caption = format!("항목 {:04}", n + 1);
    action(format!("item-{n}"), &caption, move || {
        log.record("on_click", n + 1)
    })
    .height(46)
    .padding((0, 14))
    .spacing(14)
    .width(Fill)
    .child(
        Row::new()
            .width(12)
            .height(12)
            .corner_radius(6)
            .background(Color::hex(layout::COLORS[n % 6])),
    )
    .child(label(caption, 16, INK).weight(1))
    .child(icon("right", MUTED))
}

pub fn list(cx: &Context, log: EventLog) -> impl View {
    let controller = cx.controller::<List>();
    let items = (0..1000_usize).collect::<Vec<_>>();
    let list = List::new(items, |n| *n, move |n| item(*n, log))
        .row_extent(46)
        .controller(controller)
        .width(Fill)
        .height(192)
        .id("items")
        .background(Color::hex(WHITE))
        .corner_radius(14)
        .scroll_bar(ScrollBarVisibility::Always)
        .on_visible_change(move |r| log.record("on_visible_change", format!("{r:?}")))
        .on_scroll(move |v| log.record("on_scroll", v.y.round()))
        .on_drag_change(move |v| log.record("on_drag_change", v))
        .on_scrolling_change(move |v| log.record("on_scrolling_change", v))
        .on_scroll_end(move |v| log.record("on_scroll_end", v.y.round()));
    Column::new()
        .width(Fill)
        .align(Align::Center)
        .spacing(14)
        .child(list)
        .child(
            Row::new()
                .spacing(10)
                .child(button("first", "처음으로", move || {
                    controller.jump_to_row(0)
                }))
                .child(button("jump", "500번으로", move || {
                    controller.jump_to_row(499)
                })),
        )
}

pub fn tiles(cx: &Context, log: EventLog) -> impl View {
    let columns = cx.state(|| 3);
    let items = (0..120_usize).collect::<Vec<_>>();
    let list = List::grid(
        items,
        columns.get(),
        8,
        |n| *n,
        move |&n| {
            let name = format!("{:02}", n + 1);
            action(format!("tile-{n}"), &name, move || {
                log.record("on_click", n + 1)
            })
            .background(Color::hex(layout::COLORS[n % 6]))
            .height(58)
            .interaction_style(Interaction::Hovered, Style::new().opacity(0.84))
            .child(
                title(name, 17)
                    .color(Color::hex(WHITE))
                    .text_align(TextAlign::Center)
                    .width(Fill),
            )
        },
    )
    .width(Fill)
    .height(192)
    .id("tiles")
    .on_visible_change(move |r| log.record("on_visible_change", format!("{r:?}")))
    .on_scroll(move |v| log.record("on_scroll", v.y.round()))
    .on_drag_change(move |v| log.record("on_drag_change", v))
    .on_scrolling_change(move |v| log.record("on_scrolling_change", v))
    .on_scroll_end(move |v| log.record("on_scroll_end", v.y.round()));
    Column::new()
        .width(Fill)
        .align(Align::Center)
        .spacing(16)
        .child(list.key(columns.get()))
        .child(button("columns", "열 수 바꾸기", move || {
            columns.set(if columns.get() == 3 { 2 } else { 3 });
            log.record("columns", columns.get());
        }))
}

pub fn sections(_: &Context, log: EventLog) -> impl View {
    List::sections(
        vec![
            Section::new("오늘", vec![0, 1, 2]),
            Section::new("어제", vec![3, 4, 5, 6]),
            Section::new("지난주", vec![7, 8, 9, 10, 11]),
        ],
        |section| {
            label(&section.key, 15, PRIMARY)
                .font_weight(FontWeight::Bold)
                .width(Fill)
                .height(40)
                .padding((0, 12))
                .background(Color::hex(LILAC))
        },
        |n| *n,
        move |n| item(*n, log),
    )
    .id("sections")
    .width(Fill)
    .height(245)
    .background(Color::hex(WHITE))
    .on_visible_change(move |r| log.record("on_visible_change", format!("{r:?}")))
    .on_scroll(move |v| log.record("on_scroll", v.y.round()))
    .on_drag_change(move |v| log.record("on_drag_change", v))
    .on_scrolling_change(move |v| log.record("on_scrolling_change", v))
    .on_scroll_end(move |v| log.record("on_scroll_end", v.y.round()))
}

pub fn scroll(cx: &Context, log: EventLog) -> impl View {
    let ctrl = cx.controller::<ScrollView>();
    let mut content = Column::new().width(Fill).align(Align::Fill).spacing(5);
    for i in 0..20 {
        content = content.child(item(i, log));
    }
    let scroll = ScrollView::new(content)
        .controller(ctrl)
        .id("scroll")
        .width(Fill)
        .height(192)
        .background(Color::hex(WHITE))
        .scroll_bar(ScrollBarVisibility::Always)
        .on_scroll(move |v| log.record("on_scroll", v.y.round()))
        .on_drag_change(move |v| log.record("on_drag_change", v))
        .on_scrolling_change(move |v| log.record("on_scrolling_change", v))
        .on_scroll_end(move |v| log.record("on_scroll_end", v.y.round()));
    Column::new()
        .width(Fill)
        .align(Align::Center)
        .spacing(16)
        .child(scroll)
        .child(
            Row::new()
                .spacing(12)
                .child(button("top", "맨 위", move || ctrl.scroll_to(0., 0.)))
                .child(button("bottom", "맨 아래", move || {
                    ctrl.scroll_to(0., 1020.)
                })),
        )
}

pub fn pages(cx: &Context, log: EventLog) -> impl View {
    let page = cx.state(|| 0_usize);
    let mut pager = PageView::new(page)
        .id("pages")
        .height(184)
        .width(Fill)
        .clip(true)
        .corner_radius(16)
        .on_page_change(move |i| log.record("on_page_change", i))
        .on_scroll(move |v| log.record("on_scroll", v.x.round()))
        .on_drag_change(move |v| log.record("on_drag_change", v))
        .on_scrolling_change(move |v| log.record("on_scrolling_change", v))
        .on_scroll_end(move |v| log.record("on_scroll_end", v.x.round()));
    for i in 0..3 {
        pager = pager.child(
            image_asset(&format!("land-{i}"), 440, 205)
                .fit(FittingMode::Cover)
                .width(Fill)
                .height(Fill),
        );
    }
    let turn = move |i| {
        page.set(i);
        log.record("page", i);
    };
    Column::new()
        .width(Fill)
        .align(Align::Center)
        .spacing(14)
        .child(pager)
        .child(
            Row::new()
                .spacing(20)
                .align(Align::Center)
                .child(
                    button("prev-page", "이전", move || {
                        turn(page.get().saturating_sub(1))
                    })
                    .enabled(page.get() > 0),
                )
                .child(title(format!("{} / 3", page.get() + 1), 16).id("page-number"))
                .child(
                    button("next-page", "다음", move || turn((page.get() + 1).min(2)))
                        .enabled(page.get() < 2),
                ),
        )
}

pub fn navigation(cx: &Context, log: EventLog) -> impl View {
    let path = cx.state(|| vec![1_usize]);
    let transition = cx.memo((), |_| {
        let spec = riteui::NavigationTransitionSpec::new();
        spec.set_duration(0.22);
        let enter = spec.enter_signal().connect(|(anim, page)| {
            anim.animate_opacity_between(page, 0., 1.);
            anim.animate_position_y_between(page, 24., 0., riteui::TransitionEasing::EaseOut);
        });
        let exit = spec.exit_signal().connect(|(anim, page)| {
            anim.animate_opacity_between(page, 1., 0.);
        });
        (spec, enter, exit)
    });
    let pages = NavigationStack::new(path, move |&n| {
        Column::new()
            .align(Align::Center)
            .spacing(18)
            .padding((48, 0))
            .on_screen_change(move |shown| {
                log.record("on_screen_change", format!("화면 {n} · {shown}"))
            })
            .child(title(format!("화면 {n}"), 24).id(format!("screen-{n}")))
            .child(
                Row::new()
                    .spacing(10)
                    .child(
                        button(&format!("pop-{n}"), "돌아가기", move || {
                            path.update(|p| {
                                if p.len() > 1 {
                                    p.pop();
                                }
                            });
                        })
                        .enabled(n > 1),
                    )
                    .child(
                        button(&format!("push-{n}"), "다음 화면", move || {
                            path.update(|p| p.push(n + 1));
                        })
                        .enabled(n < 4),
                    ),
            )
    })
    .transition(transition.0.clone())
    .on_appear(move |v| log.record("on_appear", v))
    .on_disappear(move |v| log.record("on_disappear", v));
    Column::new()
        .height(220)
        .width(Fill)
        .background(Color::hex(WHITE))
        .corner_radius(16)
        .clip(true)
        .child(pages)
}
