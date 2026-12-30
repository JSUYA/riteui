use crate::{EventLog, *};
use riteui::{
    AnimatedImage, Canvas, Chart, FlexDirection, FlexWrap, LegendPosition, Lottie, Markdown, Radio,
    Section, Shape,
};
mod controls;
mod events;
mod feedback;
mod hosts;
mod layout;
mod lists;
mod platform;
mod text;
mod visual;
use hosts::Sandbox;
use std::rc::Rc;

impl Component for Sandbox {
    fn view(&self, cx: &Context) -> impl View {
        cx.provide(self.clone());
        gallery::Gallery
    }
}

pub fn application() -> App {
    let host = Sandbox::default();
    App::new(host.clone())
        .widget_host(Rc::new(host.clone()))
        .web_engine(Rc::new(host))
}

pub const GROUPS: &[(&str, &str, &str)] = &[
    ("controls", "입력과 선택", "sliders"),
    ("text", "텍스트", "type"),
    ("layout", "레이아웃", "layout"),
    ("lists", "목록과 탐색", "list"),
    ("feedback", "알림과 대화상자", "dialog"),
    ("visual", "이미지와 그래픽", "image"),
    ("platform", "미디어와 플랫폼", "monitor"),
    ("events", "동작과 이벤트", "cursor"),
];

