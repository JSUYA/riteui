use super::*;
use riteui::{Axis, Chart, LegendPosition, Series};

#[derive(PartialEq)]
pub(super) struct Summary {
    pub small: bool,
}

impl Component for Summary {
    fn view(&self, cx: &Context) -> impl View {
        let p = cx.environment::<Panel>();
        let home = p.data.read();
        let usage = home.usage();
        let total = usage.total(Period::Today);
        let peak = usage.day.iter().copied().max().unwrap_or(0).max(1);
        let chosen = cx.state(|| None::<usize>);
        let small = self.small;
        let (w, h, pad, bar, gap, height) = if small {
            (376, 322, 24, 30, 12, 118)
        } else {
            (528, 384, 30, 41, 20, 156)
        };
        ui!(Column {
            width: w,
            height: h,
            padding: (20, pad),
            background: GLASS,
            corner_radius: if small { 26 } else { 32 },
            border: (1, EDGE),
            children: [
                Row {
                    width: Fill,
                    align: Align::Center,
                    height: 52,
                    spacing: 10,
                    children: [
                        label("오늘의 에너지", if small { 21 } else { 26 }, TEXT)
                            .font_weight(FontWeight::SemiBold),
                        spacer(),
                        circle("energy-detail", "에너지 리포트", "arrow", move || p
                            .open(Page::Energy))
                    ]
                },
                Row {
                    width: Fill,
                    align: Align::Center,
                    height: 60,
                    children: [
                        label(kwh(total), if small { 28 } else { 36 }, TEXT).id("today"),
                        spacer(),
                        label(
                            format!("현재 {} W", home.watts()),
                            if small { 16 } else { 20 },
                            ACCENT
                        )
                        .id("watts")
                    ]
                },
                spacer(),
                Row {
                    width: Fill,
                    height: height + 38,
                    spacing: gap,
                    align: Align::End,
                    children: [for (i, wh) in usage.day.into_iter().enumerate() {
                        let high = chosen.get().map_or(wh == peak, |n| n == i);
                        let size = if wh == 0 {
                            2
                        } else {
                            (wh * height as u32 / peak).max(5) as i32
                        };
                        Column {
                            width: bar,
                            height: height + 38,
                            corner_radius: 18,
                            id: format!("bucket-{i}"),
                            accessible_role: Role::Button,
                            accessible_label: format!("{} {wh} Wh", Period::Today.ticks()[i]),
                            accessible_state: (AccessibleState::Selected, high),
                            focusable: true,
                            feedback: 0.95,
                            on_click: move || {
                                chosen.set(if chosen.get() == Some(i) {
                                    None
                                } else {
                                    Some(i)
                                })
                            },
                            children: [
                                spacer(),
                                Column {
                                    width: bar,
                                    height: size,
                                    corner_radius: bar / 2,
                                    background: if high { color(ACCENT) } else { EDGE },
                                    animate: 0.13,
                                },
                                label(
                                    format!("{:02}", i * 3),
                                    if small { 14 } else { 17 },
                                    if high { ACCENT } else { DIM },
                                )
                                .width(bar)
                                .height(38)
                                .text_align(TextAlign::Center),
                            ],
                        }
                    }]
                },
                label(
                    match chosen.get() {
                        Some(i) => format!("{}  ·  {} Wh", Period::Today.ticks()[i], usage.day[i]),
                        None => "3시간 단위  ·  kWh".into(),
                    },
                    if small { 14 } else { 17 },
                    DIM
                )
                .height(30)
                .id("bucket-value")
            ]
        })
    }
}

#[derive(PartialEq)]
pub(super) struct History {
    pub usage: Usage,
    pub initial_period: Period,
}

impl Component for History {
    fn view(&self, cx: &Context) -> impl View {
        let period = cx.state(|| self.initial_period);
        ui!(Column {
            width: 760,
            height: 298,
            padding: (16, 24),
            corner_radius: 26,
            background: GLASS,
            border: (1, EDGE),
            children: [
                PeriodBar {
                    period,
                    usage: self.usage.clone(),
                    prefix: "device-"
                },
                Plot {
                    period: period.get(),
                    usage: self.usage.clone(),
                    height: 198,
                    id: "device-chart"
                },
            ]
        })
    }
}

#[derive(PartialEq)]
struct PeriodBar {
    period: State<Period>,
    usage: Usage,
    prefix: &'static str,
}
impl Component for PeriodBar {
    fn view(&self, _: &Context) -> impl View {
        let period = self.period;
        let prefix = self.prefix;
        ui!(Row {
            width: Fill,
            height: 60,
            align: Align::Center,
            spacing: 8,
            children: [
                bold("사용량", 20),
                bold(kwh(self.usage.total(period.get())), 26).id(format!("{prefix}usage")),
                spacer(),
                tabs(
                    [(Period::Today, "day"), (Period::Week, "week")].map(|(p, id)| (
                        p,
                        format!("{prefix}{id}"),
                        p.label()
                    )),
                    period.get(),
                    false,
                    move |p| period.set(p),
                )
            ]
        })
    }
}

