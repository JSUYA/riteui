//! The overlay and the dashboard use the same demo home and command boundary.
use super::*;
use riteui::{
    agent::{ActionRequest, AgentUi, CapabilityGroup as Group, InvocationContext, Revocation},
    presentation::*,
};

pub(super) fn authorize(command: &Command) -> Result<(), String> {
    let Some((grant, window)) = InvocationContext::current() else {
        return Ok(());
    };
    let (action, target) = match command {
        Command::Power(id, _) => ("power", format!("device-{id}")),
        _ => ("change-device", String::new()),
    };
    grant
        .authorize(&ActionRequest {
            window,
            surface: None,
            action,
            target: Some(&target),
            capability: Group::UiSelf,
        })
        .map_err(str::to_owned)
}

#[derive(PartialEq)]
struct Assistant {
    panel: Panel,
    note: AgentUi,
    revoke: State<Revocation>,
}

impl Component for Assistant {
    fn view(&self, cx: &Context) -> impl View {
        let panel = self.panel;
        let home = panel.data.read();
        let lamp = home.find(1).unwrap();
        let on = lamp.on;
        let revoke = self.revoke;
        let status = match cx.environment::<PresentationOutcome>() {
            PresentationOutcome::Adjusted { .. } => "화면에 맞춤",
            _ => "연결됨",
        };
        ui!(Column {
            background: color(NIGHT),
            padding: 24,
            spacing: 14,
            width: Fill,
            height: Fill,
            children: [
                label(
                    format!("HOMI    /    홈 어시스턴트    ·    {status}"),
                    15,
                    ACCENT
                ),
                Row {
                    spacing: 16,
                    align: Align::Center,
                    children: [
                        appliance(lamp, 60),
                        Column {
                            spacing: 4,
                            children: [
                                bold("거실 무드등", 24),
                                label(if on { "켜짐" } else { "꺼짐" }, 18, TEXT).id("lamp-status")
                            ]
                        }
                    ]
                },
                action(
                    "lamp-toggle",
                    if on { "조명 끄기" } else { "조명 켜기" },
                    "power",
                    color(ACCENT),
                    NIGHT,
                    move || panel.send(Command::Power(1, !on))
                ),
                label("사용자가 수정할 수 있는 메모", 16, DIM),
                Column {
                    background: color(0xf1f5fa),
                    corner_radius: 12,
                    padding: (14, 10),
                    width: Fill,
                    height: 56,
                    child: self.note.surface("note")
                },
                spacer(),
                action(
                    "revoke",
                    "어시스턴트 권한 회수",
                    "stop",
                    CHIP,
                    ALERT,
                    move || revoke.read().revoke()
                )
            ]
        })
    }
}

pub(crate) fn run() -> Result<(), String> {
    let grant = crate::host::grant(
        "homi",
        &["nav-mic", "nav-home", "send", "power-1", "lamp-toggle"],
        &["power-1", "hub", "query", "note", "lamp-status"],
        Group::Render,
    )?;
    let revoke = State::new(grant.revocation());
    let note = AgentUi::new(|_| ());
    note.receive(
        r#"{"createSurface":{
            "surfaceId":"note",
            "dataModel":{"text":"영화 볼 때 조명 낮추기"},
            "components":[
                {"id":"root","component":"Column","children":["note-field"]},
                {"id":"note-field","component":"TextField","value":{"@path":"/text"}}
            ]
        }}"#,
    )
    .map_err(|e| format!("{e:?}"))?;
    let content = note.clone();
    let shared = crate::host::Shared::default();
    App::new(Root {
        audio_output: false,
        shared: shared.clone(),
    })
    .title("Homi")
    .size(crate::SIZE.0, crate::SIZE.1)
    .display_arbiter(LocalDisplay { size: crate::SIZE })
    .presentation(
        PresentationIntent {
            role: PresentationRole::AssistantOverlay,
            media: None,
            constraints: PresentationConstraints {
                preferred_bounds: Some([1550, 64, 432, 408]),
                preserve_primary: true,
                ..Default::default()
            },
        },
        move || Assistant {
            panel: shared.get().unwrap(),
            note: content.clone(),
            revoke,
        },
    )
    .delegated_agent(Some(note), grant)
    .run()
}
