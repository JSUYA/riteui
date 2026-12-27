use super::*;
use crate::assistant::SAMPLES;
use riteui::radial_gradient;
use std::time::Duration;

fn night() -> riteui::Gradient {
    radial_gradient(
        (0.28, -0.18),
        0.84,
        [(0., color(0x3b4656)), (1., color(0x101c28))],
    )
}

#[derive(PartialEq)]
pub(super) struct Invite;
impl Component for Invite {
    fn view(&self, cx: &Context) -> impl View {
        let panel = cx.environment::<Panel>();
        ui!(ZStack {
            width: 376,
            height: 270,
            background: night(),
            corner_radius: 26,
            clip: true,
            children: [
                Place {
                    child: picture("orb", 184),
                    at: (180, -2, 184, 184)
                },
                Place {
                    child: label("Homi AI", 16, ACCENT).font_weight(FontWeight::Bold),
                    at: (25, 21, 142, 27)
                },
                Text {
                    text: "무엇을\n도와드릴까요?",
                    color: color(TEXT),
                    font_size: 24,
                    font_weight: FontWeight::Bold,
                    multiline: true,
                    at: (25, 62, 176, 78)
                },
                Place {
                    child: label("“영화 모드로 바꿔 줘”", 16, DIM),
                    at: (25, 149, 316, 28)
                },
                Row {
                    at: (22, 193, 332, 55),
                    corner_radius: 28,
                    background: CHIP,
                    align: Align::Center,
                    spacing: 10,
                    padding: (0, 18),
                    id: "activity-assistant",
                    accessible_role: Role::Button,
                    accessible_label: "AI 비서 열기",
                    focusable: true,
                    feedback: 0.985,
                    on_click: move || panel.open(Page::Voice),
                    animate: 0.12,
                    children: [
                        icon("mic", 22, ACCENT),
                        bold("AI 비서와 대화하기", 17),
                        spacer(),
                        icon("arrow", 19, TEXT),
                    ]
                },
            ]
        })
    }
}

#[derive(Clone, PartialEq)]
enum Conversation {
    Ready,
    Listening,
    Answer { question: String, reply: String },
}

fn ask(panel: Panel, chat: State<Conversation>, question: String) {
    let services = panel.services.read();
    let (message, command) = services.assistant.reply(&panel.data.read(), &question);
    let mut reply = match command {
        Some(command) => panel.execute(command).err().unwrap_or(message),
        None => message,
    };
    if panel.read_aloud.get()
        && let Err(error) = services.voice.speak(&reply)
    {
        panel.read_aloud.set(false);
        reply.push_str(&format!("  ({error})"));
    }
    chat.set(Conversation::Answer { question, reply });
}

#[derive(PartialEq)]
pub(super) struct Assistant;

