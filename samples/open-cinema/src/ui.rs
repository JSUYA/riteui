use crate::{H, W, catalog::*, player::Player};
use riteui::{
    AccessibleState, AlphaFunction, Easing, KeyState, LayoutBoundsEdge, LayoutBoundsLength,
    LayoutTransition, LayoutTransitionTiming, Motion, Role, layout_bounds_effects, linear_gradient,
    prelude::*,
};

pub const WHITE: u32 = 0xffffff;
pub const DIM: u32 = 0xc9c9d1;
pub const RED: u32 = 0xf52c41;
const BASE: u32 = 0x0e0e12;
pub const MARGIN: i32 = 64;
const STEP: i32 = 266;
const CARD: i32 = 248;
const CARD_H: i32 = 152;

pub fn shade(alpha: f32) -> Color {
    Color::rgba(0.055, 0.055, 0.071, alpha)
}

pub fn label(text: impl ToString, size: i32, rgb: u32) -> Text {
    ui!(Text {
        text,
        font_size: size,
        color: Color::hex(rgb),
        vertical_text_align: TextAlign::Center
    })
}

pub fn bold(text: impl ToString, size: i32) -> Text {
    label(text, size, WHITE).font_weight(FontWeight::Bold)
}

fn art(slug: &str) -> Image {
    ui!(Image {
        url: asset(&format!("art/{slug}.jpg"))
            .to_string_lossy()
            .into_owned(),
        load_synchronously: true,
        release_policy: riteui::ReleasePolicy::Never,
        premultiply_alpha: false,
        fit: FittingMode::Cover,
        accessible_hidden: true
    })
}

pub fn glyph(name: &str, w: i32, h: i32) -> Image {
    ui!(Image {
        url: asset(&format!("icons/{name}.svg"))
            .to_string_lossy()
            .into_owned(),
        width: w,
        height: h,
        fit: FittingMode::Fit,
        decode_at_view_size: true,
        load_synchronously: true,
        release_policy: riteui::ReleasePolicy::Never,
        accessible_hidden: true
    })
}

fn glide() -> Motion {
    Motion::new(0.20).easing(Easing::EaseOutSine)
}

fn slide(cx: &Context, back: bool) -> std::rc::Rc<LayoutTransition> {
    cx.memo(back, |&back| {
        let t = LayoutTransition::new();
        let edge = if back {
            LayoutBoundsEdge::Left
        } else {
            LayoutBoundsEdge::Right
        };
        t.set_enter_bounds_effect(&layout_bounds_effects::slide_from_by(
            edge,
            LayoutBoundsLength::pixel(48.),
            LayoutTransitionTiming::with(0.20, AlphaFunction::Builtin(Easing::EaseOutSine), 0.),
        ));
        t
    })
}

trait Action {
    fn action(self, id: String, name: &str) -> Self;
}
impl<C: riteui::Control> Action for riteui::Widget<C> {
    fn action(self, id: String, name: &str) -> Self {
        self.id(id)
            .accessible_role(Role::Button)
            .accessible_label(name)
            .focusable(true)
            .interaction_style(
                Interaction::Hovered,
                Style::new()
                    .border(2, Color::rgba(1., 1., 1., 0.84))
                    .scale(1.025),
            )
            .interaction_style(
                Interaction::Focused,
                Style::new().border(2, Color::hex(WHITE)),
            )
            .interaction_style(Interaction::Pressed, Style::new().scale(0.95).opacity(0.72))
    }
}

pub fn round(id: &str, name: &str, symbol: &str, size: i32, click: impl Fn() + 'static) -> Row {
    let side = size / 2;
    ui!(Row {
        action: (id.to_string(), name),
        width: size,
        height: size,
        corner_radius: size / 2,
        align: Align::Center,
        padding: (0, (size - side) / 2),
        on_click: click,
        child: glyph(symbol, side, side)
    })
}

