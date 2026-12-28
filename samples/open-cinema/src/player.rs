#[cfg(tizen)]
pub(crate) mod tizen;
#[cfg(any(tizen, test))]
mod yuv;

use crate::{H, W, catalog::*, ui::*};
#[cfg(any(tizen, not(riteui_ai_native)))]
use riteui::adapters::rgba_frame;
#[cfg(all(not(tizen), riteui_ai_native))]
use riteui::adapters::shared_rgba_frame as rgba_frame;
use riteui::{
    Control, KeyState, MediaSource, MediaSurface, Vec2, adapters::MediaFrameTransform,
    linear_gradient, prelude::*,
};
use std::time::{Duration, Instant};

#[derive(PartialEq)]
pub struct Player {
    pub id: usize,
    pub playing: State<Option<usize>>,
    #[cfg(not(tizen))]
    pub viewport_width: i32,
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Loading,
    Playing,
    Paused,
    Ended,
    Error(&'static str),
}

#[derive(Clone, Copy, PartialEq)]
struct Transport {
    request: State<(u32, u32, bool)>,
    position: State<u32>,
    phase: State<Phase>,
}

impl Transport {
    fn seek(self, second: u32) {
        let paused = self.phase.get() == Phase::Paused;
        self.phase.set(Phase::Loading);
        self.position.set(second);
        self.request.update(|(start, nonce, hold)| {
            *start = second;
            *nonce += 1;
            *hold = paused;
        });
    }

    fn toggle(self) {
        match self.phase.get() {
            Phase::Loading => (),
            Phase::Playing => self.phase.set(Phase::Paused),
            Phase::Paused => self.phase.set(Phase::Playing),
            _ => self.seek(0),
        }
    }

