use super::{hosts::Sandbox, *};
use riteui::{
    Controller, Fill, MediaSource, VideoSource, WidgetEvent,
    adapters::{
        GlCallbacks, GlViewRenderInfo, MediaFrameTransform, RenderingMode, VideoPlayback,
        VideoRenderingMode, VideoSourceOwnership, rgba_frame,
    },
};

pub(super) fn append(tiles: &mut Vec<Column>, cx: &Context, host: &Sandbox, frames: &[ImageUrl]) {
    let source = cx.memo((), |_| MediaSource::default());
    let output = source.clone();
    let provider = host.clone();
    cx.task((), move || async move {
        provider.widget_event(WidgetEvent::Added);
        provider.web_event("load");
        // The offline web host takes an RGBA page texture.
        let page: Vec<u8> = (0..76)
            .flat_map(|y| {
                (0..156).flat_map(move |x| match (x, y) {
                    (_, 0..=15) => [38, 88, 190, 255],
                    (10..=50, 25..=65) => [73, 184, 172, 255],
                    (60..=142, 28..=34 | 42..=47) | (60..=112, 55..=60) => [126, 150, 192, 255],
                    _ => [230, 239, 255, 255],
                })
            })
            .collect();
        provider.web_frame(ImageUrl::from_pixels(156, 76, &page, false));
        let rgba = (0..76)
            .flat_map(|y| (0..156).flat_map(move |x| [40 + x, 64 + y * 2, 216, 255]))
            .collect();
        output.submit(rgba_frame(156, 76, rgba, MediaFrameTransform::Identity).unwrap());
    });
    let provider = host.clone();
    let gl = cx.controller::<GlSurface>();
    let requests = cx.state(|| 0);
    tiles.extend([
        tile(
            "MediaSurface",
            MediaSurface::new(source)
                .width(156)
                .height(76)
                .accessible_label("Gradient frame"),
        ),
        tile(
            "AppWidget",
            AppWidget::new("gallery", "local", "", [156, 76], 5.)
                .width(156)
                .height(76)
                .corner_radius(10)
                .accessible_label("Change landscape")
                .on_click(move || provider.widget_event(WidgetEvent::ContentUpdated)),
        ),
        tile(
            "WebView",
            WebView::new("gallery://local")
                .width(156)
                .height(76)
                .corner_radius(8)
                .accessible_label("Local web page"),
        ),
        tile(
            "GlSurface",
            ZStack::new()
                .width(156)
                .height(76)
                .background(Color::hex(TEXT))
                .corner_radius(10)
                .child(
                    GlSurface::new(Draw)
                        .rendering(RenderingMode::OnDemand)
                        .width(Fill)
                        .height(Fill)
                        .controller(gl),
                )
                .child(
                    label(format!("GL   ·   Draw {}", requests.get()), 16, 0xffffff)
                        .width(Fill)
                        .height(Fill)
                        .text_align(TextAlign::Center)
                        .vertical_text_align(TextAlign::Center)
                        .on_click(move || {
                            gl.render();
                            requests.update(|n| *n += 1);
                        }),
                ),
        ),
        tile("VideoPlayer", video(cx, frames)),
    ]);
}

struct Draw;
impl GlCallbacks for Draw {
    fn init(&mut self, _: &GlViewRenderInfo) {}
    fn render_frame(&mut self, _: &GlViewRenderInfo) -> bool {
        false
    }
    fn terminate(&mut self) {}
}

// The local player uses an image sequence in place of a platform decoder.
struct Player(Controller<AnimatedImage>);
impl VideoPlayback for Player {
    fn play(&self) {
        self.0.play()
    }
    fn pause(&self) {
        self.0.pause()
    }
    fn stop(&self) {
        self.0.stop()
    }
}

fn video(cx: &Context, frames: &[ImageUrl]) -> impl View {
    let preview = cx.controller::<AnimatedImage>();
    let player = cx.memo((), |_| Player(preview));
    let ctrl = cx.controller::<VideoPlayer>();
    static SESSION: u8 = 0;
    let source = VideoSource::new(
        "gallery",
        std::ptr::from_ref(&SESSION).cast_mut().cast(),
        VideoSourceOwnership::External,
        VideoRenderingMode::Underlay,
    )
    .unwrap();
    ZStack::new()
        .width(156)
        .height(76)
        .clip(true)
        .corner_radius(10)
        .child(
            VideoPlayer::with_playback(source, player)
                .controller(ctrl)
                .width(Fill)
                .height(Fill)
                .accessible_label("Local video"),
        )
        .child(
            AnimatedImage::frames(frames.iter().map(ImageUrl::url))
                .width(Fill)
                .height(Fill)
                .controller(preview)
                .loops(1)
                .frame_delay(500),
        )
        .child(
            label("Play", 15, 0xffffff)
                .background(Color::hex(TEXT))
                .corner_radius(16)
                .padding((6, 14))
                .at((48, 22))
                .on_click(move || ctrl.play()),
        )
}
