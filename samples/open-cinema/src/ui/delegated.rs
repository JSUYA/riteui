//! Keep browsing in the primary window while the selected local trailer plays in PiP.
use super::*;
use riteui::{MediaRole, MediaSession, agent::CapabilityGroup as Group, presentation::*};
pub(crate) const SESSION: MediaSession = MediaSession {
    role: MediaRole::Media,
    handle: None,
};

#[derive(PartialEq)]
struct Preview {
    film: usize,
    #[cfg(tizen)]
    player: crate::player::tizen::MmPlayer,
}

impl Component for Preview {
    fn view(&self, cx: &Context) -> impl View {
        #[cfg(tizen)]
        cx.provide(self.player.clone());
        let outcome = cx.environment::<PresentationOutcome>();
        let [_, _, width, height] = outcome.surface().unwrap().bounds;
        let film = self.film;
        let playing = cx.state(|| Some(film));
        let scale = (width as f32 / W as f32).min(height as f32 / H as f32);
        ui!(ZStack {
            background: Color::hex(BASE),
            width: Fill,
            height: Fill,
            child: ZStack {
                at: ((width - W) / 2, (height - H) / 2, W, H),
                scale,
                children: [if let Some(id) = playing.get() {
                    Place {
                        at: (0, 0, W, H),
                        child: Player {
                            id,
                            playing,
                            #[cfg(not(tizen))]
                            viewport_width: (W as f32 * scale).round() as i32,
                        },
                    }
                } else {
                    button("resume", "다시 재생", "play", true, move || {
                        playing.set(Some(film))
                    })
                    .at((580, 390, 280, 88))
                }]
            }
        })
    }
}

pub(crate) fn run() -> Result<(), String> {
    let grant = crate::host::grant(
        "cinema",
        &[
            "next",
            "previous",
            "tab-home",
            "tab-movies",
            "play",
            "toggle",
            "forward",
            "rewind",
            "exit",
            "resume",
        ],
        &["feature", "picture", "now-playing", "toggle"],
        Group::MediaSession,
    )?;
    let shared = crate::host::Shared::default();
    App::new(Root {
        shared: shared.clone(),
        #[cfg(tizen)]
        player: crate::player::tizen::MmPlayer::open(),
    })
    .title(crate::TITLE)
    .size(crate::SIZE.0, crate::SIZE.1)
    .display_arbiter(LocalDisplay { size: crate::SIZE })
    .presentations(
        PresentationIntent {
            role: PresentationRole::PiP,
            media: Some(SESSION),
            constraints: PresentationConstraints {
                preferred_aspect: Some(W as f32 / H as f32),
                preferred_bounds: Some([1100, 640, 640, 400]),
                preserve_primary: true,
                ..Default::default()
            },
        },
        2,
        move || Preview {
            film: PICKS[shared.get().unwrap().hero.get().0],
            #[cfg(tizen)]
            player: crate::player::tizen::MmPlayer::open(),
        },
    )
    .delegated_agent(None, grant)
    .run()
}