impl Component for Assistant {
    fn view(&self, cx: &Context) -> impl View {
        let panel = cx.environment::<Panel>();
        let chat = cx.state(|| Conversation::Ready);
        let input = cx.state(String::new);
        let current = chat.read();
        let listening = matches!(*current, Conversation::Listening);
        let active = panel.path.read().last() == Some(&Page::Voice);
        cx.task((listening, active), move || async move {
            if listening {
                if !active {
                    chat.set(Conversation::Ready);
                    return;
                }
                sleep(Duration::from_millis(1200)).await;
                let sample = panel.services.read().voice.recognize();
                ask(panel, chat, sample);
            }
        });
        let (question, reply) = match &*current {
            Conversation::Ready => (
                "예시를 누르거나 직접 입력하세요.",
                "어떤 일을 도와드릴까요?",
            ),
            Conversation::Listening => ("샘플 음성을 듣고 있어요", "듣는 중…"),
            Conversation::Answer { question, reply } => (question.as_str(), reply.as_str()),
        };
        let enter = move || {
            let query = input.get();
            if !query.trim().is_empty() {
                ask(panel, chat, query.trim().to_string());
                input.set(String::new());
            }
        };
        ui!(Row {
            width: Fill,
            height: 612,
            spacing: 20,
            children: [
                Column {
                    width: 650,
                    height: 612,
                    corner_radius: 26,
                    background: SHADE,
                    padding: (24, 36),
                    align: Align::Center,
                    spacing: 12,
                    children: [
                        label("Homi AI", 24, ACCENT).font_weight(FontWeight::Bold),
                        ZStack {
                            width: 224,
                            height: 224,
                            children: [
                                picture("orb", 224).at((0, 0, 224, 224)),
                                if listening {
                                    motion::once("listening", 224)
                                        .id("listening-wave")
                                        .at((0, 0, 224, 224))
                                }
                            ]
                        },
                        Text {
                            text: question,
                            font_size: 18,
                            color: color(DIM),
                            id: "transcript",
                            text_align: TextAlign::Center,
                            vertical_text_align: TextAlign::Center,
                            width: Fill,
                            height: 55,
                            multiline: true
                        },
                        Text {
                            text: reply,
                            font_size: 23,
                            font_weight: FontWeight::SemiBold,
                            color: color(TEXT),
                            id: "reply",
                            text_align: TextAlign::Center,
                            vertical_text_align: TextAlign::Center,
                            width: Fill,
                            height: 97,
                            multiline: true
                        },
                        action(
                            "listen",
                            if listening {
                                "듣기 취소"
                            } else {
                                "샘플 음성 실행"
                            },
                            if listening { "stop" } else { "mic" },
                            color(ACCENT),
                            NIGHT,
                            move || chat.set(if listening {
                                Conversation::Ready
                            } else {
                                Conversation::Listening
                            })
                        )
                        .height(52)
                        .padding((0, 24)),
                        label(
                            "마이크 없이 예시 명령 한 개를 무작위로 실행합니다.",
                            15,
                            DIM
                        ),
                    ]
                },
                Column {
                    width: 546,
                    height: 612,
                    padding: 26,
                    corner_radius: 26,
                    background: GLASS,
                    border: (1, EDGE),
                    spacing: 10,
                    children: [
                        Row {
                            width: Fill,
                            height: 46,
                            align: Align::Center,
                            spacing: 10,
                            children: [
                                bold("이렇게 말해 보세요", 24),
                                spacer(),
                                label("답변 읽기", 16, DIM),
                                Switch {
                                    id: "read-aloud",
                                    feedback: 0.94,
                                    value: panel.read_aloud,
                                    toggle_animation: riteui::SelectionAnimationMode::Enabled,
                                    accessible_label: "답변 읽기"
                                }
                            ]
                        },
                        for (i, example) in SAMPLES.into_iter().enumerate() {
                            Row {
                                height: 58,
                                width: Fill,
                                padding: (0, 16),
                                corner_radius: 15,
                                background: CHIP,
                                align: Align::Center,
                                id: format!("example-{i}"),
                                accessible_role: Role::Button,
                                accessible_label: example,
                                focusable: true,
                                feedback: 0.95,
                                on_click: move || ask(panel, chat, example.into()),
                                children: [
                                    label(example, 18, TEXT),
                                    spacer(),
                                    icon("arrow", 20, ACCENT),
                                ],
                            }
                        },
                        spacer(),
                        Row {
                            width: Fill,
                            height: 60,
                            spacing: 10,
                            align: Align::Center,
                            children: [
                                TextField {
                                    field_feedback: 14,
                                    value: input,
                                    placeholder: "직접 명령 입력",
                                    color: color(TEXT),
                                    font_size: 18,
                                    vertical_text_align: TextAlign::Center,
                                    placeholder_color: color(DIM),
                                    accessible_label: "명령 입력",
                                    id: "query",
                                    weight: 1,
                                    padding: (0, 16),
                                    background: CHIP,
                                    height: 56,
                                    max_length: 26
                                },
                                circle("send", "보내기", "send", enter)
                                    .background(EDGE)
                                    .enabled(!input.read().trim().is_empty()),
                            ]
                        },
                    ]
                },
            ]
        })
    }
}
