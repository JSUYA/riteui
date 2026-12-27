use super::*;

#[derive(PartialEq)]
pub(super) struct Browser;

impl Component for Browser {
    fn view(&self, cx: &Context) -> impl View {
        let panel = cx.environment::<Panel>();
        let home = panel.data.read();
        let room = cx.state(|| None::<Room>);
        let page = motion::Pages::new(cx);
        let query = cx.state(String::new);
        let filter = query.read().trim().to_lowercase();
        let visible: Vec<_> = home
            .devices
            .iter()
            .filter(|d| room.get().is_none_or(|r| d.room == r))
            .filter(|d| d.name.to_lowercase().contains(&filter) || d.kind.name().contains(&filter))
            .collect();
        let count = visible.len().div_ceil(8);
        let index = page.get().min(count.saturating_sub(1));
        ui!(Column {
            width: Fill,
            children: [
                Row {
                    width: Fill,
                    height: 64,
                    align: Align::Center,
                    spacing: 6,
                    children: [
                        bold("내 기기", 24),
                        label(visible.len(), 19, DIM).id("all-count"),
                        Row {
                            width: 280,
                            height: 46,
                            padding: (0, 16),
                            spacing: 12,
                            align: Align::Center,
                            background: CHIP,
                            corner_radius: 23,
                            margin: (0, 0, 0, 16),
                            children: [
                                icon("search", 21, DIM),
                                TextField {
                                    field_feedback: 10,
                                    id: "search",
                                    value: query,
                                    accessible_label: "기기 검색",
                                    placeholder: "기기 검색",
                                    color: color(TEXT),
                                    placeholder_color: color(DIM),
                                    font_size: 17,
                                    vertical_text_align: TextAlign::Center,
                                    height: 46,
                                    weight: 1,
                                    on_change: move |_| page.set(0)
                                },
                                if !filter.is_empty() {
                                    circle("clear", "검색 지우기", "close", move || {
                                        query.set(String::new());
                                        page.set(0)
                                    })
                                    .width(38)
                                    .height(38)
                                    .padding(7)
                                }
                            ]
                        },
                        spacer(),
                        tabs(
                            std::iter::once(None)
                                .chain(Room::ALL.map(Some))
                                .enumerate()
                                .map(|(i, r)| (
                                    r,
                                    format!("filter-{i}"),
                                    r.map_or("전체", Room::name)
                                )),
                            room.get(),
                            false,
                            move |filter| {
                                let order = |r: Option<Room>| r.map(|r| r as usize);
                                page.reset(order(filter) < order(room.get()));
                                room.set(filter)
                            },
                        ),
                        if count > 1 {
                            Pager { page, index, count }
                        },
                    ]
                },
                if visible.is_empty() {
                    Column {
                        width: Fill,
                        height: 230,
                        background: GLASS,
                        corner_radius: 20,
                        padding: 56,
                        align: Align::Center,
                        spacing: 20,
                        children: [
                            label(
                                if filter.is_empty() {
                                    "이 공간에 등록된 기기가 없습니다."
                                } else {
                                    "일치하는 기기가 없습니다."
                                },
                                19,
                                DIM,
                            ),
                            action(
                                "add-filtered",
                                "기기 등록",
                                "plus",
                                color(ACCENT),
                                NIGHT,
                                move || panel.open(Page::Add(room.get().unwrap_or(Room::Living))),
                            ),
                        ],
                    }
                } else {
                    Grid {
                        width: Fill,
                        clip: true,
                        layout_transition: &page.slide(cx),
                        columns: [px(292); 4],
                        rows: [px(266); 2],
                        spacing: 16,
                        children: [for device in visible.into_iter().skip(index * 8).take(8) {
                            Place {
                                key: format!("{:?}-{}", room.get(), device.id),
                                child: Tile {
                                    device: device.clone(),
                                    compact: false,
                                },
                            }
                        }],
                    }
                },
            ]
        })
    }
}

