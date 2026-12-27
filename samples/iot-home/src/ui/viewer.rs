use super::{devices::Power, energy::History, *};
use riteui::{Canvas, Shape, StrokeCap};

#[derive(PartialEq)]
pub(super) struct Viewer {
    pub id: Id,
    pub period: Period,
}

impl Component for Viewer {
    fn view(&self, cx: &Context) -> impl View {
        let panel = cx.environment::<Panel>();
        let data = panel.data.read();
        let id = self.id;
        let Some(d) = data.find(id) else {
            return back(panel).into_element();
        };
        let confirm = cx.state(|| false);
        let state = if d.online {
            d.kind.power_label(d.on)
        } else {
            "연결 끊김"
        };
        let remove = move || match panel.execute(Command::Remove(id)) {
            Ok(()) => panel.back(),
            Err(error) => Toast::show(&error),
        };
        ui!(Column {
            width: Fill,
            height: 612,
            spacing: 18,
            children: [
                Row {
                    width: Fill,
                    height: 52,
                    spacing: 16,
                    align: Align::Center,
                    children: [
                        back(panel),
                        bold(&d.name, 26).id("viewer-name"),
                        label(d.room.name(), 17, DIM).id("viewer-room"),
                        spacer(),
                        if confirm.get() {
                            [
                                label("사용량과 함께 삭제할까요?", 16, ALERT),
                                action("keep", "취소", "close", CHIP, TEXT, move || {
                                    confirm.set(false)
                                }),
                                action("remove", "삭제", "trash", color(ALERT), NIGHT, remove),
                            ]
                        } else {
                            action("forget", "등록 해제", "trash", CHIP, ALERT, move || {
                                confirm.set(true)
                            })
                        },
                    ]
                },
                Row {
                    height: 542,
                    width: Fill,
                    spacing: 20,
                    children: [
                        Column {
                            width: 436,
                            height: 542,
                            padding: 26,
                            background: GLASS,
                            border: (1, EDGE),
                            corner_radius: 26,
                            spacing: 14,
                            align: Align::Center,
                            children: [
                                Row {
                                    width: Fill,
                                    height: 48,
                                    align: Align::Center,
                                    spacing: 8,
                                    children: [
                                        connection(d.online, 21, ACCENT),
                                        label(
                                            if d.online {
                                                "연결됨"
                                            } else {
                                                "오프라인"
                                            },
                                            17,
                                            DIM
                                        ),
                                        spacer(),
                                        if d.online {
                                            Power {
                                                device: d.clone(),
                                                thermostat: false,
                                            }
                                        }
                                    ]
                                },
                                appliance(d, 240),
                                Row {
                                    height: 44,
                                    align: Align::Center,
                                    spacing: 8,
                                    children: [
                                        if d.online && d.on {
                                            motion::badge(d, ACCENT)
                                        },
                                        bold(state, 25).id("viewer-power"),
                                    ]
                                },
                                label(format!("현재 전력   {} W", d.watts), 17, DIM)
                                    .id("viewer-watts"),
                                if !d.online {
                                    action(
                                        "reconnect",
                                        "다시 연결",
                                        "wifi",
                                        color(ACCENT),
                                        NIGHT,
                                        move || panel.send(Command::Reconnect(id)),
                                    )
                                } else {
                                    label(format!("기기 번호   HM-{id:04}"), 15, DIM)
                                        .margin((14, 0, 0, 0))
                                },
                            ]
                        },
                        Column {
                            width: 760,
                            spacing: 18,
                            children: [
                                Controls { device: d.clone() },
                                History {
                                    usage: d.usage.clone(),
                                    initial_period: self.period
                                },
                            ]
                        },
                    ]
                },
            ]
        })
        .into_element()
    }
}

#[derive(PartialEq)]
struct Controls {
    device: Device,
}

impl Component for Controls {
    fn view(&self, cx: &Context) -> impl View {
        let panel = cx.environment::<Panel>();
        let d = &self.device;
        let (id, v, on) = (d.id, d.level, d.on);
        ui!(Row {
            width: 760,
            height: 226,
            padding: (18, 32),
            spacing: 20,
            align: Align::Center,
            corner_radius: 26,
            background: GLASS,
            border: (1, EDGE),
            children: [if let Some(dial) = d.kind.dial() {
                let fraction = (v - dial.min) as f32 / (dial.max - dial.min) as f32;
                let step = dial.step;
                [
                    Column {
                        width: 296,
                        spacing: 14,
                        children: [
                            bold(dial.label, 23),
                            label(format!("{} – {}{}", dial.min, dial.max, dial.unit), 17, DIM),
                            label(
                                if on {
                                    "설정이 바로 적용됩니다."
                                } else {
                                    "조절하면 전원이 켜집니다."
                                },
                                16,
                                DIM,
                            ),
                        ],
                    },
                    circle("less", "설정 낮추기", "minus", move || {
                        panel.send(Command::Level(id, v.saturating_sub(step)))
                    })
                    .enabled(d.online && v > dial.min)
                    .opacity(if d.online && v > dial.min { 1. } else { 0.4 }),
                    ZStack {
                        width: 220,
                        height: 180,
                        children: [
                            Canvas {
                                at: (0, 0, 220, 180),
                                view_box: (220., 180.),
                                draw_synchronously: true,
                                shapes: vec![
                                    Shape::arc((110., 107.), 88., 145., 250.)
                                        .cap(StrokeCap::Round)
                                        .stroke(12., color(LINE)),
                                    Shape::arc((110., 107.), 88., 145., 250. * fraction)
                                        .cap(StrokeCap::Round)
                                        .stroke(12., color(ACCENT)),
                                ],
                            },
                            Text {
                                at: (30, 71, 160, 61),
                                text: format!("{v}{}", dial.unit),
                                font_weight: FontWeight::Bold,
                                color: color(TEXT),
                                font_size: 35,
                                text_align: TextAlign::Center,
                                vertical_text_align: TextAlign::Center,
                                id: "level",
                            },
                        ],
                    },
                    circle("more", "설정 높이기", "plus", move || {
                        panel.send(Command::Level(id, v + step))
                    })
                    .enabled(d.online && v < dial.max)
                    .opacity(if d.online && v < dial.max { 1. } else { 0.4 }),
                ]
            } else {
                let lock = d.kind == Kind::Lock;
                let (name, symbol) = match (lock, on) {
                    (true, true) => ("잠금 해제", "d-lock-open"),
                    (true, false) => ("잠그기", "d-lock"),
                    (false, true) => ("모니터링 끄기", "stop"),
                    _ => ("모니터링 켜기", "d-camera"),
                };
                [
                    Column {
                        spacing: 14,
                        children: [
                            bold(
                                if lock {
                                    "현관 보안"
                                } else {
                                    "카메라 상태"
                                },
                                24,
                            ),
                            label(
                                if !d.online {
                                    "기기를 다시 연결한 뒤 사용할 수 있어요."
                                } else {
                                    d.kind.power_label(on)
                                },
                                18,
                                DIM,
                            ),
                        ],
                    },
                    spacer(),
                    action("security", name, symbol, color(ACCENT), NIGHT, move || {
                        panel.send(Command::Power(id, !on))
                    })
                    .enabled(d.online)
                    .opacity(if d.online { 1. } else { 0.45 }),
                ]
            },]
        })
    }
}
