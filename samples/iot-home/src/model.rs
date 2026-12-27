//! Data shared by touch controls, the assistant and energy reports. No UI or I/O.
pub type Id = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    Living,
    Bedroom,
    Utility,
    Entry,
}

impl Room {
    pub const ALL: [Self; 4] = [Self::Living, Self::Bedroom, Self::Utility, Self::Entry];

    pub fn name(self) -> &'static str {
        match self {
            Self::Living => "거실",
            Self::Bedroom => "침실",
            Self::Utility => "다용도실",
            Self::Entry => "현관",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Lamp,
    Climate,
    Purifier,
    Speaker,
    Vacuum,
    Washer,
    Lock,
    Camera,
}

pub struct Dial {
    pub label: &'static str,
    pub unit: &'static str,
    pub min: u8,
    pub max: u8,
    pub step: u8,
}

impl Kind {
    pub const ALL: [Self; 8] = [
        Self::Lamp,
        Self::Climate,
        Self::Purifier,
        Self::Speaker,
        Self::Vacuum,
        Self::Washer,
        Self::Lock,
        Self::Camera,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Lamp => "무드등",
            Self::Climate => "에어컨",
            Self::Purifier => "공기청정기",
            Self::Speaker => "스피커",
            Self::Vacuum => "로봇청소기",
            Self::Washer => "세탁기",
            Self::Lock => "도어록",
            Self::Camera => "홈 카메라",
        }
    }

    pub fn dial(self) -> Option<Dial> {
        let (label, unit, min, max, step) = match self {
            Self::Lamp => ("밝기", "%", 10, 100, 10),
            Self::Climate => ("희망 온도", "°C", 16, 30, 1),
            Self::Purifier => ("바람 세기", "단", 1, 5, 1),
            Self::Speaker => ("음량", "%", 0, 100, 5),
            Self::Vacuum => ("흡입 세기", "단", 1, 4, 1),
            Self::Washer => ("헹굼 횟수", "회", 1, 5, 1),
            Self::Lock | Self::Camera => return None,
        };
        Some(Dial {
            label,
            unit,
            min,
            max,
            step,
        })
    }

    pub fn power_label(self, on: bool) -> &'static str {
        match (self, on) {
            (Self::Lock, true) => "잠김",
            (Self::Lock, false) => "열림",
            (Self::Camera, true) => "모니터링 중",
            (Self::Vacuum, true) => "청소 중",
            (Self::Vacuum, false) => "대기 중",
            (Self::Washer, true) => "세탁 중",
            (Self::Washer, false) => "대기 중",
            (_, true) => "켜짐",
            (_, false) => "꺼짐",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Scene {
    Day,
    Movie,
    Night,
    Away,
}

impl Scene {
    pub const ALL: [Self; 4] = [Self::Day, Self::Movie, Self::Night, Self::Away];

    pub fn name(self) -> &'static str {
        match self {
            Self::Day => "일상",
            Self::Movie => "영화",
            Self::Night => "취침",
            Self::Away => "외출",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Period {
    Today,
    Week,
}

impl Period {
    pub fn label(self) -> &'static str {
        match self {
            Self::Today => "오늘",
            Self::Week => "최근 7일",
        }
    }

    pub fn ticks(self) -> &'static [&'static str] {
        match self {
            Self::Today => &[
                "00시", "03시", "06시", "09시", "12시", "15시", "18시", "21시",
            ],
            Self::Week => &[
                "6일 전", "5일 전", "4일 전", "3일 전", "2일 전", "어제", "오늘",
            ],
        }
    }
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Usage {
    pub day: [u32; 8],
    pub week: [u32; 7],
}

impl Usage {
    pub fn buckets(&self, period: Period) -> &[u32] {
        match period {
            Period::Today => &self.day,
            Period::Week => &self.week,
        }
    }
    pub fn total(&self, period: Period) -> u32 {
        self.buckets(period).iter().sum()
    }
}

pub fn kwh(wh: u32) -> String {
    format!("{:.2} kWh", wh as f64 / 1000.)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub id: Id,
    pub name: String,
    pub room: Room,
    pub kind: Kind,
    pub online: bool,
    pub on: bool,
    pub level: u8,
    pub watts: u32,
    pub usage: Usage,
}

impl Device {
    pub fn status(&self) -> String {
        if !self.online {
            return "연결 끊김".into();
        }
        if self.on
            && let Some(dial) = self.kind.dial()
        {
            return format!("{}{}", self.level, dial.unit);
        }
        self.kind.power_label(self.on).into()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Home {
    pub devices: Vec<Device>,
    pub scene: Option<Scene>,
    pub events: Vec<String>,
    pub temperature: i32,
    pub humidity: u8,
    pub air_quality: String,
    pub hub_online: bool,
}

impl Home {
    pub fn find(&self, id: Id) -> Option<&Device> {
        self.devices.iter().find(|d| d.id == id)
    }
    pub fn connected(&self) -> usize {
        self.devices.iter().filter(|d| d.online).count()
    }
    pub fn watts(&self) -> u32 {
        self.devices.iter().map(|d| d.watts).sum()
    }

    pub fn usage(&self) -> Usage {
        let mut total = Usage::default();
        for device in &self.devices {
            for (bucket, value) in total.day.iter_mut().zip(device.usage.day) {
                *bucket += value;
            }
            for (bucket, value) in total.week.iter_mut().zip(device.usage.week) {
                *bucket += value;
            }
        }
        total
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Power(Id, bool),
    Level(Id, u8),
    Reconnect(Id),
    Remove(Id),
    Scene(Scene),
}
