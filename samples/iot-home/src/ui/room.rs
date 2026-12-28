use super::devices::{Pager, Tile};
use super::*;
use riteui::ScrollBarVisibility;

const PHOTO_WIDTH: i32 = 1076;
const PHOTO_HEIGHT: i32 = PANEL_HEIGHT - 24 - 384;

#[derive(PartialEq)]
pub(super) struct RoomView {
    pub room: State<Room>,
    pub page: motion::Pages,
    pub expanded: State<bool>,
}

impl Component for RoomView {
    fn view(&self, cx: &Context) -> impl View {
        let Self {
            room,
            page,
            expanded,
        } = *self;
        let panel = cx.environment::<Panel>();
        let data = panel.data.read();
        let selected = room.get();
        let devices: Vec<_> = data.devices.iter().filter(|d| d.room == selected).collect();
        let count = devices.len().div_ceil(4);
        let index = page.get().min(count.saturating_sub(1));
        let visible = &devices[index * 4..devices.len().min((index + 1) * 4)];
        let large = expanded.get();
        // Leave space for the gallery controls below the expanded photo.
        let (w, h) = if large {
            (1640, PANEL_HEIGHT - 72)
        } else {
            (PHOTO_WIDTH, PHOTO_HEIGHT)
        };
        let scale = w as f32 / PHOTO_WIDTH as f32;
        let photo_height = (h as f32 / scale).round() as i32;
        let current = Room::ALL.iter().position(|&r| r == selected).unwrap();
        let glide = motion::glide();
        let photos = cx.state(|| false);
        let gallery = large && photos.get();
        // Repeat the end photos so each arrow travels one page, including across the seam.
        let room_count = Room::ALL.len();
        let room_index = move |slot: usize| (slot + room_count - 1) % room_count;
        let slide = cx.state(|| current + 1);
        let strip = cx.controller::<PageView>();
        let select = move |slot: usize| {
            let index = room_index(slot);
            if slide.get() != slot {
                slide.set(slot);
            }
            if room.get() != Room::ALL[index] {
                room.set(Room::ALL[index]);
                page.reset(index < current);
            }
        };
        let connected = devices.iter().filter(|d| d.online).count();
        let light = devices
            .iter()
            .filter(|d| d.kind == Kind::Lamp && d.online)
            .map(|d| if d.on { d.level } else { 0 })
            .max()
            .unwrap_or(100);
        // A stable page size keeps the scroll offset intact while zooming from the right edge.
        let content_slide = page.slide(cx);
        let viewport = ui!(PageView {
            id: "room-photos",
            at: (1640 - PHOTO_WIDTH, 0, PHOTO_WIDTH, photo_height),
            pivot: (1., 0.),
            scale,
            animate: glide,
            controller: strip,
            page: slide,
            drag_scroll: true,
            scroll_bar: ScrollBarVisibility::Never,
            on_page_change: move |slot| {
                // During initial layout the native page count can still be zero.
                if slot != slide.get() {
                    return;
                }
                let canonical = room_index(slot) + 1;
                if canonical != slot {
                    strip.jump_to(canonical as f32 * PHOTO_WIDTH as f32, 0.);
                }
                select(canonical)
            },
            children: [for slot in 0..room_count + 2 {
                let i = room_index(slot);
                let photo = ["living", "bedroom", "utility", "entry"][i];
                let active = slot == slide.get();
                ZStack {
                    layout_transition: &content_slide,
                    children: [
                        Image {
                            url: asset(&format!("rooms/{photo}.jpg")),
                            fit: if cfg!(tizen) {
                                FittingMode::Cover
                            } else {
                                FittingMode::Fill
                            },
                            premultiply_alpha: false,
                            corner_radius: 40. / scale,
                            opacity: if gallery || !active {
                                1.
                            } else {
                                0.5 + f32::from(light) / 200.
                            },
                            animate: 0.15,
                            load_synchronously: active && !large,
                            release_policy: riteui::ReleasePolicy::Never,
                            accessible_hidden: true,
                            at: (0, 0, PHOTO_WIDTH, photo_height),
                        },
                        if active && !gallery {
                            ZStack {
                                at: (0, 0, PHOTO_WIDTH, photo_height),
                                key: index,
                                children: [
                                    for (device, (x, y)) in
                                        visible.iter().zip(locations(selected, visible))
                                    {
                                        Place {
                                            key: device.id,
                                            at: (
                                                PHOTO_WIDTH * x / 100 - 112,
                                                photo_height * y / 100 - 39,
                                                224,
                                                78,
                                            ),
                                            child: marker(panel, device, large)
                                                .scale(1. / scale)
                                                .animate(glide),
                                        }
                                    },
                                ],
                            }
                        },
                    ],
                }
            }]
        });
        let footer = ui!(Row {
            at: (28, if large { h + 12 } else { h - 88 }, 1584, 60),
            animate: glide,
            layout_transition: &motion::slide(cx, !gallery),
            spacing: 16,
            align: Align::Center,
            children: [
                if gallery {
                    Row {
                        key: "gallery",
                        height: 60,
                        spacing: 16,
                        align: Align::Center,
                        children: [
                            circle("photo-prev", "이전 사진", "back", move || {
                                select(current)
                            })
                            .background(SHADE),
                            label(selected.name(), 22, TEXT)
                                .id("photo-room")
                                .width(100)
                                .text_align(TextAlign::Center),
                            circle("photo-next", "다음 사진", "arrow", move || {
                                select(current + 2)
                            })
                            .background(SHADE),
                        ],
                    }
                } else {
                    Row {
                        key: "status",
                        animate: glide,
                        margin: (0, 0, 0, 1640 - w),
                        height: 60,
                        padding: (0, 22),
                        align: Align::Center,
                        corner_radius: 30,
                        spacing: 10,
                        background: SHADE,
                        border: (1, EDGE),
                        children: [
                            icon(
                                "dot",
                                14,
                                if connected == devices.len() {
                                    0x79f4c0
                                } else {
                                    ALERT
                                },
                            ),
                            label("기기", 20, TEXT),
                            label(devices.len(), 20, TEXT).id("device-count"),
                            label(format!("·  {connected}대 연결"), 20, TEXT),
                        ],
                    }
                },
                spacer(),
                if count > 1 && !gallery {
                    Row {
                        height: 60,
                        padding: (6, 10),
                        corner_radius: 30,
                        background: SHADE,
                        child: Pager { page, index, count },
                    }
                },
                if large {
                    action(
                        "photos",
                        if gallery {
                            "기기 표시"
                        } else {
                            "사진만 보기"
                        },
                        if gallery { "grid" } else { "photo" },
                        SHADE,
                        TEXT,
                        move || photos.set(!gallery),
                    )
                    .height(60)
                    .corner_radius(30)
                },
                Row {
                    height: 60,
                    background: SHADE,
                    corner_radius: 30,
                    padding: (0, 24),
                    border: (1, EDGE),
                    spacing: 14,
                    align: Align::Center,
                    id: "expand-room",
                    focusable: true,
                    accessible_role: Role::Button,
                    accessible_label: if large { "축소" } else { "확대" },
                    accessible_state: (AccessibleState::Expanded, large),
                    feedback: 0.95,
                    on_click: move || {
                        photos.set(false);
                        expanded.set(!large)
                    },
                    children: [
                        label(if large { "축소" } else { "확대" }, 21, TEXT),
                        icon(if large { "collapse" } else { "expand" }, 25, TEXT)
                    ]
                }
            ]
        });
        ui!(Column {
            width: w,
            height: PANEL_HEIGHT,
            spacing: 24,
            children: [
                ZStack {
                    width: w,
                    height: if large { PANEL_HEIGHT } else { h },
                    child: ZStack {
                        at: (w - 1640, 0, 1640, if large { PANEL_HEIGHT } else { h }),
                        children: [
                            viewport,
                            tabs(
                                Room::ALL.into_iter().enumerate().map(|(i, r)| (
                                    i,
                                    format!("room-{}", i + 1),
                                    r.name()
                                )),
                                current,
                                true,
                                move |i| select(i + 1),
                            )
                            .at((1640 - w + 28, 26, 574, 74))
                            .animate(glide),
                            footer,
                        ]
                    }
                },
                if !large {
                    Row {
                        width: PHOTO_WIDTH,
                        height: 384,
                        spacing: 24,
                        children: [
                            Grid {
                                layout_transition: &content_slide,
                                clip: true,
                                columns: [px(252); 2],
                                rows: [px(182); 2],
                                width: 524,
                                height: 384,
                                spacing: 20,
                                children: [
                                    for d in visible {
                                        Place {
                                            key: d.id,
                                            child: Tile {
                                                device: (**d).clone(),
                                                compact: true,
                                            },
                                        }
                                    },
                                    if visible.len() < 4 {
                                        Column {
                                            width: 252,
                                            height: 182,
                                            align: Align::Center,
                                            padding: (46, 0),
                                            spacing: 14,
                                            corner_radius: 30,
                                            background: CHIP,
                                            border: (1, EDGE),
                                            accessible_label: format!(
                                                "{}에 기기 등록",
                                                selected.name()
                                            ),
                                            accessible_role: Role::Button,
                                            key: selected.name(),
                                            id: "add-here",
                                            focusable: true,
                                            feedback: 0.95,
                                            on_click: move || panel.open(Page::Add(selected)),
                                            children: [
                                                icon("plus", 42, DIM),
                                                label("기기 등록", 23, TEXT),
                                            ],
                                        }
                                    },
                                ],
                            },
                            energy::Summary { small: false },
                        ],
                    }
                }
            ]
        })
    }
}

