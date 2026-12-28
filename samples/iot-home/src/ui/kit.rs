//! The shared visual vocabulary. Touchable controls expose names and stable IDs.
use super::*;
use std::{path::PathBuf, sync::OnceLock};

pub const NIGHT: u32 = 0x101923;
pub const TEXT: u32 = 0xf8fafd;
pub const DIM: u32 = 0xd0d9e1;
pub const LINE: u32 = 0x63717e;
pub const ACCENT: u32 = 0xfff529;
pub const ALERT: u32 = 0xffbca4;
pub const GLASS: Color = Color::rgba(0.90, 0.95, 1., 0.125);
pub const EDGE: Color = Color::rgba(1., 1., 1., 0.15);
pub const CHIP: Color = Color::rgba(0.87, 0.94, 1., 0.12);
pub const SHADE: Color = Color::rgba(0.07, 0.10, 0.15, 0.60);

// Native state styles give immediate feedback without rebuilding the dashboard on pointer motion.
pub trait Feedback {
    fn feedback(self, pressed_scale: f32) -> Self;
    fn field_feedback(self, radius: i32) -> Self;
}

impl<C: riteui::Control> Feedback for riteui::Widget<C> {
    fn feedback(self, pressed_scale: f32) -> Self {
        self.interaction_style(
            Interaction::Hovered,
            Style::new().border(2, Color::rgba(1., 1., 1., 0.82)),
        )
        .interaction_style(
            Interaction::Pressed,
            Style::new()
                .border(3, color(ACCENT))
                .scale(pressed_scale)
                .opacity(0.78),
        )
    }

    fn field_feedback(self, radius: i32) -> Self {
        self.corner_radius(radius)
            .interaction_style(Interaction::Hovered, Style::new().border(1, color(DIM)))
            .interaction_style(Interaction::Focused, Style::new().border(2, color(ACCENT)))
    }
}

pub fn asset(name: &str) -> String {
    static ASSETS: OnceLock<PathBuf> = OnceLock::new();
    let base = ASSETS.get_or_init(|| {
        let dir = if cfg!(tizen) {
            "../res/assets"
        } else {
            "assets"
        };
        let bundled = std::env::current_exe()
            .ok()
            .map(|exe| exe.with_file_name(dir));
        bundled
            .filter(|p| p.join("glass.jpg").is_file())
            .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets"))
    });
    base.join(name).to_string_lossy().into_owned()
}

pub fn picture(name: &str, size: i32) -> Image {
    ui!(Image {
        url: asset(&format!("{name}.svg")),
        width: size,
        height: size,
        fit: FittingMode::Fit,
        load_synchronously: size <= 64,
        release_policy: riteui::ReleasePolicy::Never,
        decode_at_view_size: true,
        accessible_hidden: true
    })
}

pub fn icon(name: &str, size: i32, tint: u32) -> Image {
    picture(&format!("icons/{name}"), size).tint(color(tint))
}

pub fn connection(online: bool, size: i32, ink: u32) -> Image {
    if online {
        icon("wifi", size, ink)
    } else {
        icon("wifi-off", size, ALERT)
    }
}

pub fn appliance(device: &Device, size: i32) -> Image {
    match (device.kind, device.on) {
        (Kind::Lamp, false) => picture("lamp-off", size),
        (Kind::Climate, false) => picture("climate-off", size),
        (Kind::Lock, false) => picture("lock-open", size),
        _ => product(device.kind, size),
    }
}

pub fn product(kind: Kind, size: i32) -> Image {
    picture(device_symbol(kind), size)
}

pub fn device_symbol(kind: Kind) -> &'static str {
    match kind {
        Kind::Lamp => "lamp",
        Kind::Climate => "climate",
        Kind::Purifier => "purifier",
        Kind::Speaker => "speaker",
        Kind::Camera => "camera",
        Kind::Vacuum => "vacuum",
        Kind::Washer => "washer",
        Kind::Lock => "lock",
    }
}

pub fn device_icon(device: &Device, size: i32, tint: u32) -> Image {
    if device.kind == Kind::Lock && !device.on {
        return icon("d-lock-open", size, tint);
    }
    icon(&format!("d-{}", device_symbol(device.kind)), size, tint)
}

pub fn label(text: impl ToString, size: i32, rgb: u32) -> Text {
    ui!(Text {
        text,
        font_size: size,
        color: color(rgb),
        vertical_text_align: TextAlign::Center
    })
}

pub fn bold(text: impl ToString, size: i32) -> Text {
    label(text, size, TEXT).font_weight(FontWeight::Bold)
}

pub fn indicator(at: (i32, i32, i32, i32), radius: i32, fill: Color) -> Column {
    ui!(Column {
        at,
        corner_radius: radius,
        background: fill,
        accessible_hidden: true,
        animate: motion::glide(),
    })
}

pub fn tabs<T: Copy + PartialEq + 'static>(
    choices: impl IntoIterator<Item = (T, String, &'static str)>,
    selected: T,
    large: bool,
    choose: impl Fn(T) + Copy + 'static,
) -> ZStack {
    let choices: Vec<_> = choices.into_iter().collect();
    let current = choices.iter().position(|item| item.0 == selected).unwrap();
    let (step, height, inset, font) = if large {
        (142, 60, 7, 23)
    } else {
        (84, 40, 4, 16)
    };
    let slot = |i: usize| (inset + step * i as i32, inset, step - 8, height);
    ui!(ZStack {
        width: step * choices.len() as i32 + inset * 2 - 8,
        height: height + inset * 2,
        corner_radius: height / 2 + inset,
        background: SHADE,
        border: (1, EDGE),
        children: [
            indicator(slot(current), height / 2, EDGE),
            for (i, (value, id, name)) in choices.into_iter().enumerate() {
                let active = i == current;
                Row {
                    at: slot(i),
                    corner_radius: height / 2,
                    accessible_role: Role::Button,
                    accessible_label: name,
                    accessible_state: (AccessibleState::Selected, active),
                    focusable: true,
                    id,
                    feedback: 0.95,
                    on_click: move || choose(value),
                    child: label(name, font, if active { ACCENT } else { DIM })
                        .width(Fill)
                        .height(Fill)
                        .text_align(TextAlign::Center),
                }
            }
        ]
    })
}

pub fn action(
    id: impl Into<String>,
    name: &str,
    symbol: &str,
    fill: Color,
    ink: u32,
    click: impl Fn() + 'static,
) -> Row {
    ui!(Row {
        id: id.into(),
        height: 44,
        padding: (0, 16),
        spacing: 7,
        align: Align::Center,
        background: fill,
        corner_radius: 22,
        accessible_role: Role::Button,
        accessible_label: name,
        focusable: true,
        feedback: 0.95,
        on_click: click,
        children: [
            icon(symbol, 19, ink),
            label(name, 16, ink).font_weight(FontWeight::SemiBold)
        ],
    })
}

pub fn circle(id: &str, name: &str, symbol: &str, click: impl Fn() + 'static) -> Row {
    ui!(Row {
        id,
        width: 48,
        height: 48,
        padding: 12,
        background: CHIP,
        corner_radius: 24,
        accessible_role: Role::Button,
        accessible_label: name,
        focusable: true,
        feedback: 0.95,
        on_click: click,
        animate: 0.12,
        child: icon(symbol, 24, TEXT)
    })
}

pub fn back(panel: Panel) -> Row {
    circle("back", "뒤로", "back", move || panel.back())
}

pub fn spacer() -> Column {
    ui!(Column { weight: 1 })
}
