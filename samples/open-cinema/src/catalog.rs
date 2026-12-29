use std::path::PathBuf;

pub const SECONDS: u32 = 28;
pub const BUNNY_ID: usize = 2;
pub const LLAMIGOS: usize = 3;
pub const DILLAMA: usize = 7;
pub const LIVE: usize = 4;
pub const PICKS: [usize; 3] = [0, 1, BUNNY_ID];

pub fn asset(path: &str) -> PathBuf {
    #[cfg(tizen)]
    let base = std::env::current_exe()
        .expect("app executable")
        .with_file_name("../res");
    #[cfg(not(tizen))]
    let base = {
        static BASE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
        BASE.get_or_init(|| {
            std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(PathBuf::from))
                .filter(|dir| dir.join("assets/film/bunny.m3u8").is_file())
                .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")))
        })
    };
    base.join("assets").join(path)
}

pub struct Film {
    pub slug: &'static str,
    pub title: &'static str,
    pub original: &'static str,
    pub meta: &'static str,
    pub story: [&'static str; 2],
    pub credit: &'static str,
    pub file: Option<&'static str>,
}

impl Film {
    pub fn series(&self) -> bool {
        self.slug.starts_with("caminandes-")
    }

    pub fn matches(&self, query: &str) -> bool {
        let clean = |s: &str| s.to_lowercase().replace(' ', "");
        let query = clean(query);
        [self.title, self.original, self.meta]
            .iter()
            .any(|s| clean(s).contains(&query))
    }
}

// MM Player can open the local transport stream directly, without a network HLS session.
const BUNNY_FILE: &str = if cfg!(tizen) {
    "bunny.ts"
} else {
    "bunny.m3u8"
};
const BUNNY: &str = "© 2008 Blender Foundation / www.bigbuckbunny.org   ·   CC BY 3.0";
const STUDIO: &str = "(CC) Blender Foundation | studio.blender.org   ·   CC BY 4.0";

pub const FILMS: [Film; 10] = [
    Film {
        slug: "sintel",
        title: "신텔",
        original: "Sintel",
        meta: "2010    ·    판타지    ·    어드벤처",
        story: [
            "거리의 소녀 신텔은 상처 입은 새끼 용을 만나 처음으로 가족을 얻는다.",
            "어느 날 사라진 작은 친구를 찾아, 세상 끝까지 이어지는 여정이 시작된다.",
        ],
        credit: "© Blender Foundation | durian.blender.org   ·   CC BY 3.0",
        file: Some("sintel.mp4"),
    },
    Film {
        slug: "tears-of-steel",
        title: "강철의 눈물",
        original: "Tears of Steel",
        meta: "2012    ·    SF    ·    드라마",
        story: [
            "로봇에 점령당한 암스테르담, 오래된 교회로 과학자들이 모여든다.",
            "그들의 마지막 작전은 두 사람이 헤어졌던 바로 그 순간을 되살리는 것.",
        ],
        credit: "(CC) Blender Foundation | mango.blender.org   ·   CC BY 3.0",
        file: Some("steel.mp4"),
    },
    Film {
        slug: "big-buck-bunny",
        title: "빅 벅 버니",
        original: "Big Buck Bunny",
        meta: "2008    ·    코미디    ·    가족",
        story: [
            "햇살과 나비를 사랑하는 커다란 토끼의 잔잔한 아침.",
            "장난꾸러기 삼총사가 평화를 깨뜨리자 순둥이 토끼의 기발한 반격이 시작된다.",
        ],
        credit: BUNNY,
        file: Some(BUNNY_FILE),
    },
    Film {
        slug: "caminandes-3",
        title: "카미난데스 3",
        original: "Caminandes · Llamigos",
        meta: "2016    ·    시리즈    ·    코미디",
        story: [
            "겨울이 찾아온 파타고니아에서 코로는 마지막 열매를 발견한다.",
            "그런데 그 열매를 노리는 작은 펭귄이 있다.",
        ],
        credit: "© 2016 Blender Foundation | caminandes.com   ·   CC BY 3.0",
        file: Some("koro.mp4"),
    },
    Film {
        slug: "live",
        title: "버니 라이브",
        original: "Bunny Live",
        meta: if cfg!(tizen) {
            "테스트 채널    ·    MPEG-TS    ·    반복 송출"
        } else {
            "테스트 채널    ·    HLS LIVE    ·    반복 송출"
        },
        story: [
            "빅 벅 버니의 아침을 실시간으로 만나 보세요.",
            "28초 분량을 반복하는 로컬 테스트 방송으로, 현재 송출 지점부터 재생됩니다.",
        ],
        credit: BUNNY,
        file: Some(BUNNY_FILE),
    },
    Film {
        slug: "spring",
        title: "스프링",
        original: "Spring",
        meta: "2019    ·    판타지    ·    자연",
        story: [
            "아직 겨울이 떠나지 않은 계곡으로 양치기 소녀와 개가 향한다.",
            "산 너머 잠든 거인들이 깨어나면 숲에도 봄이 찾아올까.",
        ],
        credit: "© Blender Foundation | cloud.blender.org/spring   ·   CC BY 4.0",
        file: None,
    },
    Film {
        slug: "sprite-fright",
        title: "스프라이트 프라이트",
        original: "Sprite Fright",
        meta: "2021    ·    호러    ·    코미디",
        story: [
            "숲속 캠핑을 떠난 친구들이 버섯 모양의 작고 귀여운 생물들을 만난다.",
            "반가운 손님이 되려면 이 숲의 규칙을 먼저 알았어야 했다.",
        ],
        credit: "(CC) Blender Foundation | studio.blender.org   ·   CC BY 1.0",
        file: None,
    },
    Film {
        slug: "caminandes-2",
        title: "카미난데스 2",
        original: "Caminandes · Gran Dillama",
        meta: "2013    ·    시리즈    ·    코미디",
        story: [
            "울타리 너머 유난히 맛있어 보이는 풀 한 포기.",
            "배고픈 코로가 그곳까지 가기 위해 온갖 방법을 동원한다.",
        ],
        credit: "© 2013 Blender Foundation | caminandes.com   ·   CC BY-SA 3.0",
        file: None,
    },
    Film {
        slug: "wing-it",
        title: "윙 잇!",
        original: "Wing It!",
        meta: "2023    ·    SF    ·    코미디",
        story: [
            "꼼꼼한 공학자를 찾아온 열정 넘치는 조종사 지망생.",
            "두 사람을 태운 우주선이 통제를 벗어나 하늘로 솟구친다.",
        ],
        credit: STUDIO,
        file: None,
    },
    Film {
        slug: "coffee-run",
        title: "커피 런",
        original: "Coffee Run",
        meta: "2020    ·    로맨스    ·    드라마",
        story: [
            "커피 한 잔에 묻어나는 지난 연애의 기억들.",
            "그녀의 하루가 게임 속 스테이지처럼 쏜살같이 흘러간다.",
        ],
        credit: STUDIO,
        file: None,
    },
];
