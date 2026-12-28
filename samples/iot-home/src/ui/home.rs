use super::*;
use riteui::{Canvas, Shape, StrokeCap};

const OVERVIEW_HEIGHT: i32 = if cfg!(tizen) { 356 } else { 422 };

#[derive(PartialEq)]
pub(super) struct Dashboard {
    pub room: State<Room>,
}

impl Component for Dashboard {
    fn view(&self, cx: &Context) -> impl View {
        let expanded = cx.state(|| false);
        let room = self.room;
        let page = motion::Pages::new(cx);
        ui!(Row {
            width: 1640,
            height: PANEL_HEIGHT,
            spacing: 24,
            children: [
                if !expanded.get() {
                    Column {
                        width: 540,
                        spacing: 24,
                        children: [Overview, Thermostat { room: room.get() }],
                    }
                },
                room::RoomView {
                    room,
                    page,
                    expanded
                },
            ]
        })
    }
}

#[derive(PartialEq)]
struct Overview;

impl Component for Overview {
    fn view(&self, cx: &Context) -> impl View {
        let panel = cx.environment::<Panel>();
        let home = panel.data.read();
        let slot = |i: usize| (122 * i as i32, 0, 110, 120);
        let readings = [
            ("drop", "습도", format!("{}%", home.humidity)),
            ("leaf", "공기질", home.air_quality.clone()),
        ];
        ui!(Column {
            width: 540,
            height: OVERVIEW_HEIGHT,
            corner_radius: 36,
            padding: (if cfg!(tizen) { 14 } else { 29 }, 32),
            background: GLASS,
            border: (1, EDGE),
            children: [
                Row {
                    width: Fill,
                    height: 92,
                    spacing: 16,
                    align: Align::Center,
                    children: [
                        motion::once("weather", 76).tint(color(TEXT)),
                        Column {
                            spacing: 2,
                            children: [
                                label(format!("{}°C", home.temperature), 46, TEXT)
                                    .id("reading-sun"),
                                label("실내 온도", 19, DIM)
                            ]
                        },
                        spacer(),
                        Column {
                            align: Align::End,
                            spacing: 6,
                            children: [
                                label("우리 집", 32, TEXT).font_weight(FontWeight::SemiBold),
                                label(format!("{}대 연결 중", home.connected()), 20, DIM)
                                    .id("connected")
                            ]
                        }
                    ]
                },
                Row {
                    width: Fill,
                    height: if cfg!(tizen) { 96 } else { 121 },
                    align: Align::Center,
                    spacing: 24,
                    children: [for (symbol, caption, value) in readings {
                        Row {
                            width: 226,
                            spacing: 15,
                            align: Align::Center,
                            children: [
                                Row {
                                    width: 64,
                                    height: 64,
                                    corner_radius: 32,
                                    background: CHIP,
                                    padding: 16,
                                    child: icon(symbol, 32, TEXT),
                                },
                                Column {
                                    spacing: 6,
                                    children: [
                                        label(value, 30, TEXT).id(format!("reading-{symbol}")),
                                        label(caption, 19, DIM),
                                    ],
                                },
                            ],
                        }
                    }]
                },
                Row {
                    height: 1,
                    width: Fill,
                    background: EDGE
                },
                spacer(),
                ZStack {
                    width: Fill,
                    height: 120,
                    children: [
                        if let Some(i) = Scene::ALL.iter().position(|&s| Some(s) == home.scene) {
                            indicator(slot(i), 24, EDGE)
                        },
                        for (i, (scene, symbol)) in Scene::ALL
                            .into_iter()
                            .zip(["sun", "movie", "moon", "away"])
                            .enumerate()
                        {
                            let active = home.scene == Some(scene);
                            Column {
                                at: slot(i),
                                corner_radius: 24,
                                spacing: 12,
                                padding: (18, 0),
                                align: Align::Center,
                                id: format!("scene-{symbol}"),
                                accessible_label: format!("{} 모드", scene.name()),
                                accessible_role: Role::Button,
                                accessible_state: (AccessibleState::Selected, active),
                                focusable: true,
                                feedback: 0.95,
                                on_click: move || panel.send(Command::Scene(scene)),
                                children: [
                                    motion::selected(symbol, 39, active, ACCENT),
                                    label(scene.name(), 22, if active { ACCENT } else { TEXT }),
                                ],
                            }
                        }
                    ]
                }
            ]
        })
    }
}

