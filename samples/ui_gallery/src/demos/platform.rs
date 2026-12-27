use super::*;
use hosts::Sandbox;
use riteui::{
    AppWidget, GlSurface, Lottie, MediaSource, MediaSurface, VideoPlayer, VideoSource, WebView,
    WidgetEvent, WidgetStateText,
    adapters::{
        GlCallbacks, GlViewRenderInfo, MediaFrameTransform, RenderingMode, VideoPlayback,
        VideoRenderingMode, VideoSourceOwnership, rgba_frame,
    },
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

pub fn media(cx: &Context, log: EventLog) -> impl View {
    let source = cx.memo((), |_| MediaSource::default());
    let running = cx.state(|| true);
    let flipped = cx.state(|| false);
    let output = source.clone();
    cx.task((), move || async move {
        let background = image::RgbaImage::from_fn(800, 350, |u, v| {
            image::Rgba([
                46 + (u * 64 / 800) as u8,
                48 + (v * 112 / 350) as u8,
                180,
                255,
            ])
        });
        let ball = image::RgbaImage::from_fn(124, 124, |u, v| {
            let distance = (u as f32 - 61.5).hypot(v as f32 - 61.5);
            image::Rgba([255, 204, 96, ((61.5 - distance) * 255.) as u8])
        });
        let mut x = 0;
        loop {
            if running.get() && output.attached() {
                let mut frame = background.clone();
                image::imageops::overlay(&mut frame, &ball, 13 + x * 800 / 256, 113);
                output.submit(
                    rgba_frame(800, 350, frame.into_raw(), MediaFrameTransform::Identity)
                        .expect("the gallery image has fixed dimensions"),
                );
                x = (x + 3) % 208;
            }
            sleep(Duration::from_millis(34)).await;
        }
    });
    Column::new()
        .width(Fill)
        .align(Align::Center)
        .spacing(15)
        .child(
            MediaSurface::new(source)
                .flip_horizontal(flipped.get())
                .id("stream")
                .accessible_label("실시간 프레임")
                .width(Fill)
                .height(175),
        )
        .child(
            Row::new()
                .spacing(12)
                .child(button(
                    "run",
                    if running.get() {
                        "일시 정지"
                    } else {
                        "재생"
                    },
                    move || {
                        running.set(!running.get());
                        log.record("playing", running.get());
                    },
                ))
                .child(button("flip", "좌우 반전", move || {
                    flipped.set(!flipped.get());
                    log.record("flip_horizontal", flipped.get());
                })),
        )
}

struct Player {
    preview: riteui::Controller<Lottie>,
    status: State<&'static str>,
    log: EventLog,
}

impl VideoPlayback for Player {
    fn play(&self) {
        self.preview.play();
        self.status.set("재생 중");
        self.log.record("play", "VideoPlayer");
    }
    fn pause(&self) {
        self.preview.pause();
        self.status.set("일시 정지");
        self.log.record("pause", "VideoPlayer");
    }
    fn stop(&self) {
        self.preview.stop();
        self.status.set("정지");
        self.log.record("stop", "VideoPlayer");
    }
}

pub fn video(cx: &Context, log: EventLog) -> impl View {
    let status = cx.state(|| "준비");
    let preview = cx.controller::<Lottie>();
    let player = cx.memo((), |_| Player {
        preview,
        status,
        log,
    });
    let ctrl = cx.controller::<VideoPlayer>();
    static SESSION: u8 = 0;
    let source = VideoSource::new(
        "gallery",
        std::ptr::from_ref(&SESSION).cast_mut().cast(),
        VideoSourceOwnership::External,
        VideoRenderingMode::Underlay,
    )
    .unwrap();
    Column::new()
        .align(Align::Center)
        .spacing(16)
        .child(
            ZStack::new()
                .width(274)
                .height(152)
                .background(Color::hex(INK))
                .corner_radius(15)
                .child(
                    VideoPlayer::with_playback(source, player)
                        .id("video")
                        .width(Fill)
                        .height(Fill)
                        .accessible_label("로컬 플레이어")
                        .controller(ctrl)
                        .on_ready(move || log.record("on_ready", "VideoPlayer")),
                )
                .child(
                    Lottie::new(asset("orbit.json"))
                        .controller(preview)
                        .id("video-preview")
                        .at((61, 0))
                        .width(152)
                        .height(152)
                        .loops(-1)
                        .stop_at(riteui::StopBehavior::FirstFrame)
                        .accessible_hidden(true),
                )
                .child(
                    title(status.get(), 14)
                        .color(Color::hex(WHITE))
                        .at((12, 119))
                        .id("playback"),
                ),
        )
        .child(
            Row::new()
                .spacing(12)
                .child(tool("play", "play", "재생", false, move || ctrl.play()))
                .child(tool("pause", "pause", "일시 정지", false, move || {
                    ctrl.pause()
                }))
                .child(tool("stop", "stop", "정지", false, move || ctrl.stop())),
        )
}

fn triggers(items: &[(&'static str, &str)], send: impl Fn(&'static str) + 'static) -> Flex {
    let send = std::rc::Rc::new(send);
    let mut pad = Flex::new()
        .direction(riteui::FlexDirection::Row)
        .wrap(riteui::FlexWrap::Wrap)
        .justify(riteui::FlexJustify::Center)
        .width(Fill);
    for &(key, name) in items {
        let send = send.clone();
        pad = pad.child(
            action(format!("send-{key}"), name, move || send(key))
                .height(36)
                .margin(3)
                .padding((0, 11))
                .border(1, Color::hex(LINE))
                .background(Color::hex(WHITE))
                .child(label(name, 14, INK)),
        );
    }
    pad
}

pub fn web(cx: &Context, log: EventLog) -> impl View {
    let host = cx.environment::<Sandbox>();
    let status = cx.state(|| "gallery://local · 로컬 이벤트 테스트".to_owned());
    let page = WebView::html(include_str!("../../assets/button.html"))
        .width(Fill)
        .height(84)
        .visible(cfg!(target_os = "macos"))
        .id("web")
        .accessible_label("로컬 웹 페이지 클릭 횟수")
        .background_of_page(Color::hex(LILAC))
        .on_load_start(move |v| log.record("on_load_start", v))
        .on_load_progress(move |v| log.record("on_load_progress", v))
        .on_load_finish(move |v| log.record("on_load_finish", v))
        .on_url_change(move |v| log.record("on_url_change", v))
        .on_load_error(move |v| log.record("on_load_error", v.description))
        .on_over_scroll(move |v| log.record("on_over_scroll", format!("{v:?}")))
        .on_scroll_edge(move |v| log.record("on_scroll_edge", format!("{v:?}")))
        .on_fullscreen_change(move |v| log.record("on_fullscreen_change", v))
        .on_find(move |v| log.record("on_find", v))
        .on_crash(move || log.record("on_crash", "local"))
        .on_message("gallery", move |v| log.record("on_message", v))
        .on_alert(move |v| {
            log.record("on_alert", v);
            false
        })
        .on_confirm(move |v| {
            log.record("on_confirm", v);
            false
        })
        .on_prompt(move |(text, value)| {
            log.record("on_prompt", format!("{text} · {value}"));
            false
        })
        .on_geolocation(move |(host, protocol)| {
            log.record("on_geolocation", format!("{protocol}://{host} · 거부"));
            false
        });
    #[cfg(target_os = "macos")]
    let page = page.on_click(host.webkit(cx, status));
    Column::new()
        .width(Fill)
        .align(Align::Center)
        .spacing(10)
        .child(page)
        .child(label(status.get(), 14, MUTED).id("web-status"))
        .child(triggers(
            &[
                ("load", "로드"),
                ("error", "오류"),
                ("scroll", "스크롤"),
                ("find", "찾기"),
                ("full", "전체 화면"),
                ("crash", "종료"),
                ("geo", "위치 요청"),
                ("message", "메시지"),
                ("alert", "Alert"),
                ("confirm", "Confirm"),
                ("prompt", "Prompt"),
            ],
            move |key| host.web_event(key),
        ))
}

pub fn widget(cx: &Context, log: EventLog) -> impl View {
    let host = cx.environment::<Sandbox>();
    let ctrl = cx.controller::<AppWidget>();
    let state = cx.state(|| None);
    let provider = host.clone();
    let current = state.get();
    let retrying = cx.state(|| false);
    let panel = AppWidget::new("gallery", "local", "", [190, 54], 5.)
        .width(190)
        .height(54)
        .id("widget")
        .accessible_label("로컬 위젯 연결 및 갱신")
        .on_touch_event(move |e| {
            if e.state == riteui::PointState::Started {
                retrying.set(ctrl.is_faulted());
            }
            true
        })
        .on_click(move || match current {
            // The native retry overlay already restarted the widget on pointer release.
            _ if retrying.get() => retrying.set(false),
            Some(WidgetEvent::Faulted) => ctrl.restart(),
            None | Some(WidgetEvent::Deleted | WidgetEvent::CreationAborted) => {
                provider.widget_event(WidgetEvent::Added);
            }
            _ => provider.widget_event(WidgetEvent::ContentUpdated),
        })
        .controller(ctrl)
        .background(Color::hex(0x5144ad))
        .corner_radius(12)
        .on_event(move |event| {
            state.set(Some(event));
            log.record("on_event", format!("{event:?}"));
        });
    let panel = if matches!(
        current,
        Some(WidgetEvent::Faulted | WidgetEvent::CreationAborted)
    ) {
        panel.state_text(WidgetStateText::Retry, "재시도")
    } else {
        panel.state_text(WidgetStateText::Loading, "연결 대기")
    };
    Column::new()
        .width(Fill)
        .align(Align::Center)
        .spacing(10)
        .child(panel)
        .child(
            title(
                current.map_or_else(|| "Loading".into(), |e| format!("{e:?}")),
                16,
            )
            .id("widget-state"),
        )
        .child(triggers(
            &[
                ("add", "연결"),
                ("update", "갱신"),
                ("period", "주기 변경"),
                ("fault", "오류"),
                ("retry", "재시도"),
                ("abort", "중단"),
                ("delete", "삭제"),
            ],
            move |key| {
                host.widget_event(match key {
                    "add" => WidgetEvent::Added,
                    "update" => WidgetEvent::ContentUpdated,
                    "period" => WidgetEvent::UpdatePeriodChanged,
                    "fault" => WidgetEvent::Faulted,
                    "abort" => WidgetEvent::CreationAborted,
                    "delete" => WidgetEvent::Deleted,
                    _ => {
                        if ctrl.is_faulted() {
                            ctrl.restart();
                        } else if state.get() == Some(WidgetEvent::CreationAborted) {
                            host.widget_event(WidgetEvent::Added);
                        } else {
                            log.record("restart", "오류 상태에서 재시도할 수 있습니다");
                        }
                        return;
                    }
                });
            },
        ))
}

struct Draw(Arc<AtomicUsize>);
impl GlCallbacks for Draw {
    fn init(&mut self, _: &GlViewRenderInfo) {}
    fn render_frame(&mut self, _: &GlViewRenderInfo) -> bool {
        self.0.fetch_add(1, Ordering::Relaxed);
        true
    }
    fn terminate(&mut self) {}
}

pub fn gl(cx: &Context, log: EventLog) -> impl View {
    let frames = cx.memo((), |_| Arc::new(AtomicUsize::new(0)));
    let count = cx.state(|| 0);
    let rendered = cx.state(|| 0);
    let observed = frames.clone();
    cx.task((), move || async move {
        loop {
            sleep(Duration::from_millis(100)).await;
            let n = observed.load(Ordering::Relaxed);
            if rendered.get() != n {
                rendered.set(n);
                log.record("render_frame", n);
            }
        }
    });
    let ctrl = cx.controller::<GlSurface>();
    Column::new()
        .align(Align::Center)
        .spacing(16)
        .child(
            ZStack::new()
                .width(234)
                .height(108)
                .background(Color::hex(0x292454))
                .corner_radius(14)
                .child(
                    GlSurface::new(Draw((*frames).clone()))
                        .rendering(RenderingMode::OnDemand)
                        .width(Fill)
                        .height(Fill)
                        .id("surface")
                        .accessible_label("GL 표면")
                        .controller(ctrl),
                )
                .child(
                    title(format!("GL  ·  {}", rendered.get()), 28)
                        .color(Color::hex(WHITE))
                        .width(Fill)
                        .height(Fill)
                        .text_align(TextAlign::Center)
                        .id("frames"),
                ),
        )
        .child(label(format!("렌더 요청 {}회", count.get()), 16, MUTED))
        .child(button("render", "프레임 요청", move || {
            ctrl.render();
            count.update(|n| *n += 1);
            log.record("render", count.get());
        }))
}