#[derive(PartialEq)]
struct Plot {
    period: Period,
    usage: Usage,
    height: i32,
    id: &'static str,
}
impl Component for Plot {
    fn view(&self, cx: &Context) -> impl View {
        let buckets = self.usage.buckets(self.period);
        if buckets.iter().all(|v| *v == 0) {
            return label("아직 기록된 사용량이 없습니다.", 18, DIM)
                .width(Fill)
                .height(self.height)
                .text_align(TextAlign::Center)
                .id("usage-empty")
                .into_element();
        }
        let (unit, scale) = if buckets.iter().all(|v| *v < 1000) {
            ("Wh", 1.)
        } else {
            ("kWh", 1000.)
        };
        let values = buckets
            .iter()
            .map(|w| *w as f32 / scale)
            .collect::<Vec<_>>();
        ui!(Column {
            width: Fill,
            height: self.height,
            clip: true,
            layout_transition: &motion::slide(cx, self.period == Period::Today),
            child: Chart {
                key: self.period.label(),
                bar: [Series {
                    name: unit,
                    values,
                    color: color(ACCENT)
                }],
                x_axis: Axis {
                    labels: self.period.ticks().iter().copied()
                },
                y_axis: Axis {
                    min: 0.,
                    title: unit
                },
                tooltip: move |hit| format!("{}  {} {unit}", hit.x_label, hit.data.y),
                grid_lines: true,
                label_color: color(DIM),
                legend: LegendPosition::None,
                width: Fill,
                height: self.height,
                show_tooltip: true,
                id: self.id,
                accessible_label: format!("{} 전력 사용량", self.period.label())
            }
        })
        .into_element()
    }
}

#[derive(PartialEq)]
pub(super) struct Report;
impl Component for Report {
    fn view(&self, cx: &Context) -> impl View {
        let panel = cx.environment::<Panel>();
        let data = panel.data.read();
        let period = cx.state(|| Period::Today);
        let usage = data.usage();
        let mut devices: Vec<_> = data.devices.iter().collect();
        devices.sort_by_key(|d| std::cmp::Reverse(d.usage.total(period.get())));
        let page = motion::Pages::new(cx);
        let count = devices.len().div_ceil(6);
        let index = page.get().min(count.saturating_sub(1));
        ui!(Row {
            width: Fill,
            height: 612,
            spacing: 20,
            children: [
                Column {
                    width: 774,
                    height: 612,
                    corner_radius: 26,
                    background: GLASS,
                    border: (1, EDGE),
                    padding: 28,
                    spacing: 16,
                    children: [
                        bold("에너지 리포트", 27),
                        PeriodBar {
                            period,
                            usage: usage.clone(),
                            prefix: ""
                        },
                        Plot {
                            period: period.get(),
                            usage,
                            height: 345,
                            id: "usage-chart"
                        },
                        Row {
                            width: Fill,
                            height: 58,
                            align: Align::Center,
                            spacing: 10,
                            children: [
                                icon("bolt", 22, ACCENT),
                                label(format!("실시간 전력   {} W", data.watts()), 18, ACCENT)
                                    .id("live-power"),
                                spacer(),
                                label(
                                    if data.devices.is_empty() {
                                        ""
                                    } else {
                                        "막대를 누르면 사용량이 표시됩니다."
                                    },
                                    15,
                                    DIM
                                )
                            ]
                        },
                    ]
                },
                Column {
                    width: 422,
                    clip: true,
                    layout_transition: &page.slide(cx),
                    height: 612,
                    background: GLASS,
                    border: (1, EDGE),
                    corner_radius: 26,
                    padding: 22,
                    spacing: 8,
                    children: [
                        Row {
                            width: Fill,
                            height: 54,
                            align: Align::Center,
                            children: [
                                bold("기기별 사용량", 21),
                                spacer(),
                                if count > 1 {
                                    devices::Pager { page, index, count }
                                }
                            ]
                        },
                        if devices.is_empty() {
                            label("등록된 기기가 없습니다.", 17, DIM)
                        },
                        for d in devices.into_iter().skip(index * 6).take(6) {
                            let id = d.id;
                            Row {
                                height: 76,
                                width: Fill,
                                padding: (0, 10),
                                spacing: 8,
                                corner_radius: 14,
                                background: CHIP,
                                align: Align::Center,
                                key: id,
                                id: format!("usage-{id}"),
                                feedback: 0.98,
                                on_click: move || panel.open(Page::Detail(id, period.get())),
                                focusable: true,
                                accessible_role: Role::Button,
                                accessible_label: format!("{} 사용량", d.name),
                                children: [
                                    appliance(d, 48),
                                    label(&d.name, 16, TEXT),
                                    spacer(),
                                    label(kwh(d.usage.total(period.get())), 16, ACCENT),
                                    icon("arrow", 18, DIM),
                                ],
                            }
                        },
                    ]
                },
            ]
        })
    }
}