#[derive(PartialEq)]
struct Thermostat {
    room: Room,
}

impl Component for Thermostat {
    fn view(&self, cx: &Context) -> impl View {
        let panel = cx.environment::<Panel>();
        let home = panel.data.read();
        let climate = home
            .devices
            .iter()
            .filter(|d| d.kind == Kind::Climate)
            .min_by_key(|d| (d.room != self.room, d.room != Room::Living, d.id));
        let room = self.room;
        ui!(Column {
            width: 540,
            height: PANEL_HEIGHT - OVERVIEW_HEIGHT - 24,
            corner_radius: 36,
            padding: (if cfg!(tizen) { 20 } else { 32 }, 32),
            background: GLASS,
            border: (1, EDGE),
            children: [if let Some(d) = climate {
                let (id, v) = (d.id, d.level);
                let dial = d.kind.dial().unwrap();
                let ratio = (v - dial.min) as f32 / (dial.max - dial.min) as f32;
                [
                    Row {
                        width: Fill,
                        height: 68,
                        align: Align::Center,
                        children: [
                            Column {
                                spacing: 4,
                                children: [
                                    label(&d.name, 28, TEXT).font_weight(FontWeight::SemiBold),
                                    label(d.room.name(), 19, DIM),
                                ],
                            },
                            spacer(),
                            devices::Power {
                                device: d.clone(),
                                thermostat: true,
                            },
                        ],
                    },
                    ZStack {
                        width: 476,
                        height: if cfg!(tizen) { 288 } else { 384 },
                        pivot: (0.5, 0.),
                        scale: if cfg!(tizen) { 0.75 } else { 1. },
                        children: [
                            Place {
                                child: Gauge {
                                    ratio,
                                    on: d.on && d.online,
                                },
                                at: (38, 4, 400, 376),
                            },
                            Column {
                                at: (114, 118, 248, 163),
                                spacing: 9,
                                align: Align::Center,
                                children: [
                                    label("희망 온도", 22, DIM),
                                    label(format!("{v}°C"), 62, TEXT).id("climate-level"),
                                    label(
                                        if !d.online {
                                            "연결 끊김"
                                        } else if d.on {
                                            "냉방 중"
                                        } else {
                                            "꺼짐"
                                        },
                                        21,
                                        DIM,
                                    ),
                                ],
                            },
                            Place {
                                at: (146, 306, 66, 66),
                                child: circle(
                                    "climate-less",
                                    "희망 온도 낮추기",
                                    "minus",
                                    move || panel.send(Command::Level(id, v - 1)),
                                )
                                .enabled(d.online && v > dial.min)
                                .width(66)
                                .height(66)
                                .padding(21)
                                .corner_radius(33),
                            },
                            Place {
                                at: (264, 306, 66, 66),
                                child: circle(
                                    "climate-more",
                                    "희망 온도 높이기",
                                    "plus",
                                    move || panel.send(Command::Level(id, v + 1)),
                                )
                                .enabled(d.online && v < dial.max)
                                .width(66)
                                .height(66)
                                .padding(21)
                                .corner_radius(33),
                            },
                            Place {
                                at: (59, 334, 76, 32),
                                child: label(format!("{}°", dial.min), 21, DIM),
                            },
                            Place {
                                at: (356, 334, 76, 32),
                                child: label(format!("{}°", dial.max), 21, DIM)
                                    .text_align(TextAlign::End),
                            },
                        ],
                    },
                    spacer(),
                    Row {
                        width: Fill,
                        align: Align::Center,
                        spacing: 12,
                        children: [
                            icon("snow", 32, if d.on { ACCENT } else { DIM }),
                            label(format!("현재 {} W", d.watts), 22, TEXT),
                            spacer(),
                            action(
                                "climate-open",
                                "상세 보기",
                                "arrow",
                                CHIP,
                                TEXT,
                                move || panel.open(Page::Detail(id, Period::Today)),
                            )
                            .height(58)
                            .corner_radius(29)
                            .padding((0, 24)),
                        ],
                    },
                ]
            } else {
                [
                    label("에어컨", 30, TEXT),
                    spacer(),
                    product(Kind::Climate, 260),
                    label("등록된 에어컨이 없습니다.", 23, DIM),
                    spacer(),
                    action(
                        "manage-climate",
                        "기기 등록",
                        "plus",
                        CHIP,
                        TEXT,
                        move || panel.open(Page::Add(room)),
                    ),
                ]
            }]
        })
    }
}