// The four safe areas in each photo are percentages of its display size.
// Reserve the matching appliance's location before placing newly registered devices.
fn locations(room: Room, devices: &[&Device]) -> [(i32, i32); 4] {
    use Kind::*;
    let mut slots = match room {
        Room::Living => [
            (Lamp, 78, 45),
            (Climate, 29, 32),
            (Speaker, 17, 63),
            (Vacuum, 58, 77),
        ],
        Room::Bedroom => [
            (Purifier, 79, 66),
            (Lamp, 24, 43),
            (Climate, 55, 32),
            (Speaker, 34, 72),
        ],
        Room::Utility => [
            (Washer, 46, 65),
            (Lamp, 73, 40),
            (Purifier, 26, 32),
            (Vacuum, 75, 72),
        ],
        Room::Entry => [
            (Lock, 31, 52),
            (Camera, 75, 26),
            (Lamp, 72, 59),
            (Vacuum, 35, 77),
        ],
    }
    .map(Some);
    let mut positions = [None; 4];
    for (position, device) in positions.iter_mut().zip(devices) {
        if let Some(slot) = slots
            .iter_mut()
            .find(|s| s.is_some_and(|(kind, _, _)| kind == device.kind))
        {
            *position = slot.take();
        }
    }
    let mut free = slots.into_iter().flatten();
    positions.map(|position| {
        let (_, x, y) = position
            .or_else(|| free.next())
            .expect("one slot per position");
        (x, y)
    })
}

