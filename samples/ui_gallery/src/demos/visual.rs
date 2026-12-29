use super::*;
use riteui::{
    AnimatedImage, Canvas, Chart, ChartZoomOptions, GaugeOptions, LegendPosition, Lottie, Series,
    Shape,
};

pub fn image(cx: &Context, log: EventLog) -> impl View {
    let index = cx.state(|| 0);
    let zoom = cx.state(|| false);
    let ctrl = cx.controller::<Image>();
    let i = index.get();
    let image = Image::new(asset(&format!("land-{i}.svg")))
        .id("picture")
        .controller(ctrl)
        .accessible_label(format!("풍경 {}", i + 1))
        .height(178)
        .width(Fill)
        .fit(FittingMode::Cover)
        .corner_radius(14)
        .decode_size(1760, 820)
        .on_load(move |v| log.record("on_load", format!("{v:?}")));
    let image = if zoom.get() {
        image.crop(0.25, 0.25, 0.5, 0.5)
    } else {
        image.crop(0., 0., 1., 1.)
    };
    Column::new()
        .spacing(14)
        .align(Align::Center)
        .width(Fill)
        .child(image)
        .child(
            Row::new()
                .spacing(6)
                .child(tool(
                    "prev-image",
                    "left",
                    "이전 그림",
                    false,
                    move || {
                        index.set((i + 2) % 3);
                        log.record("on_click", "previous");
                    },
                ))
                .child(tool("zoom", "search", "확대", zoom.get(), move || {
                    zoom.set(!zoom.get());
                    log.record("zoom", zoom.get());
                }))
                .child(tool(
                    "reload",
                    "reset",
                    "다시 불러오기",
                    false,
                    move || {
                        ctrl.reload();
                        log.record("reload", i);
                    },
                ))
                .child(tool(
                    "broken",
                    "alert",
                    "로드 실패 시험",
                    i == 3,
                    move || {
                        index.set(if i == 3 { 0 } else { 3 });
                        log.record("on_click", "load");
                    },
                ))
                .child(tool(
                    "next-image",
                    "right",
                    "다음 그림",
                    false,
                    move || {
                        index.set((i + 1) % 3);
                        log.record("on_click", "next");
                    },
                )),
        )
}

pub fn animated(cx: &Context, log: EventLog) -> impl View {
    let ctrl = cx.controller::<AnimatedImage>();
    Column::new()
        .align(Align::Center)
        .spacing(18)
        .width(Fill)
        .child(
            AnimatedImage::frames((0..3).map(|i| asset(&format!("land-{i}.svg"))))
                .decode_at_view_size(true)
                .controller(ctrl)
                .id("animation")
                .accessible_label("풍경 애니메이션")
                .frame_delay(650)
                .loops(1)
                .stop_at(riteui::StopBehavior::FirstFrame)
                .fit(FittingMode::Cover)
                .height(170)
                .width(Fill)
                .corner_radius(14)
                .on_load(move |v| log.record("on_load", format!("{v:?}")))
                .on_finish(move || log.record("on_finish", "AnimatedImage")),
        )
        .child(transport(move |command| {
            match command {
                "play" => ctrl.play(),
                "pause" => ctrl.pause(),
                "seek" => ctrl.seek(1),
                _ => ctrl.stop(),
            }
            log.record("on_click", command);
        }))
}

pub fn lottie(cx: &Context, log: EventLog) -> impl View {
    let ctrl = cx.controller::<Lottie>();
    Column::new()
        .align(Align::Center)
        .spacing(12)
        .child(
            Lottie::new(asset("orbit.json"))
                .id("animation")
                .accessible_label("궤도")
                .controller(ctrl)
                .autoplay()
                .loops(1)
                .width(176)
                .height(176)
                .on_load(move |v| log.record("on_load", format!("{v:?}")))
                .on_finish(move || log.record("on_finish", "Lottie")),
        )
        .child(transport(move |command| {
            match command {
                "play" => ctrl.play(),
                "pause" => ctrl.pause(),
                "seek" => ctrl.seek(ctrl.frame_count() / 2),
                _ => ctrl.stop(),
            }
            log.record("on_click", format!("{command} · {}", ctrl.frame()));
        }))
}