    #[cfg(not(tizen))]
    async fn stream(
        self,
        source: std::rc::Rc<MediaSource>,
        id: usize,
        start: u32,
        viewport_width: i32,
    ) -> Phase {
        use crate::media::*;
        use std::sync::mpsc::TryRecvError;
        let mut decoder = match background(move || Decoder::open(id, start, viewport_width)).await {
            Ok(d) => d,
            Err(e) => {
                eprintln!("{}: {e}", env!("CARGO_PKG_NAME"));
                return Phase::Error(
                    "영상을 열 수 없습니다. FFmpeg 설치와 영상 파일을 확인하세요.",
                );
            }
        };
        let interval = Duration::from_secs_f64(1. / FPS as f64);
        let mut due = Instant::now();
        let mut frames = 0;
        let mut last = due;
        loop {
            if self.phase.get() == Phase::Paused {
                sleep(Duration::from_millis(50)).await;
                due = Instant::now();
                last = due;
                continue;
            }
            if decoder.refresh().is_err() {
                return Phase::Error("라이브 재생 목록을 갱신할 수 없습니다.");
            }
            match decoder.frames.try_recv() {
                Ok(bytes) => {
                    let Some(frame) = rgba_frame(
                        decoder.size.0,
                        decoder.size.1,
                        bytes,
                        MediaFrameTransform::Identity,
                    ) else {
                        return Phase::Error("영상 프레임 크기가 올바르지 않습니다.");
                    };
                    source.submit(frame);
                    if frames == 0 {
                        self.phase.set(if self.request.get().2 {
                            Phase::Paused
                        } else {
                            Phase::Playing
                        });
                        due = Instant::now();
                    }
                    frames += 1;
                    if frames % FPS == 0 {
                        self.position.set(start + frames / FPS);
                    }
                    last = Instant::now();
                    due = (due + interval).max(last);
                    sleep(
                        due.saturating_duration_since(last)
                            .max(Duration::from_millis(1)),
                    )
                    .await;
                }
                Err(TryRecvError::Empty) if last.elapsed() < Duration::from_secs(8) => {
                    sleep(Duration::from_millis(8)).await
                }
                Err(TryRecvError::Disconnected)
                    if id != LIVE && decoder.finished() && frames == (SECONDS - start) * FPS =>
                {
                    self.position.set(SECONDS);
                    return Phase::Ended;
                }
                Err(_) => return Phase::Error("영상 재생이 중단되었습니다. 다시 시도하세요."),
            }
        }
    }
}

impl Component for Player {
    fn view(&self, cx: &Context) -> impl View {
        let t = Transport {
            request: cx.state(|| (0, 0, false)),
            phase: cx.state(|| Phase::Loading),
            position: cx.state(|| 0),
        };
        let id = self.id;
        let live = id == LIVE;
        let video_height = W * 9 / 16;
        // The Tizen emulator overlays its navigation buttons in the bottom right.
        let bottom = if cfg!(tizen) { H - 24 } else { H };
        let playing = self.playing;
        let request = t.request.get();
        let source = cx.memo((), |_| MediaSource::default());
        let output = source.clone();
        let picture = MediaSurface::new(source);
        #[cfg(riteui_ai_native)]
        let picture = picture.media_session(crate::ui::delegated::SESSION);
        #[cfg(tizen)]
        let player = cx.environment::<tizen::MmPlayer>();
        #[cfg(not(tizen))]
        let viewport_width = self.viewport_width;
        cx.task((id, request), move || async move {
            #[cfg(tizen)]
            let phase = player.stream(t, output, id, request.0).await;
            #[cfg(not(tizen))]
            let phase = t.stream(output, id, request.0, viewport_width).await;
            t.phase.set(phase);
        });

        let phase = t.phase.get();
        let scrub = cx.state(|| None::<u32>);
        let seconds = scrub.get().unwrap_or_else(|| t.position.get());
        let seek = cx.controller::<ZStack>();
        let played = seconds.min(SECONDS) as i32 * (W - 2 * MARGIN) / SECONDS as i32;
        let (name, symbol) = match phase {
            Phase::Playing => ("일시 정지", "pause"),
            Phase::Paused => ("계속 재생", "play"),
            Phase::Error(_) => ("다시 시도", "restart"),
            Phase::Ended => ("다시 재생", "restart"),
            Phase::Loading => ("불러오는 중", "play"),
        };
        let back = move || playing.set(None);
        let skip =
            move |step: i32| t.seek((seconds as i32 + step).clamp(0, SECONDS as i32 - 1) as u32);
        ui!(ZStack {
            width: W,
            height: H,
            id: "player",
            background: Color::hex(0x000000),
            focusable: true,
            autofocus: true,
            on_key: move |key| {
                if key.state != KeyState::Down {
                    return false;
                }
                match key.name.as_str() {
                    "Left" if !live => skip(-10),
                    "Right" if !live => skip(10),
                    "space" | "Space" | " " if !live => t.toggle(),
                    _ => return false,
                }
                true
            },
            children: [
                picture
                    .at((0, (H - video_height) / 2, W, video_height))
                    .id("picture")
                    .accessible_label(FILMS[id].title),
                Row {
                    at: (0, 0, W, 135),
                    background: linear_gradient(
                        (0., -0.5),
                        (0., 0.5),
                        [(0., shade(0.95)), (1., shade(0.))]
                    )
                },
                round("exit", "재생 닫기", "back", 52, back)
                    .at((48, 30, 52, 52))
                    .background(shade(0.55)),
                bold(FILMS[id].title, 24)
                    .at((118, 32, 720, 48))
                    .id("now-playing"),
                label(
                    if live {
                        "LIVE    ·    테스트 방송"
                    } else {
                        "미리보기    ·    무음"
                    },
                    18,
                    WHITE
                )
                .text_align(TextAlign::End)
                .at((1020, 32, 350, 48)),
                if let Phase::Error(message) = phase {
                    [
                        bold(message, 24)
                            .id("error")
                            .text_align(TextAlign::Center)
                            .at((120, H / 2 - 100, 1200, 70)),
                        button("retry", "다시 시도", "restart", true, move || {
                            t.toggle()
                        })
                        .at((633, H / 2 + 10)),
                    ]
                } else if phase == Phase::Loading {
                    label("영상을 불러오는 중", 21, DIM)
                        .text_align(TextAlign::Center)
                        .id("loading")
                        .at((420, H / 2 - 35, 600, 70))
                } else if phase == Phase::Ended {
                    button("again", "다시 재생", "restart", true, move || {
                        t.toggle()
                    })
                    .at((633, H / 2 - 26))
                },
                Row {
                    at: (0, H - 224, W, 224),
                    background: linear_gradient(
                        (0., -0.5),
                        (0., 0.5),
                        [(0., shade(0.)), (1., shade(1.))]
                    )
                },
                if live {
                    [
                        Row {
                            at: (MARGIN, bottom - 129, 190, 40),
                            spacing: 12,
                            align: Align::Center,
                            children: [
                                glyph("live", 25, 25).tint(Color::hex(RED)),
                                bold("실시간", 19).height(38),
                            ],
                        },
                        label(
                            format!("시청 시간   {:02}:{:02}", seconds / 60, seconds % 60),
                            18,
                            WHITE,
                        )
                        .at((MARGIN, bottom - 76, 480, 42))
                        .id("time"),
                    ]
                } else {
                    [
                        ZStack {
                            at: (MARGIN, bottom - 154, W - 2 * MARGIN, 42),
                            id: "seek",
                            controller: seek,
                            accessible_role: riteui::Role::Adjustable,
                            accessible_label: "재생 위치",
                            accessible_value: format!("{seconds}초 / {SECONDS}초"),
                            on_touch_event: move |e| {
                                use riteui::PointState::*;
                                let [x, y] = e.point.position;
                                let Some(Some(fraction)) =
                                    seek.read(|bar| bar.horizontal_fraction(Vec2::new(x, y)))
                                else {
                                    scrub.set(None);
                                    return false;
                                };
                                let second = ((fraction * SECONDS as f32) as u32).min(SECONDS - 1);
                                match e.state {
                                    Started | Motion => scrub.set(Some(second)),
                                    Finished => {
                                        scrub.set(None);
                                        t.seek(second);
                                    }
                                    Interrupted | Leave => scrub.set(None),
                                    Stationary => (),
                                }
                                true
                            },
                            children: [
                                Row {
                                    at: (0, 19, W - 2 * MARGIN, 5),
                                    background: Color::rgba(1., 1., 1., 0.38),
                                    corner_radius: 3,
                                },
                                Row {
                                    at: (0, 19, played, 5),
                                    background: Color::hex(RED),
                                    corner_radius: 3,
                                },
                                Row {
                                    at: (played - 6, 15, 13, 13),
                                    corner_radius: 7,
                                    background: Color::hex(RED),
                                },
                            ],
                        },
                        Row {
                            at: (MARGIN, bottom - 106, 552, 62),
                            align: Align::Center,
                            spacing: 16,
                            children: [
                                round("toggle", name, symbol, 56, move || t.toggle())
                                    .enabled(phase != Phase::Loading),
                                round("rewind", "10초 전", "rewind", 48, move || skip(-10)),
                                round("forward", "10초 후", "forward", 48, move || skip(10)),
                                label(format!("00:{seconds:02}   /   00:{SECONDS}"), 19, WHITE)
                                    .height(44)
                                    .id("time"),
                            ],
                        },
                    ]
                },
                label(FILMS[id].credit, 14, DIM)
                    .text_align(TextAlign::End)
                    .at((620, bottom - 96, 755, 42))
            ]
        })
    }
}
