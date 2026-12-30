use super::{INK, MINT};
use riteui::prelude::*;

/// A short status label on a mint background.
#[derive(PartialEq)]
#[cfg_attr(feature = "agent", derive(riteui::agent::Contract))]
pub struct InkBadge {
    pub text: String,
}

impl Component for InkBadge {
    fn view(&self, _: &Context) -> impl View {
        ui!(Text {
            text: &self.text,
            font_size: 14,
            font_weight: FontWeight::SemiBold,
            color: Color::hex(INK),
            background: Color::hex(MINT),
            padding: (6, 12),
            corner_radius: 6,
        })
    }
}