#[derive(PartialEq)]
struct Gauge {
    ratio: f32,
    on: bool,
}

impl Component for Gauge {
    fn view(&self, _: &Context) -> impl View {
        let mut shapes = vec![Shape::arc((200., 200.), 185., 140., 260.).stroke(3., EDGE)];
        let active = if self.on { self.ratio } else { 0. };
        if active > 0. {
            shapes.push(
                Shape::arc((200., 200.), 185., 140., 260. * active)
                    .cap(StrokeCap::Round)
                    .stroke(4., color(ACCENT)),
            );
        }
        for i in 0..=60 {
            let a = i as f32 / 60.;
            let (sin, cos) = (140. + 260. * a).to_radians().sin_cos();
            let point = |r: f32| (200. + r * cos, 200. + r * sin);
            let ink = if self.on && a <= active {
                color(ACCENT)
            } else {
                Color::rgba(1., 1., 1., 0.38)
            };
            shapes.push(
                Shape::path(point(if i % 5 == 0 { 149. } else { 156. }))
                    .line_to(point(166.))
                    .stroke(2., ink),
            );
        }
        ui!(Canvas {
            width: 400,
            height: 376,
            view_box: (400., 376.),
            draw_synchronously: true,
            shapes
        })
    }
}

#[derive(PartialEq)]
pub(super) struct Activity;
impl Component for Activity {
    fn view(&self, cx: &Context) -> impl View {
        let panel = cx.environment::<Panel>();
        let data = panel.data.read();
        let page = motion::Pages::new(cx);
        let count = data.events.len().div_ceil(6);
        let index = page.get().min(count.saturating_sub(1));
        ui!(Row {
            width: Fill,
            height: 612,
            spacing: 20,
            children: [
                Column {
                    width: 820,
                    clip: true,
                    layout_transition: &page.slide(cx),
                    height: 612,
                    padding: 28,
                    background: GLASS,
                    border: (1, EDGE),
                    corner_radius: 26,
                    spacing: 12,
                    children: [
                        Row {
                            width: Fill,
                            height: 52,
                            align: Align::Center,
                            spacing: 12,
                            children: [
                                bold("활동 기록", 27),
                                label("최근 30건", 15, DIM),
                                spacer(),
                                if count > 1 {
                                    devices::Pager { page, index, count }
                                },
                            ]
                        },
                        for (i, event) in data.events.iter().enumerate().skip(index * 6).take(6) {
                            Row {
                                width: Fill,
                                height: 70,
                                padding: (0, 20),
                                spacing: 16,
                                align: Align::Center,
                                background: if i == 0 { EDGE } else { CHIP },
                                corner_radius: 16,
                                key: data.events.len() - i,
                                children: [
                                    icon("activity", 23, ACCENT),
                                    label(event, 19, TEXT).id(format!("event-{i}")),
                                    spacer(),
                                    if i == 0 {
                                        label("최근 활동", 15, ACCENT)
                                    },
                                ],
                            }
                        },
                    ]
                },
                Column {
                    width: 376,
                    spacing: 20,
                    children: [energy::Summary { small: true }, voice::Invite]
                },
            ]
        })
    }
}
