#[cfg(riteui_ai_native)]
pub(crate) mod delegated;
mod devices;
mod energy;
mod home;
mod kit;
mod motion;
mod register;
mod room;
mod viewer;
mod voice;

use crate::{api::Services, demo, model::*};
use kit::*;
use riteui::{AccessibleState, NavigationTransitionSpec, Role, TransitionEasing, prelude::*};

// Keep the controls above the Tizen emulator's bottom navigation buttons.
const TOP: i32 = if cfg!(tizen) { 20 } else { 60 };
const BOTTOM: i32 = if cfg!(tizen) { 104 } else { 64 };
const SHELL_HEIGHT: i32 = crate::SIZE.1 as i32 - TOP - BOTTOM;
const PANEL_HEIGHT: i32 = SHELL_HEIGHT - 80 - 28;

fn color(rgb: u32) -> Color {
    Color::hex(rgb)
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Home,
    Devices,
    Energy,
    Activity,
    Voice,
    Add(Room),
    Detail(Id, Period),
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Panel {
    data: State<Home>,
    services: State<Services>,
    path: State<Vec<Page>>,
    read_aloud: State<bool>,
}

impl Panel {
    fn open(self, page: Page) {
        self.path.update(|p| {
            if page == Page::Home {
                p.truncate(1);
            } else if matches!(page, Page::Add(_) | Page::Detail(..)) {
                p.push(page);
            } else {
                p.truncate(1);
                p.push(page);
            }
        });
    }

    fn back(self) {
        self.path.update(|p| {
            if p.len() > 1 {
                p.pop();
            }
        });
    }

    fn execute(self, command: Command) -> Result<(), String> {
        #[cfg(riteui_ai_native)]
        delegated::authorize(&command)?;
        let home = self
            .services
            .read()
            .home
            .execute(&self.data.read(), command)?;
        self.data.set(home);
        Ok(())
    }

    fn send(self, command: Command) {
        if let Err(error) = self.execute(command) {
            Toast::show(&error);
        }
    }
}

#[derive(PartialEq)]
pub struct Root {
    pub audio_output: bool,
    #[cfg(riteui_ai_native)]
    pub shared: crate::host::Shared<Panel>,
}

impl Component for Root {
    fn view(&self, cx: &Context) -> impl View {
        let services = cx.state(|| demo::services(self.audio_output));
        let data = cx.state(|| services.read().home.snapshot());
        let path = cx.state(|| vec![Page::Home]);
        let read_aloud = cx.state(|| false);
        let panel = Panel {
            services,
            data,
            path,
            read_aloud,
        };
        #[cfg(riteui_ai_native)]
        self.shared.set(Some(panel));
        cx.provide(panel);
        let (w, h) = (crate::SIZE.0 as f32, crate::SIZE.1 as f32);
        let viewport = cx.state(|| (w, h));
        let (width, height) = viewport.get();
        ui!(ZStack {
            width: Fill,
            height: Fill,
            background: color(NIGHT),
            on_layout: move |r| viewport.set((r.width, r.height)),
            child: ZStack {
                at: ((width - w) / 2., (height - h) / 2., w, h),
                scale: (width / w).min(height / h),
                children: [
                    Image {
                        url: asset("glass.jpg"),
                        fit: if cfg!(tizen) {
                            FittingMode::Cover
                        } else {
                            FittingMode::Fill
                        },
                        at: (0, 0, w, h),
                        premultiply_alpha: false,
                        load_synchronously: true,
                        accessible_hidden: true
                    },
                    Place {
                        child: Shell,
                        at: (64, TOP, 1792, SHELL_HEIGHT),
                    },
                ]
            }
        })
    }
}

#[derive(PartialEq)]
struct Shell;

impl Component for Shell {
    fn view(&self, cx: &Context) -> impl View {
        let path = cx.environment::<Panel>().path;
        let page = path.read().last().copied().unwrap_or(Page::Home);
        let room = cx.state(|| Room::Living);
        // Animate only the incoming content. Leaving controls must immediately stop accepting
        // input and disappear from accessibility and agent lookups, even on a rapid back action.
        let transition = cx.memo((), |_| {
            let spec = NavigationTransitionSpec::new();
            spec.set_duration(0.16);
            let tracks = [
                spec.enter_signal().connect(|(animation, view)| {
                    animation.animate_opacity_between(view, 0.48, 1.);
                    animation.animate_position_y_between(view, 16., 0., TransitionEasing::EaseOut);
                }),
                spec.pop_enter_signal().connect(|(animation, view)| {
                    animation.animate_opacity_between(view, 0.48, 1.);
                    animation.animate_position_y_between(view, -12., 0., TransitionEasing::EaseOut);
                }),
                spec.exit_signal()
                    .connect(|(_, view)| view.set_visible(false)),
                spec.pop_exit_signal()
                    .connect(|(_, view)| view.set_visible(false)),
            ];
            (spec, tracks)
        });
        ui!(Column {
            width: Fill,
            height: Fill,
            spacing: 28,
            children: [
                Header { page, room },
                Row {
                    width: Fill,
                    height: PANEL_HEIGHT,
                    spacing: 40,
                    align: Align::Center,
                    children: [
                        Rail { page },
                        ZStack {
                            width: 1640,
                            height: PANEL_HEIGHT,
                            child: NavigationStack {
                                path,
                                transition: transition.0.clone(),
                                page: move |page| Screen { page: *page, room },
                                at: (0, 0, 1640, PANEL_HEIGHT)
                            }
                        }
                    ]
                }
            ]
        })
    }
}

#[derive(PartialEq)]
struct Screen {
    page: Page,
    room: State<Room>,
}

impl Component for Screen {
    fn view(&self, _: &Context) -> impl View {
        let dashboard = self.page == Page::Home;
        ui!(ZStack {
            width: Fill,
            height: Fill,
            child: Column {
                at: if dashboard {
                    (0, 0, 1640, PANEL_HEIGHT)
                } else {
                    (0, (PANEL_HEIGHT - 826) / 2, 1216, 612)
                },
                pivot: (0., 0.),
                scale: if dashboard { 1. } else { 1640. / 1216. },
                child: match self.page {
                    Page::Devices => devices::Browser,
                    Page::Energy => energy::Report,
                    Page::Activity => home::Activity,
                    Page::Voice => voice::Assistant,
                    Page::Add(room) => register::Register { room },
                    Page::Detail(id, period) => viewer::Viewer { id, period },
                    Page::Home => home::Dashboard { room: self.room },
                },
            }
        })
    }
}

#[derive(PartialEq)]
struct Rail {
    page: Page,
}

impl Component for Rail {
    fn view(&self, cx: &Context) -> impl View {
        let panel = cx.environment::<Panel>();
        let links = [
            (Page::Home, "home", "홈"),
            (Page::Devices, "grid", "기기"),
            (Page::Energy, "bolt", "에너지"),
            (Page::Voice, "mic", "AI 비서"),
        ];
        let selected = match self.page {
            Page::Add(_) | Page::Detail(..) => Page::Devices,
            other => other,
        };
        let slot = |i: usize| (10, 10 + 104 * i as i32, 92, 92);
        ui!(ZStack {
            width: 112,
            height: 424,
            background: CHIP,
            corner_radius: 56,
            border: (1, EDGE),
            children: [
                if let Some(i) = links.iter().position(|link| link.0 == selected) {
                    indicator(slot(i), 46, color(ACCENT))
                },
                for (i, (page, symbol, name)) in links.into_iter().enumerate() {
                    let active = page == selected;
                    Row {
                        key: symbol,
                        at: slot(i),
                        padding: 25,
                        corner_radius: 46,
                        background: if active {
                            Color::rgba(0., 0., 0., 0.)
                        } else {
                            CHIP
                        },
                        id: format!("nav-{symbol}"),
                        accessible_label: name,
                        accessible_role: Role::Button,
                        accessible_state: (AccessibleState::Selected, active),
                        focusable: true,
                        feedback: 0.95,
                        on_click: move || panel.open(page),
                        child: motion::selected(symbol, 42, active, NIGHT),
                    }
                }
            ]
        })
    }
}

#[derive(PartialEq)]
struct Header {
    page: Page,
    room: State<Room>,
}

impl Component for Header {
    fn view(&self, cx: &Context) -> impl View {
        let panel = cx.environment::<Panel>();
        let data = panel.data.read();
        let online = data.hub_online;
        let activity = self.page == Page::Activity;
        let adding = matches!(self.page, Page::Add(_));
        let room = self.room;
        ui!(Row {
            width: Fill,
            height: 80,
            align: Align::Center,
            spacing: 16,
            children: [
                icon("logo", 58, ACCENT),
                bold("Homi", 43).width(414),
                Row {
                    width: 716,
                    height: 76,
                    corner_radius: 38,
                    background: GLASS,
                    border: (1, EDGE),
                    padding: (0, 28),
                    spacing: 16,
                    align: Align::Center,
                    id: "assistant",
                    accessible_role: Role::Button,
                    accessible_label: "AI 비서 열기",
                    focusable: true,
                    feedback: 0.985,
                    on_click: move || panel.open(Page::Voice),
                    children: [
                        icon("spark", 31, ACCENT),
                        label("호미에게 물어보세요", 23, TEXT),
                        spacer(),
                        icon("mic", 30, TEXT)
                    ]
                },
                spacer(),
                connection(online, 26, DIM),
                label(
                    if online {
                        "허브 연결됨"
                    } else {
                        "허브 오프라인"
                    },
                    20,
                    DIM
                )
                .id("hub")
                .margin((0, 16, 0, 0)),
                ZStack {
                    width: 76,
                    height: 76,
                    corner_radius: 38,
                    border: (1, EDGE),
                    background: if activity { color(ACCENT) } else { GLASS },
                    id: "nav-activity",
                    accessible_role: Role::Button,
                    accessible_label: "활동 기록",
                    accessible_state: (AccessibleState::Selected, activity),
                    focusable: true,
                    feedback: 0.95,
                    on_click: move || panel.open(Page::Activity),
                    children: [
                        Place {
                            at: (22, 22, 32, 32),
                            child: motion::selected("bell", 32, activity, NIGHT)
                        },
                        if data.connected() != data.devices.len() {
                            icon("dot", 13, 0xff5646).at((45, 17, 13, 13))
                        }
                    ]
                },
                Row {
                    height: 76,
                    corner_radius: 38,
                    padding: (0, 26),
                    spacing: 14,
                    background: GLASS,
                    border: (1, EDGE),
                    align: Align::Center,
                    id: if adding { "cancel" } else { "register" },
                    accessible_role: Role::Button,
                    focusable: true,
                    accessible_label: if adding {
                        "등록 취소"
                    } else {
                        "기기 등록"
                    },
                    feedback: 0.95,
                    on_click: move || if adding {
                        panel.back()
                    } else {
                        panel.open(Page::Add(room.get()))
                    },
                    children: [
                        icon(if adding { "close" } else { "plus" }, 28, TEXT),
                        label(
                            if adding {
                                "등록 취소"
                            } else {
                                "기기 등록"
                            },
                            23,
                            TEXT
                        )
                    ]
                }
            ]
        })
    }
}
