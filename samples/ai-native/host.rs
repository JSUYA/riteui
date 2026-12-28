//! The process that launches the sample receives one short-lived demo grant.
use riteui::agent::{
    ActionRequest, CapabilityGroup as Group, CapabilitySet, InvocationContext, PolicyDecision,
    PolicyGate, Principal,
};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

pub type Shared<T> = Rc<Cell<Option<T>>>;

struct Policy {
    clickable: &'static [&'static str],
    effects: &'static [&'static str],
}

impl PolicyGate for Policy {
    fn verify(&self, _: &Principal, r: &ActionRequest<'_>) -> PolicyDecision {
        use PolicyDecision::*;
        let id = r.target.unwrap_or("");
        match r.action {
            "click" if id == "power-7" => RequireUserConfirmation,
            "click" if !self.clickable.contains(&id) => Deny,
            "power" if id != "device-1" => RequireUserConfirmation,
            "change-device" | "back" => Deny,
            "lease" if !self.effects.contains(&id) && r.surface != Some("note") => Deny,
            "type" if id != "query" && id != "note-field" => Deny,
            _ if r.surface.is_some_and(|s| s != "note") => Deny,
            _ => Allow,
        }
    }
}

pub fn grant(
    name: &str,
    clickable: &'static [&'static str],
    effects: &'static [&'static str],
    extra: Group,
) -> Result<InvocationContext, String> {
    InvocationContext::delegated(
        name,
        "local-demo",
        CapabilitySet::new(&[
            Group::Observe,
            Group::UiSelf,
            Group::Overlay,
            Group::DisplayShared,
            Group::ScreenCapture,
            extra,
        ]),
        Instant::now() + Duration::from_secs(300),
        Policy { clickable, effects },
    )
    .map_err(|e| e.to_string())
}