fn transport(send: impl Fn(&'static str) + Copy + 'static) -> Row {
    Row::new()
        .spacing(12)
        .child(tool("play", "play", "재생", false, move || send("play")))
        .child(tool("pause", "pause", "일시 정지", false, move || {
            send("pause")
        }))
        .child(tool("stop", "stop", "정지", false, move || send("stop")))
        .child(tool("seek", "seek", "중간으로", false, move || {
            send("seek")
        }))
}

pub fn canvas(cx: &Context, log: EventLog) -> impl View {
    let variant = cx.state(|| false);
    let ctrl = cx.controller::<Canvas>();
    let (sun, sky, y) = if variant.get() {
        (0xffe78f, 0x6446de, 102.)
    } else {
        (0xff9264, 0xa6ddff, 46.)
    };
    let shapes = vec![
        Shape::rounded_rect(0., 0., 300., 156., 18.).fill(Color::hex(sky)),
        Shape::circle((220., y), 32.).fill(Color::hex(sun)),
        Shape::path((0., 96.))
            .curve_to((80., 24.), (180., 146.), (300., 88.))
            .line_to((300., 156.))
            .line_to((0., 156.))
            .close()
            .fill(Color::hex(0x408abe)),
        Shape::path((0., 130.))
            .curve_to((90., 170.), (218., 60.), (300., 124.))
            .line_to((300., 156.))
            .line_to((0., 156.))
            .close()
            .fill(Color::hex(0x243b78)),
    ];
    Column::new()
        .align(Align::Center)
        .spacing(16)
        .child(
            Canvas::new(300., 156.)
                .controller(ctrl)
                .shapes(shapes)
                .width(300)
                .height(156)
                .corner_radius(18)
                .id("canvas")
                .accessible_label("해와 언덕"),
        )
        .child(button("draw", "다시 그리기", move || {
            variant.set(!variant.get());
            ctrl.redraw();
            log.record("on_click", "redraw");
        }))
}

pub fn chart(cx: &Context, log: EventLog) -> impl View {
    let mode = cx.state(|| 0);
    let violet = Color::hex(PRIMARY);
    let teal = Color::hex(0x139c81);
    let series = [
        Series::new("A", [2., 5., 4., 8., 6., 9.]).color(violet.clone()),
        Series::new("B", [1., 2., 6., 4., 5., 3.]).color(teal.clone()),
    ];
    let plot = match mode.get() {
        0 => Chart::line(series),
        1 => Chart::area(series),
        2 => Chart::bar(series),
        3 => Chart::scatter(series),
        4 => Chart::pie([("A", 64., violet), ("B", 36., teal)]),
        _ => Chart::gauge(GaugeOptions {
            value: 72.,
            progress_color: violet,
            ..Default::default()
        }),
    };
    let mut choices = Row::new().spacing(4);
    for (i, name) in ["선", "영역", "막대", "산점", "원", "게이지"]
        .into_iter()
        .enumerate()
    {
        let active = mode.get() == i;
        choices = choices.child(
            action(
                format!("chart-{i}"),
                name,
                if active { LILAC } else { WHITE },
                move || {
                    mode.set(i);
                    log.record("on_click", name);
                },
            )
            .padding((0, 9))
            .font_size(14)
            .accessible_state(riteui::AccessibleState::Selected, active)
            .color(Color::hex(if active { PRIMARY } else { INK })),
        );
    }
    Column::new()
        .width(Fill)
        .align(Align::Center)
        .spacing(10)
        .child(
            plot.key(mode.get())
                .id("plot")
                .height(196)
                .width(Fill)
                .interaction(riteui::ChartInteractionOptions {
                    finding_strategy: if mode.get() == 1 {
                        riteui::FindingStrategy::SameX
                    } else {
                        riteui::FindingStrategy::Nearest
                    },
                    ..Default::default()
                })
                .accessible_label("시리즈 A와 B")
                .legend(LegendPosition::Top)
                .legend_toggle(true)
                .show_tooltip(true)
                .zoom(ChartZoomOptions {
                    pan_x: true,
                    zoom_x: true,
                    ..Default::default()
                })
                .on_select(move |hit| {
                    log.record("on_select", format!("{} · {}", hit.series_name, hit.data.y))
                })
                .on_select_all(move |hits| log.record("on_select_all", hits.len()))
                .on_hover(move |hits| log.record("on_hover", hits.len()))
                .on_legend(move |tap| log.record("on_legend", tap.series_index))
                .on_viewport_change(move |v| log.record("on_viewport_change", format!("{v:?}"))),
        )
        .child(choices)
}
