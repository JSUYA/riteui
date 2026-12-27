//! A self-contained household. Only this adapter invents telemetry and appliances.
use crate::{api::*, assistant::Scenarios, model::*};
use std::cell::Cell;

pub fn services(speech: bool) -> Services {
    Services {
        home: Box::new(DemoHome {
            next_id: Cell::new(9),
        }),
        assistant: Box::new(Scenarios),
        voice: Box::new(DemoVoice { speech }),
    }
}

struct DemoHome {
    next_id: Cell<Id>,
}

fn update_power(d: &mut Device) {
    use Kind::*;
    d.watts = if !d.online || !d.on {
        0
    } else {
        match d.kind {
            Lamp => 2 + u32::from(d.level) / 10,
            Climate => 420 + (30 - u32::from(d.level)) * 55,
            Purifier => 8 + 7 * u32::from(d.level),
            Speaker => 5 + u32::from(d.level) / 3,
            Vacuum => 28 + 8 * u32::from(d.level),
            Washer => 480,
            Lock => 1,
            Camera => 6,
        }
    }
}

fn device(id: Id, kind: Kind, room: Room, name: String) -> Device {
    use Kind::*;
    let level = match kind {
        Lamp => 80,
        Climate => 24,
        Speaker => 35,
        Purifier | Vacuum | Washer => 2,
        Lock | Camera => 0,
    };
    Device {
        id,
        name,
        room,
        kind,
        online: true,
        on: false,
        level,
        watts: 0,
        usage: Usage::default(),
    }
}

fn history(day: [u32; 8]) -> Usage {
    let wh = day.iter().sum::<u32>();
    Usage {
        day,
        week: [82, 95, 114, 74, 120, 106, 100].map(|n| wh * n / 100),
    }
}

fn apply_scene(d: &mut Device, scene: Scene) {
    use Kind::*;
    use Scene::*;
    // Leave running laundry alone. Scenes can secure the door but never unlock it.
    if !d.online {
        return;
    }
    d.on = match d.kind {
        Lock | Camera => true,
        Lamp => matches!(scene, Day | Movie),
        Climate | Purifier => scene != Away,
        Speaker => scene == Movie,
        Vacuum => scene == Away,
        Washer => return,
    };
    d.level = match d.kind {
        Lamp if scene == Movie => 20,
        Lamp => 80,
        Climate if scene == Night => 26,
        Climate => 24,
        Purifier if scene == Night => 1,
        Purifier => 2,
        Speaker if scene == Movie => 40,
        _ => d.level,
    };
    update_power(d);
}

impl HomeApi for DemoHome {
    fn snapshot(&self) -> Home {
        use Kind::*;
        use Room::*;
        let initial = [
            (Lamp, Living, true, [6, 0, 12, 8, 4, 6, 24, 18]),
            (
                Climate,
                Living,
                true,
                [310, 180, 50, 280, 560, 790, 740, 490],
            ),
            (Purifier, Bedroom, true, [54, 45, 42, 33, 24, 54, 78, 54]),
            (Speaker, Living, false, [0, 0, 14, 0, 4, 0, 18, 12]),
            (Vacuum, Living, false, [0, 0, 0, 54, 0, 0, 0, 0]),
            (Washer, Utility, false, [0, 0, 0, 0, 0, 325, 0, 0]),
            (Lock, Entry, true, [3; 8]),
            (Camera, Entry, false, [18, 18, 18, 18, 18, 18, 0, 0]),
        ];
        let devices = initial
            .into_iter()
            .enumerate()
            .map(|(i, (kind, room, on, day))| {
                let mut d = device(i as Id + 1, kind, room, kind.name().into());
                d.online = kind != Camera;
                d.on = on;
                d.usage = history(day);
                update_power(&mut d);
                d
            })
            .collect();
        Home {
            devices,
            scene: Some(Scene::Day),
            temperature: 24,
            humidity: 48,
            air_quality: "좋음".into(),
            hub_online: true,
            events: vec![
                "홈 카메라 연결 끊김".into(),
                "일상 모드 적용".into(),
                "도어록 잠김".into(),
            ],
        }
    }

    fn register(
        &self,
        current: &Home,
        kind: Kind,
        room: Room,
        name: &str,
    ) -> Result<(Home, Id), String> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 10 {
            return Err("이름을 1~10자로 입력해 주세요.".into());
        }
        if current
            .devices
            .iter()
            .any(|d| d.name.eq_ignore_ascii_case(name))
        {
            return Err("이미 사용 중인 이름입니다.".into());
        }
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        let mut home = current.clone();
        home.devices.insert(0, device(id, kind, room, name.into()));
        home.scene = None;
        home.record(format!("{}에 {name} 등록", room.name()));
        Ok((home, id))
    }

    fn execute(&self, current: &Home, command: Command) -> Result<Home, String> {
        let mut home = current.clone();
        let event = match command {
            Command::Remove(id) => {
                let index = home
                    .devices
                    .iter()
                    .position(|d| d.id == id)
                    .ok_or("등록된 기기가 없습니다.")?;
                let removed = home.devices.remove(index);
                format!("{} 등록 해제", removed.name)
            }
            Command::Scene(scene) => {
                for d in &mut home.devices {
                    apply_scene(d, scene);
                }
                home.scene = Some(scene);
                format!("{} 모드 적용", scene.name())
            }
            Command::Power(id, _) | Command::Level(id, _) | Command::Reconnect(id) => {
                let d = home
                    .devices
                    .iter_mut()
                    .find(|d| d.id == id)
                    .ok_or("등록된 기기가 없습니다.")?;
                if !d.online && command != Command::Reconnect(id) {
                    return Err("먼저 기기를 다시 연결해 주세요.".into());
                }
                let detail = match command {
                    Command::Power(_, on) => {
                        d.on = on;
                        d.kind.power_label(on).to_string()
                    }
                    Command::Level(_, level) => {
                        let dial = d.kind.dial().ok_or("조절할 수 없는 기기입니다.")?;
                        if !(dial.min..=dial.max).contains(&level)
                            || !(level - dial.min).is_multiple_of(dial.step)
                        {
                            return Err(format!(
                                "{}~{}{} 범위에서 조절해 주세요.",
                                dial.min, dial.max, dial.unit
                            ));
                        }
                        d.on = true;
                        d.level = level;
                        format!("{} {}", dial.label, d.status())
                    }
                    Command::Reconnect(_) => {
                        d.online = true;
                        "다시 연결됨".into()
                    }
                    _ => unreachable!(),
                };
                update_power(d);
                home.scene = None;
                format!("{} {detail}", d.name)
            }
        };
        home.record(event);
        Ok(home)
    }
}

impl Home {
    fn record(&mut self, message: String) {
        self.events.insert(0, message);
        self.events.truncate(30);
    }
}

struct DemoVoice {
    speech: bool,
}

impl VoiceApi for DemoVoice {
    fn recognize(&self) -> String {
        use crate::assistant::SAMPLES;
        SAMPLES[fastrand::usize(..SAMPLES.len())].into()
    }

    fn speak(&self, text: &str) -> Result<(), String> {
        if !self.speech {
            return Ok(());
        }
        // Optional local speech output. No recording, shell or network service.
        let (program, args) = if cfg!(target_os = "macos") {
            ("say", ["-v", "Yuna"])
        } else {
            ("espeak-ng", ["-v", "ko"])
        };
        let mut child = std::process::Command::new(program)
            .args(args)
            .arg(text)
            .stdin(std::process::Stdio::null())
            .spawn()
            .map_err(|_| format!("{program}을 실행할 수 없습니다."))?;
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        Ok(())
    }
}