fn marker(panel: Panel, device: &Device, expanded: bool) -> Row {
    let (id, on) = (device.id, device.on);
    let ink = if !device.online {
        ALERT
    } else if on {
        ACCENT
    } else {
        DIM
    };
    let can_switch = device.online && device.kind != Kind::Lock;
    ui!(Row {
        width: 224,
        height: 78,
        corner_radius: 39,
        background: Color::rgba(0.04, 0.075, 0.115, 0.82),
        border: (1, EDGE),
        align: Align::Center,
        children: [
            Row {
                width: if can_switch { 156 } else { 224 },
                height: 78,
                padding: (0, 0, 0, if expanded { 11 } else { 17 }),
                corner_radius: 39,
                spacing: if expanded { 4 } else { 10 },
                align: Align::Center,
                id: format!("spot-{id}"),
                accessible_role: Role::Button,
                accessible_label: format!("{} · {} 상세", device.name, device.status()),
                focusable: true,
                feedback: 0.96,
                on_click: move || panel.open(Page::Detail(id, Period::Today)),
                children: [
                    if expanded {
                        motion::badge(device, ink)
                    } else {
                        device_icon(device, 32, ink)
                    },
                    Column {
                        width: if can_switch { 94 } else { 123 },
                        spacing: 4,
                        children: [
                            bold(&device.name, 19)
                                .overflow(TextOverflow::Ellipsis)
                                .width(Fill),
                            label(device.status(), 17, ink).id(format!("spot-status-{id}")),
                        ],
                    },
                    if !device.online {
                        icon("wifi-off", 20, ALERT)
                    } else if !can_switch {
                        icon("arrow", 20, DIM)
                    },
                ]
            },
            if can_switch {
                Row {
                    id: format!("spot-power-{id}"),
                    accessible_label: format!("{} 전원", device.name),
                    accessible_role: Role::Switch,
                    accessible_state: (AccessibleState::Checked, on),
                    focusable: true,
                    width: 56,
                    height: 56,
                    corner_radius: 28,
                    background: if on { color(ACCENT) } else { CHIP },
                    padding: 14,
                    feedback: 0.9,
                    animate: 0.12,
                    on_click: move || panel.send(Command::Power(id, !on)),
                    child: icon("power", 28, if on { NIGHT } else { TEXT }),
                }
            }
        ]
    })
}