pub fn button(
    id: &str,
    text: &str,
    symbol: &str,
    primary: bool,
    click: impl Fn() + 'static,
) -> Row {
    let ink = if primary { BASE } else { WHITE };
    ui!(Row {
        action: (id.to_string(), text),
        height: 52,
        padding: (0, 25),
        spacing: 10,
        align: Align::Center,
        corner_radius: 10,
        background: if primary {
            Color::hex(WHITE)
        } else {
            Color::rgba(0.26, 0.26, 0.29, 0.86)
        },
        on_click: click,
        children: [
            glyph(symbol, 24, 24).tint(Color::hex(ink)),
            bold(text, 19).color(Color::hex(ink)).height(42)
        ]
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Home,
    Movies,
    Series,
    Live,
    Saved,
    Search,
    About,
}
const TABS: [(Tab, &str, &str, i32, i32); 5] = [
    (Tab::Home, "home", "홈", 208, 52),
    (Tab::Movies, "movies", "영화", 274, 68),
    (Tab::Series, "series", "시리즈", 356, 84),
    (Tab::Live, "live", "라이브", 454, 84),
    (Tab::Saved, "saved", "내 리스트", 552, 104),
];

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Nav {
    tab: State<Tab>,
    hero: State<(usize, bool)>,
    query: State<String>,
    detail: State<Option<usize>>,
    playing: State<Option<usize>>,
    saved: State<Vec<usize>>,
}

impl Nav {
    fn select(self, tab: Tab) {
        self.tab.set(tab);
        self.detail.set(None);
    }

    fn back(self) -> bool {
        if self.playing.get().is_some() {
            self.playing.set(None);
            true
        } else if self.detail.get().is_some() {
            self.detail.set(None);
            true
        } else if self.tab.get() != Tab::Home {
            self.select(Tab::Home);
            true
        } else {
            false
        }
    }

    fn open(self, id: usize) {
        self.detail.set(Some(id));
    }

    fn watch(self, id: usize) -> Row {
        if FILMS[id].file.is_some() {
            button(
                "play",
                if id == LIVE {
                    "실시간 시청"
                } else {
                    "재생"
                },
                "play",
                true,
                move || self.playing.set(Some(id)),
            )
        } else {
            official(id)
        }
    }

    fn save(self, id: usize) -> Row {
        let active = self.saved.read().contains(&id);
        round(
            "save",
            if active {
                "내 리스트에서 삭제"
            } else {
                "내 리스트에 추가"
            },
            if active { "check" } else { "plus" },
            52,
            move || {
                self.saved.update(|s| {
                    if active {
                        s.retain(|&n| n != id)
                    } else {
                        s.insert(0, id)
                    }
                })
            },
        )
        .accessible_state(AccessibleState::Checked, active)
        .background(shade(0.55))
        .border(1, Color::rgba(1., 1., 1., 0.65))
    }
}

fn official(id: usize) -> Row {
    button(
        "official",
        "공식 상영 페이지",
        "external",
        FILMS[id].file.is_none(),
        move || {
            let link = format!("https://studio.blender.org/projects/{}/", FILMS[id].slug);
            spawn(async move {
                let ok = background(move || {
                    let command = if cfg!(target_os = "macos") {
                        "open"
                    } else {
                        "xdg-open"
                    };
                    std::process::Command::new(command)
                        .arg(link)
                        .status()
                        .is_ok_and(|s| s.success())
                })
                .await;
                if !ok {
                    Toast::show("브라우저를 열 수 없습니다.");
                }
            });
        },
    )
}

#[derive(PartialEq)]
pub struct Root {
    #[cfg(riteui_ai_native)]
    pub shared: crate::host::Shared<Nav>,
    #[cfg(tizen)]
    pub player: crate::player::tizen::MmPlayer,
}
impl Component for Root {
    fn view(&self, cx: &Context) -> impl View {
        let nav = Nav {
            tab: cx.state(|| Tab::Home),
            hero: cx.state(|| (0, false)),
            query: cx.state(String::new),
            detail: cx.state(|| None),
            playing: cx.state(|| None),
            saved: cx.state(Vec::new),
        };
        #[cfg(riteui_ai_native)]
        self.shared.set(Some(nav));
        cx.provide(nav);
        #[cfg(tizen)]
        cx.provide(self.player.clone());
        let (w, h) = (W as f32, H as f32);
        let viewport = cx.state(|| (w, h));
        let (width, height) = viewport.get();
        ui!(ZStack {
            width: Fill,
            height: Fill,
            background: Color::hex(BASE),
            on_layout: move |r| viewport.set((r.width, r.height)),
            on_key: move |key| {
                key.state == KeyState::Down
                    && matches!(key.name.as_str(), "Escape" | "Back" | "XF86Back")
                    && nav.back()
            },
            child: ZStack {
                at: ((width - w) / 2., (height - h) / 2., w, h),
                scale: (width / w).min(height / h),
                children: [if let Some(id) = nav.playing.get() {
                    Place {
                        at: (0, 0, W, H),
                        child: Player {
                            id,
                            playing: nav.playing,
                            #[cfg(not(tizen))]
                            viewport_width: W,
                        },
                    }
                } else if let Some(id) = nav.detail.get() {
                    Place {
                        at: (0, 0, W, H),
                        child: Detail { id },
                    }
                } else {
                    [
                        if nav.tab.get() == Tab::Home {
                            ScrollView {
                                at: (0, 0, W, H),
                                id: "browse",
                                bounce: false,
                                scroll_bar: riteui::ScrollBarVisibility::Never,
                                child: Column {
                                    width: W,
                                    height: if cfg!(tizen) { 1044 } else { 1012 },
                                    spacing: 22,
                                    children: [
                                        Place {
                                            child: Hero,
                                            width: W,
                                            height: 500,
                                        },
                                        Place {
                                            child: Rail { second: false },
                                            width: W,
                                            height: 208,
                                        },
                                        Place {
                                            child: Rail { second: true },
                                            width: W,
                                            height: 208,
                                        },
                                    ],
                                },
                            }
                        } else {
                            Place {
                                child: Library,
                                at: (0, 0, W, H),
                            }
                        },
                        Place {
                            child: Header,
                            at: (0, 0, W, 100),
                        },
                    ]
                }]
            }
        })
    }
}

#[derive(PartialEq)]
struct Header;
impl Component for Header {
    fn view(&self, cx: &Context) -> impl View {
        let nav = cx.environment::<Nav>();
        let current = nav.tab.get();
        ui!(ZStack {
            width: W,
            height: 100,
            background: linear_gradient(
                (0., -0.5),
                (0., 0.5),
                [(0., shade(0.93)), (1., shade(0.))]
            ),
            children: [
                Row {
                    at: (MARGIN, 23, 118, 50),
                    align: Align::Center,
                    corner_radius: 6,
                    action: ("logo".into(), "오픈 시네마 홈"),
                    on_click: move || nav.select(Tab::Home),
                    child: glyph("open-cinema", 118, 28)
                },
                for (tab, id, name, x, w) in TABS {
                    Row {
                        key: id,
                        at: (x, 24, w, 46),
                        corner_radius: 8,
                        action: (format!("tab-{id}"), name),
                        accessible_state: (AccessibleState::Selected, tab == current),
                        on_click: move || nav.select(tab),
                        child: label(name, 18, if tab == current { WHITE } else { 0xdcdbe1 })
                            .font_weight(if tab == current {
                                FontWeight::Bold
                            } else {
                                FontWeight::Medium
                            })
                            .text_align(TextAlign::Center)
                            .width(Fill)
                            .height(Fill),
                    }
                },
                if let Some((_, _, _, x, w)) = TABS.iter().find(|v| v.0 == current) {
                    Row {
                        at: (*x + 16, 69, *w - 32, 3),
                        background: Color::hex(RED),
                        corner_radius: 2,
                        animate: glide(),
                        id: "tab-line",
                    }
                },
                Row {
                    at: (527, 34, 6, 6),
                    corner_radius: 3,
                    background: Color::hex(RED),
                    accessible_hidden: true
                },
                round("search", "검색", "search", 50, move || nav
                    .select(Tab::Search))
                .at((1238, 22, 50, 50)),
                Row {
                    at: (1310, 23, 70, 48),
                    action: ("about".into(), "프로필과 이용 안내"),
                    corner_radius: 9,
                    align: Align::Center,
                    spacing: 10,
                    padding: (0, 3),
                    on_click: move || nav.select(if current == Tab::About {
                        Tab::Home
                    } else {
                        Tab::About
                    }),
                    children: [glyph("avatar", 38, 38), glyph("down", 16, 16)]
                }
            ]
        })
    }
}

fn backdrop(slug: &str, height: i32) -> ZStack {
    let (image, left) = if slug == FILMS[LLAMIGOS].slug {
        ("llamigos", 420)
    } else {
        (slug, 0)
    };
    ui!(ZStack {
        width: W,
        height,
        accessible_hidden: true,
        hit_test: false,
        children: [
            art(image).at((left, 0, W - left, height)),
            Row {
                at: (left, 0, W - left, height),
                background: linear_gradient(
                    (-0.5, 0.),
                    (0.5, 0.),
                    [
                        (0., shade(1.)),
                        (0.29, shade(0.74)),
                        (0.64, shade(0.04)),
                        (1., shade(0.08))
                    ]
                )
            },
            Row {
                at: (0, 0, W, height),
                background: linear_gradient(
                    (0., -0.5),
                    (0., 0.5),
                    [
                        (0., shade(0.1)),
                        (0.52, shade(0.)),
                        (0.82, shade(0.54)),
                        (1., shade(1.))
                    ]
                )
            }
        ]
    })
}

#[derive(PartialEq)]
struct Hero;
impl Component for Hero {
    fn view(&self, cx: &Context) -> impl View {
        let nav = cx.environment::<Nav>();
        let (index, back) = nav.hero.get();
        let id = PICKS[index];
        let film = &FILMS[id];
        let step = move |back: bool| {
            nav.hero.set((
                (index + if back { PICKS.len() - 1 } else { 1 }) % PICKS.len(),
                back,
            ))
        };
        ui!(ZStack {
            width: W,
            height: 500,
            id: "banner",
            children: [
                ZStack {
                    at: (0, 0, W, 576),
                    id: "banner-art",
                    layout_transition: &slide(cx, back),
                    child: backdrop(film.slug, 576).at((0, 0, W, 576)).key(film.slug),
                },
                Row {
                    at: (MARGIN, 142, 610, 30),
                    align: Align::Center,
                    spacing: 11,
                    children: [
                        Row {
                            width: 4,
                            height: 16,
                            background: Color::hex(RED),
                            corner_radius: 2
                        },
                        bold("오늘의 추천", 15).letter_spacing(1).height(30),
                    ]
                },
                label(
                    film.original.to_uppercase(),
                    if index == 0 { 94 } else { 58 },
                    0xfff6e7
                )
                .letter_spacing(if index == 0 { 9 } else { 2 })
                .font_weight(FontWeight::Bold)
                .font_family("Times New Roman")
                .id("feature")
                .at((60, 172, 655, 108)),
                Row {
                    at: (MARGIN, 282, 660, 34),
                    align: Align::Center,
                    spacing: 16,
                    children: [
                        bold(film.title, 21).height(32),
                        Row {
                            width: 1,
                            height: 14,
                            background: Color::rgba(1., 1., 1., 0.4)
                        },
                        label(film.meta, 16, 0xe4e3e6).height(32),
                    ]
                },
                for (i, line) in film.story.into_iter().enumerate() {
                    label(line, 18, 0xeeeeef).at((MARGIN, 329 + i as i32 * 29, 730, 30))
                },
                Row {
                    at: (MARGIN, 416, 580, 54),
                    align: Align::Center,
                    spacing: 14,
                    children: [
                        nav.watch(id),
                        button("details", "상세 정보", "info", false, move || nav
                            .open(id)),
                        nav.save(id)
                    ]
                },
                Row {
                    at: (1180, 427, 196, 46),
                    align: Align::Center,
                    spacing: 4,
                    children: [
                        round("previous", "이전 배너", "left", 44, move || step(true))
                            .background(shade(0.43)),
                        for (n, i) in PICKS.into_iter().enumerate() {
                            ZStack {
                                key: i,
                                width: 30,
                                height: 38,
                                corner_radius: 8,
                                action: (format!("banner-{n}"), FILMS[i].title),
                                accessible_state: (AccessibleState::Selected, n == index),
                                on_click: move || nav.hero.set((n, n < index)),
                                child: Row {
                                    at: if n == index {
                                        (3, 16, 24, 6)
                                    } else {
                                        (12, 16, 6, 6)
                                    },
                                    corner_radius: 3,
                                    animate: glide(),
                                    background: if n == index {
                                        Color::hex(RED)
                                    } else {
                                        Color::rgba(1., 1., 1., 0.55)
                                    },
                                },
                            }
                        },
                        round("next", "다음 배너", "right", 44, move || step(false))
                            .background(shade(0.43))
                    ]
                }
            ]
        })
    }
}

fn card(nav: Nav, id: usize, prefix: &str) -> ZStack {
    let film = &FILMS[id];
    let mut picture = art(if id == PICKS[0] { "dragon" } else { film.slug });
    if id == BUNNY_ID {
        picture = picture.fit(FittingMode::Fill).crop(0.422, 0., 0.51, 1.);
    }
    ui!(ZStack {
        key: film.slug,
        width: CARD,
        height: CARD_H,
        clip: true,
        corner_radius: 4,
        background: Color::hex(0x212127),
        action: (format!("{prefix}-{}", film.slug), film.title),
        on_click: move || nav.open(id),
        children: [
            picture.at((0, 0, CARD, CARD_H)),
            Row {
                at: (0, 42, CARD, CARD_H - 42),
                accessible_hidden: true,
                background: linear_gradient(
                    (0., -0.5),
                    (0., 0.5),
                    [(0., shade(0.)), (0.58, shade(0.32)), (1., shade(0.94))]
                )
            },
            if id == LIVE {
                Row {
                    at: (14, 13, 68, 25),
                    corner_radius: 5,
                    align: Align::Center,
                    spacing: 5,
                    padding: (0, 8),
                    background: Color::hex(0xd91433),
                    children: [glyph("live", 14, 14), bold("LIVE", 13).height(24)],
                }
            },
            bold(film.title, 20)
                .at((16, CARD_H - 46, CARD - 32, 36))
                .accessible_hidden(true)
        ]
    })
}

#[derive(PartialEq)]
struct Rail {
    second: bool,
}
impl Component for Rail {
    fn view(&self, cx: &Context) -> impl View {
        let nav = cx.environment::<Nav>();
        let offset = cx.state(|| (0usize, false));
        let (start, back) = offset.get();
        let (name, prefix, ids) = if self.second {
            ("애니메이션 단편선", "shorts", [2, 7, 8, 0, 9, 6, 5, 3])
        } else {
            ("지금 뜨는 작품", "hot", [3, 1, 5, 6, LIVE, 0, 2, 8])
        };
        // The second rail starts beside Tizen's system navigation buttons.
        let arrows = if cfg!(tizen) { MARGIN + 222 } else { 1298 };
        let step = move |back: bool| {
            offset.set((
                (start + if back { ids.len() - 1 } else { 1 }) % ids.len(),
                back,
            ))
        };
        ui!(ZStack {
            width: W,
            height: 208,
            children: [
                bold(name, 24).at((MARGIN, 0, 450, 40)),
                round(
                    &format!("{prefix}-back"),
                    "이전 작품",
                    "left",
                    38,
                    move || step(true)
                )
                .at((arrows, 0, 38, 38)),
                round(
                    &format!("{prefix}-next"),
                    "다음 작품",
                    "right",
                    38,
                    move || step(false)
                )
                .at((arrows + 44, 0, 38, 38)),
                ZStack {
                    at: (0, 50, W, 156),
                    layout_transition: &slide(cx, back),
                    child: Row {
                        at: (MARGIN, 0, W - 2 * MARGIN, 154),
                        key: start,
                        spacing: STEP - CARD,
                        children: [for n in 0..5 {
                            card(nav, ids[(start + n) % ids.len()], prefix)
                        }]
                    }
                }
            ]
        })
    }
}

#[derive(PartialEq)]
struct Library;
impl Component for Library {
    fn view(&self, cx: &Context) -> impl View {
        let nav = cx.environment::<Nav>();
        let tab = nav.tab.get();
        let query = nav.query.get();
        let ids: Vec<_> = if tab == Tab::Series {
            vec![DILLAMA, LLAMIGOS]
        } else if tab == Tab::Saved {
            nav.saved.get()
        } else {
            (0..FILMS.len())
                .filter(|&n| match tab {
                    Tab::Movies => n != LIVE && !FILMS[n].series(),
                    Tab::Live => n == LIVE,
                    Tab::Search => FILMS[n].matches(&query),
                    _ => false,
                })
                .collect()
        };
        let featured = match tab {
            Tab::Live => Some(LIVE),
            Tab::Series => Some(LLAMIGOS),
            _ => None,
        };
        let grid_y = if featured.is_some() { 603 } else { 236 };
        let playback = if cfg!(tizen) {
            "Tizen MM Player로 재생합니다."
        } else {
            "재생에는 FFmpeg가 필요합니다."
        };
        let name = match tab {
            Tab::Movies => "영화",
            Tab::Series => "시리즈",
            Tab::Live => "라이브",
            Tab::Saved => "내 리스트",
            Tab::Search => "검색",
            _ => "프로필",
        };
        ui!(ZStack {
            width: W,
            height: H,
            children: [
                if let Some(id) = featured {
                    [
                        backdrop(FILMS[if id == LIVE { BUNNY_ID } else { id }].slug, 580)
                            .at((0, 0, W, 580)),
                        label(name, 20, WHITE)
                            .id("section")
                            .at((MARGIN, 150, 360, 40)),
                        bold(FILMS[id].title, 54).at((MARGIN, 200, 770, 88)),
                        label(FILMS[id].story[0], 19, WHITE).at((MARGIN, 310, 780, 39)),
                        label(FILMS[id].story[1], 19, WHITE).at((MARGIN, 349, 780, 39)),
                        Row {
                            at: (MARGIN, 422, 620, 56),
                            spacing: 14,
                            align: Align::Center,
                            children: [
                                nav.watch(id),
                                button("details", "상세 정보", "info", false, move || {
                                    nav.open(id)
                                }),
                                nav.save(id),
                            ],
                        },
                        bold(
                            if id == LIVE {
                                "실시간 채널"
                            } else {
                                "카미난데스 에피소드"
                            },
                            23,
                        )
                        .at((MARGIN, 540, 480, 42)),
                    ]
                } else {
                    bold(name, 38).at((MARGIN, 128, 350, 64)).id("section")
                },
                if tab == Tab::Search {
                    [
                        TextField {
                            at: (200, 126, 820, 64),
                            value: nav.query,
                            placeholder: "제목 또는 장르 검색",
                            accessible_label: "제목 또는 장르 검색",
                            background: Color::hex(0x27272e),
                            id: "query",
                            padding: (0, 22),
                            color: Color::hex(WHITE),
                            font_size: 22,
                            placeholder_color: Color::hex(DIM),
                            corner_radius: 12,
                            autofocus: true,
                            cursor_color: Color::hex(WHITE),
                            vertical_text_align: TextAlign::Center,
                        },
                        round("clear", "검색어 지우기", "close", 42, move || {
                            nav.query.set(String::new())
                        })
                        .at((1030, 136, 42, 42)),
                    ]
                },
                if tab == Tab::About {
                    [
                    glyph("avatar", 86, 86).at((MARGIN, 240, 86, 86)),
                    bold("게스트", 28).at((178, 238, 560, 45)),
                    label("내 리스트는 앱을 닫을 때까지 유지됩니다.", 18, DIM).at((178, 286, 660, 38)),
                    bold(crate::TITLE, 26).at((MARGIN, 392, 730, 48)).id("app-title"),
                    label("Blender Foundation의 공개 영화와 단편 시리즈를 모은 RiteUI 데모입니다.", 20, DIM).at((MARGIN, 458, 1100, 40)),
                    label("앱에서는 28초 무음 발췌 영상을 재생합니다. 전체 영화는 각 작품의 공식 페이지에서 감상할 수 있습니다.", 20, DIM).at((MARGIN, 505, 1230, 40)),
                    label(format!("{playback} 작품별 출처와 라이선스는 상세 화면과 ASSETS.md에서 확인하세요."), 20, DIM).at((MARGIN, 552, 1230, 40)),
                    button("profile-home", "홈으로", "back", true, move || nav.select(Tab::Home)).at((MARGIN, 650))
                ]
                } else if ids.is_empty() {
                    label(
                        if tab == Tab::Saved {
                            "작품에서 + 버튼을 눌러 내 리스트에 추가하세요."
                        } else {
                            "검색 결과가 없습니다."
                        },
                        22,
                        DIM,
                    )
                    .at((MARGIN, 250, 900, 50))
                    .id("empty")
                } else {
                    for (n, id) in ids.into_iter().enumerate() {
                        card(nav, id, "item").at((
                            MARGIN + n as i32 % 5 * STEP,
                            grid_y + n as i32 / 5 * 205,
                            CARD,
                            CARD_H,
                        ))
                    }
                }
            ]
        })
    }
}

#[derive(PartialEq)]
struct Detail {
    id: usize,
}
impl Component for Detail {
    fn view(&self, cx: &Context) -> impl View {
        let nav = cx.environment::<Nav>();
        let id = self.id;
        let film = &FILMS[id];
        let mode = match film.file {
            None => "공식 상영 페이지에서 감상할 수 있습니다. 브라우저에서 열립니다.",
            Some("bunny.ts") if id == LIVE => "MPEG-TS    ·    로컬 테스트 방송    ·    무음",
            Some("bunny.ts") => "28초 미리보기    ·    MPEG-TS    ·    무음",
            Some(_) if id == LIVE => "HLS LIVE    ·    로컬 테스트 방송    ·    무음",
            Some(file) => {
                if file.ends_with("m3u8") {
                    "28초 미리보기    ·    HLS    ·    무음"
                } else {
                    "28초 미리보기    ·    MP4    ·    무음"
                }
            }
        };
        ui!(ZStack {
            width: W,
            height: H,
            children: [
                backdrop(film.slug, 690).at((0, 0, W, 690)),
                round("back", "뒤로", "back", 52, move || {
                    nav.back();
                })
                    .at((MARGIN, 42, 52, 52))
                    .background(shade(0.6))
                    .autofocus(),
                label(film.original, 20, 0xf7d6bd)
                    .at((MARGIN, 224, 750, 40))
                    .letter_spacing(2),
                bold(film.title, 62).at((MARGIN, 264, 800, 96)).id("title"),
                label(film.meta, 19, WHITE).at((MARGIN, 373, 730, 38)),
                for (i, line) in film.story.into_iter().enumerate() {
                    label(line, 20, 0xeeeeef).at((MARGIN, 436 + i as i32 * 34, 820, 34))
                },
                Row {
                    at: (MARGIN, 550, 850, 54),
                    spacing: 14,
                    align: Align::Center,
                    children: [
                        nav.watch(id),
                        if id != LIVE && film.file.is_some() {
                            official(id)
                        },
                        nav.save(id)
                    ]
                },
                label(mode, 17, DIM).at((MARGIN, 620, 940, 38)).id("format"),
                if film.series() {
                    let other = if id == LLAMIGOS { DILLAMA } else { LLAMIGOS };
                    button("episode", FILMS[other].title, "right", false, move || {
                        nav.open(other)
                    })
                    .at((MARGIN, if cfg!(tizen) { 672 } else { 703 }))
                },
                label(film.credit, 16, DIM)
                    .at((MARGIN, if cfg!(tizen) { 748 } else { 816 }, 1100, 38))
                    .id("credit")
            ]
        })
    }
}

#[cfg(riteui_ai_native)]
pub(crate) mod delegated;