#[derive(PartialEq)]
pub(super) struct Pager {
    pub page: motion::Pages,
    pub index: usize,
    pub count: usize,
}
impl Component for Pager {
    fn view(&self, _: &Context) -> impl View {
        let Self { page, index, count } = *self;
        ui!(Row {
            align: Align::Center,
            spacing: 4,
            children: [
                circle("prev", "이전 페이지", "back", move || page
                    .set(index.saturating_sub(1)))
                .enabled(index > 0)
                .opacity(if index > 0 { 1. } else { 0.32 }),
                label(format!("{}/{}", index + 1, count), 15, DIM)
                    .width(36)
                    .text_align(TextAlign::Center)
                    .id("page-number"),
                circle("next", "다음 페이지", "arrow", move || page
                    .set((index + 1).min(count - 1)))
                .enabled(index + 1 < count)
                .opacity(if index + 1 < count { 1. } else { 0.32 }),
            ]
        })
    }
}

#[derive(PartialEq)]
pub(super) struct Tile {
    pub device: Device,
    pub compact: bool,
}

impl Component for Tile {
    fn view(&self, cx: &Context) -> impl View {
        let panel = cx.environment::<Panel>();
        let d = &self.device;
        let id = d.id;
        let (w, h, margin) = if self.compact {
            (252, 182, 22)
        } else {
            (292, 266, 24)
        };
        let status = format!("{}  ·  {}", d.room.name(), d.status());
        ui!(ZStack {
            width: w,
            height: h,
            corner_radius: if self.compact { 30 } else { 24 },
            background: GLASS,
            border: (1, EDGE),
            feedback: 0.98,
            on_click: move || panel.open(Page::Detail(id, Period::Today)),
            accessible_label: format!("{} 상세", d.name),
            accessible_role: Role::Button,
            focusable: true,
            id: format!("device-{id}"),
            children: [
                if self.compact {
                    Row {
                        at: (20, 18, 62, 62),
                        corner_radius: 31,
                        background: CHIP,
                        padding: 9,
                        child: motion::badge(d, TEXT),
                    }
                } else {
                    Place {
                        child: appliance(d, 156),
                        at: (65, 18, 156, 156),
                    }
                },
                if !self.compact && motion::running(d) {
                    Place {
                        at: (16, 68, 44, 44),
                        child: motion::badge(d, ACCENT),
                    }
                },
                if d.online {
                    Place {
                        child: Power {
                            device: d.clone(),
                            thermostat: false,
                        },
                        at: (w - 82, if self.compact { 22 } else { 10 }, 72, 54),
                    }
                } else {
                    Row {
                        at: (w - 42, 18, 26, 26),
                        padding: 4,
                        corner_radius: 13,
                        background: color(NIGHT),
                        child: icon("wifi-off", 18, ALERT),
                    }
                },
                Place {
                    child: bold(&d.name, if self.compact { 24 } else { 22 })
                        .overflow(TextOverflow::Ellipsis)
                        .id(format!("name-{id}")),
                    at: (margin, h - 84, w - margin * 2, 36)
                },
                Place {
                    child: label(
                        status,
                        if self.compact { 19 } else { 17 },
                        if !d.online {
                            ALERT
                        } else if d.on {
                            ACCENT
                        } else {
                            DIM
                        }
                    )
                    .id(format!("status-{id}")),
                    at: (margin, h - 46, w - margin * 2, 26)
                },
                if !self.compact {
                    Place {
                        child: label(format!("{} W", d.watts), 15, DIM),
                        at: (22, 16, 102, 32),
                    }
                }
            ]
        })
    }
}

#[derive(PartialEq)]
pub(super) struct Power {
    pub device: Device,
    pub thermostat: bool,
}
impl Component for Power {
    fn view(&self, cx: &Context) -> impl View {
        let panel = cx.environment::<Panel>();
        let Device { id, on, .. } = self.device;
        let function = if self.device.kind == Kind::Lock {
            "잠금"
        } else {
            "전원"
        };
        ui!(ZStack {
            width: 72,
            height: 54,
            corner_radius: 24,
            focusable: true,
            accessible_role: Role::Switch,
            accessible_label: format!("{} {function}", self.device.name),
            accessible_state: (AccessibleState::Checked, on),
            id: if self.thermostat {
                "climate-power".into()
            } else {
                format!("power-{id}")
            },
            enabled: self.device.online,
            feedback: 0.90,
            on_click: move || panel.send(Command::Power(id, !on)),
            children: [
                Column {
                    at: (6, 11, 60, 32),
                    background: EDGE,
                    corner_radius: 16
                },
                Column {
                    at: (if on { 37 } else { 9 }, 14, 26, 26),
                    corner_radius: 13,
                    background: color(if on { ACCENT } else { 0xb4bcc5 }),
                    animate: 0.16
                },
            ],
        })
    }
}
