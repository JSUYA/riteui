//! Scripted Korean requests. A reply proposes a typed command, never mutates the home.
use crate::{api::AssistantApi, model::*};

pub struct Scenarios;
pub const SAMPLES: [&str; 6] = [
    "거실 조명 꺼 줘",
    "에어컨 23도로 맞춰 줘",
    "영화 모드로 바꿔 줘",
    "오늘 전력 사용량 알려 줘",
    "청소 시작해 줘",
    "연결 상태 알려 줘",
];

fn pick(choices: [&'static str; 3]) -> &'static str {
    choices[fastrand::usize(..3)]
}

impl AssistantApi for Scenarios {
    fn reply(&self, home: &Home, transcript: &str) -> (String, Option<Command>) {
        let text = transcript.replace(char::is_whitespace, "");
        let has = |word: &str| text.contains(word);
        if has("전력") || has("전기") || has("에너지") {
            let prefix = pick([
                "오늘 누적 사용량은",
                "오늘 우리 집에서 쓴 전기는",
                "오늘 사용한 전력량은",
            ]);
            return (
                format!("{prefix} {}입니다.", kwh(home.usage().total(Period::Today))),
                None,
            );
        }
        if has("연결") || has("상태") {
            let prefix = pick(["현재", "확인해 보니", "우리 집에는"]);
            return (
                format!(
                    "{prefix} 기기 {}대 중 {}대가 연결되어 있어요.",
                    home.devices.len(),
                    home.connected()
                ),
                None,
            );
        }
        if let Some(scene) = Scene::ALL.into_iter().find(|s| has(s.name())) {
            let ending = pick([
                "모드로 설정했어요.",
                "모드를 적용했어요.",
                "모드로 바꿨어요.",
            ]);
            return (
                format!("{} {ending}", scene.name()),
                Some(Command::Scene(scene)),
            );
        }
        let room = Room::ALL.into_iter().find(|r| has(r.name()));
        let kind = if has("조명") || has("불") {
            Some(Kind::Lamp)
        } else if has("청소") {
            Some(Kind::Vacuum)
        } else {
            Kind::ALL.into_iter().find(|k| has(k.name()))
        };
        let matches_room = |d: &&Device| room.is_none_or(|r| d.room == r);
        let named = home
            .devices
            .iter()
            .filter(matches_room)
            .filter(|d| {
                // Keep the boundary between "에어컨 2" and "23도".
                if d.name.ends_with(|c: char| c.is_ascii_digit()) {
                    transcript
                        .split_once(&d.name)
                        .is_some_and(|(_, rest)| !rest.starts_with(|c: char| c.is_ascii_digit()))
                } else {
                    has(&d.name.replace(' ', ""))
                }
            })
            .max_by_key(|d| d.name.len());
        let mut candidates = home
            .devices
            .iter()
            .filter(matches_room)
            .filter(|d| Some(d.kind) == kind);
        let Some(d) = named.or_else(|| candidates.next()) else {
            return (
                "기기 이름이나 모드를 말씀해 주세요. 예를 들어 ‘영화 모드’요.".into(),
                None,
            );
        };
        if named.is_none() && candidates.next().is_some() {
            return (
                "기기가 여러 대예요. 방이나 등록한 이름을 알려 주세요.".into(),
                None,
            );
        }
        if !d.online {
            return (
                format!(
                    "{} 연결이 끊겼어요. 기기 화면에서 다시 연결해 주세요.",
                    d.name
                ),
                None,
            );
        }
        if d.kind == Kind::Lock {
            return ("도어록은 기기 화면에서 직접 조작해 주세요.".into(), None);
        }
        let prefix = pick(["네,", "알겠어요.", "요청하신 대로"]);
        // A number in a registered name (e.g. 스피커 1) is not the setting.
        let request = text.replacen(&d.name.replace(' ', ""), "", 1);
        if let Some(number) = request
            .split(|c: char| !c.is_ascii_digit())
            .find(|s| !s.is_empty())
            && let Some(dial) = d.kind.dial()
        {
            let Ok(level) = number.parse::<u8>() else {
                return ("설정값을 다시 확인해 주세요.".into(), None);
            };
            return (
                format!(
                    "{prefix} {} {} 설정을 {level}{}로 바꿨어요.",
                    d.name, dial.label, dial.unit
                ),
                Some(Command::Level(d.id, level)),
            );
        }
        let on = if has("꺼") || has("끄") || has("중지") || has("멈") {
            false
        } else if has("켜") || has("시작") || has("틀어") {
            true
        } else {
            return (
                format!("{}의 현재 상태는 {}입니다.", d.name, d.status()),
                None,
            );
        };
        let suffix = if on { "켰어요." } else { "껐어요." };
        (
            format!("{prefix} {} 전원을 {suffix}", d.name),
            Some(Command::Power(d.id, on)),
        )
    }
}