#[derive(Clone, Copy)]
pub enum Preview {
    Inline(fn() -> Element),
    Open(&'static str),
    Example(&'static str),
}

pub struct Demo {
    pub preview: Preview,
    pub name: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub guide: &'static str,
    pub draw: fn(&Context, EventLog) -> Element,
    module: &'static str,
    function: &'static str,
}

impl Demo {
    // Display the function that actually runs, including its callbacks.
    pub fn source(&self) -> &str {
        let start = self
            .module
            .find(&format!("pub fn {}(", self.function))
            .unwrap();
        let body = &self.module[start..];
        &body[..body.find("\n}").unwrap() + 2]
    }
}

macro_rules! demo {
    (@preview $name:ident, open($label:literal)) => { Preview::Open($label) };
    (@preview $name:ident, example($api:literal)) => { Preview::Example($api) };
    (@preview $name:ident, $widget:expr) => {
        Preview::Inline(|| ($widget).id(concat!("preview-", stringify!($name))).into_element())
    };
    ($name:ident, $group:ident::$function:ident, $label:literal, $guide:literal, $($preview:tt)+) => {
        Demo {
            preview: demo!(@preview $name, $($preview)+),
            name: stringify!($name),
            label: $label,
            group: stringify!($group),
            guide: $guide,
            draw: |cx, log| $group::$function(cx, log).into_element(),
            module: include_str!(concat!(stringify!($group), ".rs")),
            function: stringify!($function),
        }
    };
}

pub const DEMOS: &[Demo] = &[
    demo!(
        Button,
        controls::button,
        "버튼",
        "클릭과 길게 누르기를 구분합니다. 비활성 상태와 키보드 포커스도 비교해 보세요.",
        Button::new("눌러 보세요").on_click(|| {})
    ),
    demo!(
        Switch,
        controls::switch,
        "스위치",
        "스위치를 눌러 설정 값과 연결된 상태가 함께 바뀌는지 확인하세요.",
        Switch::new(true).accessible_label("알림")
    ),
    demo!(
        TextField,
        text::field,
        "한 줄 입력",
        "문자를 입력하고 선택해 보세요. #은 거부되며 최대 24자까지 입력할 수 있습니다.",
        TextField::new("RiteUI".to_owned())
            .width(162)
            .height(46)
            .padding((0, 12))
            .vertical_text_align(TextAlign::Center)
            .background(Color::hex(WHITE))
            .corner_radius(10)
    ),
    demo!(
        Chart,
        visual::chart,
        "차트",
        "점이나 범례를 누르고 휠로 확대하세요. 영역 차트는 같은 X 좌표의 값을 함께 선택합니다.",
        Chart::pie([
            ("A", 50., Color::hex(PRIMARY)),
            ("B", 32., Color::hex(0x18a68a)),
            ("C", 18., Color::hex(0xef8256)),
        ])
        .legend(LegendPosition::None)
        .width(172)
        .height(102)
    ),
    demo!(
        Grid,
        layout::grid,
        "그리드",
        "격자에서 셀을 선택하고 열 수를 전환하세요. 첫 타일은 두 열을 차지합니다.",
        Grid::new()
            .columns([px(40); 3])
            .rows([px(32); 2])
            .spacing(5)
            .children((0..6).map(|i| layout::tile(i, 40, 32).cell(i as u32 / 3, i as u32 % 3)))
    ),
    demo!(
        Checkbox,
        controls::checkbox,
        "체크박스",
        "여러 항목을 독립적으로 선택하세요. 선택한 항목의 수가 표시됩니다.",
        Checkbox::new("새 소식", true)
    ),
    demo!(
        Image,
        visual::image,
        "이미지 뷰어",
        "이미지를 넘기고 확대하거나 다시 불러오세요. 파일이 없을 때의 로드 결과도 확인할 수 있습니다.",
        image_asset("land-0", 156, 76).corner_radius(10)
    ),
    demo!(
        ProgressIndicator,
        controls::progress,
        "진행 표시줄",
        "값을 조절하고 연속형, 구간형, 대기 상태의 진행 표시를 비교하세요.",
        ProgressIndicator::new(0.65)
            .width(168)
            .height(26)
            .thickness(10)
    ),
    demo!(
        List,
        lists::list,
        "가상 목록",
        "1,000개 항목을 스크롤하거나 특정 행으로 이동하세요. 생성된 행의 범위를 확인할 수 있습니다.",
        List::new(
            vec!["RiteUI", "Gallery", "Rust"],
            |s| *s,
            |s| Text::new(s).font_size(15)
        )
        .row_extent(26)
        .width(118)
        .height(78)
    ),
    demo!(
        IconButton,
        controls::icon_button,
        "아이콘 버튼",
        "아이콘을 눌러 즐겨찾기를 전환합니다. 아이콘의 접근성 이름도 함께 바뀝니다.",
        IconButton::new(asset("icons/bookmark.svg"))
            .accessible_label("저장")
            .icon_width(28)
            .icon_height(28)
            .icon_color(Color::hex(PRIMARY))
            .background(Color::hex(WHITE))
            .corner_radius(26)
            .width(52)
            .height(52)
            .padding(12)
            .on_click(|| {})
    ),
    demo!(
        PageView,
        lists::pages,
        "페이지 뷰어",
        "가로로 밀거나 이전과 다음을 눌러 페이지를 넘겨 보세요.",
        PageView::new(1_usize)
            .width(156)
            .height(76)
            .clip(true)
            .corner_radius(10)
            .children(
                (0..3).map(|i| image_asset(&format!("land-{i}"), 156, 76).fit(FittingMode::Cover))
            )
    ),
    demo!(
        Lottie,
        visual::lottie,
        "로티 애니메이션",
        "벡터 애니메이션을 재생하거나 중간 프레임으로 이동하세요. 한 번 재생하면 완료를 알립니다.",
        Lottie::new(asset("orbit.json")).width(96).height(96)
    ),
    demo!(
        Radio,
        controls::radio,
        "라디오 버튼",
        "선택 상태를 직접 관리하는 두 옵션 중 하나를 선택하세요.",
        Radio::new(true).accessible_label("오전")
    ),
    demo!(
        RadioGroup,
        controls::radio_group,
        "라디오 그룹",
        "하나의 값에 여러 옵션을 연결합니다. 크기를 바꾸면 미리보기도 바뀝니다.",
        RadioGroup::new(0, [(0, "오전"), (1, "오후")]).horizontal()
    ),
    demo!(
        Text,
        text::text,
        "텍스트와 링크",
        "문장 속 링크를 누르거나 글자를 다시 표시해 보세요. 렌더링이 끝나면 크기를 기록합니다.",
        Text::new("RiteUI")
            .font_size(30)
            .font_weight(FontWeight::Bold)
    ),
    demo!(
        TextEditor,
        text::editor,
        "여러 줄 편집",
        "줄바꿈, 선택, 서식 경계와 링크를 시험하세요. #은 거부되며 최대 120자까지 입력할 수 있습니다.",
        TextEditor::new("RiteUI\n메모".to_owned())
            .width(162)
            .height(90)
            .font_size(15)
            .padding(6)
            .background(Color::hex(WHITE))
            .corner_radius(10)
    ),
    demo!(
        Markdown,
        text::markdown,
        "마크다운 뷰어",
        "원문을 편집하고 제목, 강조, 목록, 인라인 코드를 결과와 비교하세요.",
        Markdown::new("**RiteUI** · `ui!()`").width(162)
    ),
    demo!(
        Row,
        layout::row,
        "가로 배치",
        "간격과 세로 정렬을 바꿔 높이가 다른 세 요소를 배치해 보세요.",
        Row::new()
            .spacing(6)
            .align(Align::Center)
            .children((0..3).map(|i| layout::tile(i, 40, 36 + i as i32 * 18)))
    ),
    demo!(
        Column,
        layout::column,
        "세로 배치",
        "너비가 다른 요소를 세로로 쌓고 가로 정렬과 간격을 바꾸세요.",
        Column::new()
            .spacing(4)
            .children((0..3).map(|i| layout::tile(i, 66 + i as i32 * 32, 27)))
    ),
    demo!(
        Flex,
        layout::flex,
        "자동 줄바꿈",
        "영역의 너비를 바꿔 태그가 다음 줄로 이동하는 위치를 확인하세요.",
        Flex::new()
            .direction(FlexDirection::Row)
            .wrap(FlexWrap::Wrap)
            .width(140)
            .height(76)
            .children((0..5).map(|i| layout::tile(i, 40, 32).margin(3)))
    ),
    demo!(
        Section,
        lists::sections,
        "섹션 목록",
        "섹션 제목과 각 항목을 구분합니다. 목록을 스크롤하고 행을 선택하세요.",
        List::sections(
            vec![Section::new("오늘", vec![1, 2])],
            |s| title(&s.key, 15),
            |n| *n,
            |n| Text::new(format!("항목 {n}")).font_size(14)
        )
        .width(114)
        .height(76)
    ),
    demo!(
        ScrollView,
        lists::scroll,
        "스크롤 영역",
        "휠 또는 드래그로 이동하세요. 시작과 끝으로 이동하는 컨트롤러도 시험할 수 있습니다.",
        ScrollView::new(
            Text::new("하나\n둘\n셋\n넷\n다섯")
                .multiline(true)
                .font_size(16)
        )
        .scroll_bar(riteui::ScrollBarVisibility::Always)
        .width(96)
        .height(72)
    ),
    demo!(
        NavigationStack,
        lists::navigation,
        "화면 전환",
        "화면을 쌓고 돌아가며 페이지가 나타나고 사라지는 순서를 확인하세요.",
        open("화면 이동")
    ),
    demo!(
        Dialog,
        feedback::dialog,
        "대화상자",
        "직접 구성한 대화상자에서 색을 고르거나 바깥을 눌러 닫으세요.",
        open("색상 선택")
    ),
    demo!(
        AlertDialog,
        feedback::alert,
        "확인 대화상자",
        "확인과 취소를 구분합니다. 바깥을 누르거나 뒤로 가는 동작도 시험하세요.",
        open("대화상자 열기")
    ),
    demo!(
        Toast,
        feedback::toast,
        "일시 알림",
        "짧은 알림을 띄워 보세요. 메시지가 사라질 때 숨김 이벤트가 기록됩니다.",
        open("알림 표시")
    ),
    demo!(
        AnimatedImage,
        visual::animated,
        "프레임 애니메이션",
        "여러 장의 그림을 순서대로 재생합니다. 일시 정지, 정지, 프레임 이동을 시험하세요.",
        AnimatedImage::frames((0..3).map(|i| asset(&format!("land-{i}.svg"))))
            .width(156)
            .height(76)
            .decode_at_view_size(true)
            .corner_radius(10)
            .loops(1)
            .frame_delay(650)
    ),
    demo!(
        Canvas,
        visual::canvas,
        "벡터 드로잉",
        "도형과 곡선으로 그린 그림입니다. 그림의 색과 형태를 바꾸고 다시 그려 보세요.",
        Canvas::new(148., 80.).width(148).height(80).shapes(vec![
            Shape::circle((52., 40.), 35.).fill(Color::hex(PRIMARY)),
            Shape::rounded_rect(70., 14., 66., 58., 14.).fill(Color::hex(0x18a68a)),
        ])
    ),
    demo!(
        MediaSurface,
        platform::media,
        "미디어 프레임",
        "앱에서 만든 RGBA 프레임을 실시간으로 전송합니다. 일시 정지와 좌우 반전을 시험하세요.",
        open("프레임 전송")
    ),
    demo!(
        VideoPlayer,
        platform::video,
        "비디오 플레이어",
        "로컬 플레이어로 준비, 재생, 일시 정지, 정지를 시험합니다. 미리보기에는 Lottie를 사용합니다.",
        open("재생 제어")
    ),
    demo!(
        WebView,
        platform::web,
        "웹 뷰",
        "macOS에서는 페이지 버튼을 눌러 WebKit 응답을 확인하세요. 아래 버튼으로 웹 이벤트를 개별 시험할 수 있습니다.",
        open("로컬 HTML 열기")
    ),
    demo!(
        AppWidget,
        platform::widget,
        "앱 위젯",
        "위젯을 눌러 연결하고 다시 눌러 그림을 갱신하세요. 아래 버튼으로 오류와 재시도를 시험할 수 있습니다.",
        open("위젯 연결")
    ),
    demo!(
        GlSurface,
        platform::gl,
        "OpenGL 표면",
        "GL 영역에 렌더 콜백 횟수가 표시됩니다. 첫 프레임은 호스트가 요청할 수 있습니다.",
        open("렌더 요청")
    ),
    demo!(
        ZStack,
        layout::stack,
        "겹쳐 놓기",
        "색상 카드를 눌러 겹치는 순서와 크기를 바꾸세요.",
        example("ZStack::new")
    ),
    demo!(
        Place,
        layout::place,
        "컴포넌트 배치",
        "Place로 Text의 위치와 크기를 부모 컨테이너에서 조절합니다.",
        example("Place { at, child }")
    ),
    demo!(
        GridList,
        lists::tiles,
        "격자 목록",
        "여러 열로 표시한 List입니다. 스크롤해서 타일을 누르거나 열 수를 바꾸세요.",
        example("List::grid")
    ),
    demo!(
        PointerEvents,
        events::pointer,
        "포인터와 키보드",
        "영역에 마우스를 올리고 누르거나 휠을 돌려 보세요. 포커스를 둔 채 키보드도 사용해 보세요.",
        example("on_touch_event")
    ),
    demo!(
        DragDrop,
        events::drag,
        "드래그 앤 드롭",
        "왼쪽 타일을 오른쪽 영역에 놓으세요. 드래그 값이 승인되면 대상이 바뀝니다.",
        example("draggable · on_drop")
    ),
    demo!(
        Motion,
        events::motion,
        "상태 애니메이션",
        "전환을 누른 뒤 진행 중에 다시 눌러 크기, 위치, 색상의 변화를 확인하세요.",
        example("animate · Motion")
    ),
];
