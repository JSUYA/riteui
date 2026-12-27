//! Small native players keep frame updates out of the app's state and layout.
use super::*;
use riteui::{
    AlphaFunction, Easing, LayoutBoundsEdge, LayoutBoundsLength, LayoutTransition,
    LayoutTransitionTiming, Lottie, Motion, StopBehavior, layout_bounds_effects,
};

#[derive(Clone, Copy, PartialEq)]
pub struct Pages(State<(usize, bool)>);

impl Pages {
    pub fn new(cx: &Context) -> Self {
        Self(cx.state(|| (0, false)))
    }

    pub fn get(self) -> usize {
        self.0.get().0
    }

    pub fn set(self, index: usize) {
        self.0.set((index, index < self.get()))
    }

    pub fn reset(self, back: bool) {
        self.0.set((0, back))
    }

    pub fn slide(self, cx: &Context) -> std::rc::Rc<LayoutTransition> {
        slide(cx, self.0.get().1)
    }
}

pub fn glide() -> Motion {
    Motion::new(0.22).easing(Easing::EaseInOutSine)
}

#[track_caller]
pub fn slide(cx: &Context, back: bool) -> std::rc::Rc<LayoutTransition> {
    cx.memo(back, |&back| {
        let transition = LayoutTransition::new();
        let edge = if back {
            LayoutBoundsEdge::Left
        } else {
            LayoutBoundsEdge::Right
        };
        let timing =
            LayoutTransitionTiming::with(0.18, AlphaFunction::Builtin(Easing::EaseOutSine), 0.);
        transition.set_enter_bounds_effect(&layout_bounds_effects::slide_from_by(
            edge,
            LayoutBoundsLength::pixel(44.),
            timing,
        ));
        transition
    })
}

fn player(name: &str, size: i32, loops: i32) -> Lottie {
    ui!(Lottie {
        url: asset(&format!("motion/{name}.json")),
        width: size,
        height: size,
        autoplay: true,
        loops,
        stop_at: StopBehavior::LastFrame,
        accessible_hidden: true,
    })
}

pub fn once(name: &str, size: i32) -> Lottie {
    player(name, size, 1)
}

pub fn selected(symbol: &str, size: i32, active: bool, tint: u32) -> impl View {
    ui!(if active {
        once(symbol, size).tint(color(tint))
    } else {
        icon(symbol, size, TEXT)
    })
}

pub fn running(d: &Device) -> bool {
    d.online && d.on && matches!(d.kind, Kind::Vacuum | Kind::Washer)
}

pub fn badge(d: &Device, ink: u32) -> ZStack {
    let busy = running(d);
    let size = if busy { 26 } else { 34 };
    let inset = (44 - size) / 2;
    ui!(ZStack {
        width: 44,
        height: 44,
        children: [
            Place {
                at: (inset, inset, size, size),
                child: if d.online && d.on {
                    once(&format!("d-{}", device_symbol(d.kind)), size)
                        .tint(color(ink))
                        .id(format!("motion-{}", d.id))
                } else {
                    device_icon(d, size, ink)
                }
            },
            if busy {
                player("progress", 44, -1)
                    .tint(color(ACCENT))
                    .id(format!("progress-{}", d.id))
                    .at((0, 0, 44, 44))
            }
        ]
    })
}
