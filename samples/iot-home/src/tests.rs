use super::{app, assistant::SAMPLES, demo, model::*};
use riteui::{
    Harness,
    testing::{ImageView, Navigator, PlayState, ViewState, advance_scroll_animations_at},
};
use std::time::{Duration, Instant};

fn dashboard() -> Harness {
    let ui = app(false, false).headless();
    ui.layout();
    assert_eq!(ui.check(), []);
    ui
}

fn tap(ui: &Harness, id: &str) {
    ui.click(id);
    ui.finish_transitions();
    assert_eq!(ui.check(), [], "after {id}");
}

fn has_icon(ui: &Harness, id: &str, symbol: &str) -> bool {
    let path = format!("icons/{symbol}.svg");
    ui.get(id)
        .children()
        .iter()
        .filter_map(ImageView::from_view)
        .any(|image| {
            assert!(image.image_options().load_with_view_size);
            let url = image.resource_url();
            let file = std::path::Path::new(&url);
            file.ends_with(&path) && file.is_file()
        })
}

#[test]
fn switch_thumb_slides_and_reverses_from_its_current_position() {
    let ui = dashboard();
    let thumb = ui.get("power-1").children()[1].clone();
    let x = || thumb.local_to_screen(Default::default()).x;
    let right = x();
    ui.click("power-1");
    ui.layout();
    let now = Instant::now();
    ui.window
        .advance_animation_frame_at(now + Duration::from_millis(50));
    let middle = x();
    assert!(
        right - 28. < middle && middle < right,
        "{right} -> {middle}"
    );
    ui.click("power-1");
    ui.layout();
    assert!((middle - x()).abs() < 1.);
    ui.window
        .advance_animation_frame_at(now + Duration::from_secs(1));
    assert_eq!(right, x());
}

#[test]
fn energy_pages_slide_in_opposite_directions_without_moving_the_buttons() {
    let ui = dashboard();
    tap(&ui, "nav-bolt");
    ui.layout();
    let arrow = || ui.get("next").local_to_screen(Default::default()).x;
    let fixed = arrow();
    for (button, sign) in [("next", 1.), ("prev", -1.)] {
        ui.click(button);
        ui.layout();
        let item = (1..=8)
            .find_map(|i| {
                let id = format!("usage-{i}");
                ui.has(&id).then(|| ui.get(&id))
            })
            .unwrap();
        let x = || item.local_to_screen(Default::default()).x;
        let start = x();
        let now = Instant::now();
        ui.window
            .advance_animation_frame_at(now + Duration::from_millis(60));
        let middle = x();
        ui.window
            .advance_animation_frame_at(now + Duration::from_secs(1));
        assert!(
            (start - middle) * sign > 0. && (middle - x()) * sign > 0.,
            "{button}: {start} -> {middle} -> {}",
            x()
        );
        assert_eq!(arrow(), fixed);
    }
}

#[test]
fn hover_and_press_paint_without_rebuilding_or_activating_controls() {
    let ui = dashboard();
    let check = |id: &str| {
        let view = ui.get(id);
        let renders = ui.renders();
        let border = view.borderline_width();
        view.set_state(ViewState::HOVERED, true);
        assert_eq!(view.borderline_width(), 2., "{id}");
        view.set_state(ViewState::PRESSED, true);
        assert!(view.actor_scale()[0] < 1. && view.opacity() < 1., "{id}");
        view.set_state(ViewState::PRESSED, false);
        assert_eq!(view.borderline_width(), 2., "{id}");
        assert_eq!(view.actor_scale()[0], 1., "{id}");
        view.set_state(ViewState::HOVERED, false);
        assert_eq!(view.borderline_width(), border, "{id}");
        assert_eq!(ui.renders(), renders, "{id}");
    };
    for id in [
        "nav-grid",
        "assistant",
        "register",
        "nav-activity",
        "scene-movie",
        "climate-more",
        "climate-power",
        "bucket-5",
        "room-2",
        "expand-room",
        "spot-1",
        "spot-power-1",
        "power-1",
        "device-2",
    ] {
        check(id);
    }
    tap(&ui, "nav-mic");
    check("example-1");
    check("read-aloud");
}

#[test]
fn navigation_keeps_the_rail_and_handles_an_immediate_back() {
    let ui = dashboard();
    let rail = ui.get("nav-grid");
    ui.click("nav-grid");
    assert!(ui.get("nav-grid") == rail);
    let nav = std::iter::successors(Some(ui.get("search")), |v| v.parent())
        .find_map(|v| Navigator::from_view(&v))
        .unwrap();
    assert!(nav.is_transition_running());
    assert!(nav.current_view().unwrap().opacity() < 1.);
    ui.finish_transitions();
    assert_eq!(nav.current_view().unwrap().opacity(), 1.);
    ui.click("device-2");
    ui.click("back");
    assert_eq!(ui.check(), []);
    ui.finish_transitions();
    assert!(ui.has("all-count") && !ui.has("viewer-name"));
}

#[test]
fn room_slide_follows_tabs_swipes_and_zoom_without_rebuilding_each_frame() {
    use riteui::{
        Vec2 as Vector2,
        testing::{PanGesture, PanState},
    };
    let ui = dashboard();
    let pages = ui.pages("room-photos");
    assert_eq!(pages.page_count(), Room::ALL.len() as i32 + 2);
    assert_eq!(pages.current_page(), 1);
    let width = pages.page_size().x;
    ui.click("room-2");
    ui.layout();
    let renders = ui.renders();
    let now = Instant::now();
    advance_scroll_animations_at(now + Duration::from_millis(100));
    let offset = pages.scroll_position().x;
    assert!(width < offset && offset < 2. * width, "{offset} / {width}");
    assert_eq!(ui.renders(), renders);
    advance_scroll_animations_at(now + Duration::from_secs(1));
    assert_eq!(pages.current_page(), 2);
    assert!(ui.has("spot-3") && !ui.has("spot-1"));
    assert!(ui.has("today"));

    for (state, x, dx, time_ms) in [
        (PanState::Started, 800., 0., 0),
        (PanState::Continuing, 370., -430., 100),
        (PanState::Finished, 370., 0., 250),
    ] {
        pages.on_pan(PanGesture {
            state,
            screen_position: Vector2::new(x, 300.),
            displacement: Vector2::new(dx, 0.),
            time_ms,
        });
    }
    advance_scroll_animations_at(Instant::now() + Duration::from_secs(1));
    assert_eq!(pages.current_page(), 3);
    assert!(ui.has("spot-6") && !ui.has("spot-3"));
    ui.click("expand-room");
    ui.layout();
    let now = Instant::now();
    ui.window
        .advance_animation_frame_at(now + Duration::from_millis(80));
    let midway = pages.actor_scale()[0];
    ui.window
        .advance_animation_frame_at(now + Duration::from_secs(1));
    assert!(1. < midway && midway < pages.actor_scale()[0], "{midway}");
    assert_eq!(pages.current_page(), 3);
}

#[test]
fn gallery_cycles_rooms_and_returns_to_live_controls() {
    let ui = dashboard();
    tap(&ui, "expand-room");
    assert!(has_icon(&ui, "expand-room", "collapse"));
    assert!(has_icon(&ui, "photos", "photo"));
    tap(&ui, "photos");
    assert!(has_icon(&ui, "photos", "grid"));
    assert_eq!(ui.text("photo-room"), "거실");
    assert!(!ui.has("spot-1") && !ui.has("spot-power-1"));
    let strip = ui.pages("room-photos");
    for (button, label, direction) in [("photo-prev", "현관", -1.), ("photo-next", "거실", 1.)]
    {
        let x = strip.scroll_position().x;
        ui.click(button);
        ui.layout();
        let now = Instant::now();
        advance_scroll_animations_at(now + Duration::from_millis(90));
        let travel = (strip.scroll_position().x - x) * direction;
        assert!(
            travel > 0. && travel < strip.page_size().x,
            "{button}: {travel}"
        );
        advance_scroll_animations_at(now + Duration::from_secs(1));
        assert_eq!(ui.text("photo-room"), label);
        ui.settle();
        ui.layout();
        assert_eq!(strip.current_page(), if direction > 0. { 1 } else { 4 });
    }
    tap(&ui, "photo-next");
    assert_eq!(ui.text("photo-room"), "침실");
    let next = || ui.get("photo-next").local_to_screen(Default::default()).x;
    let x = next();
    tap(&ui, "photo-next");
    assert_eq!(ui.text("photo-room"), "다용도실");
    assert_eq!(next(), x);
    tap(&ui, "photo-prev");
    tap(&ui, "photos");
    tap(&ui, "spot-power-3");
    tap(&ui, "expand-room");
    assert_eq!(ui.text("status-3"), "침실  ·  꺼짐");
    assert_eq!(ui.text("spot-status-3"), "꺼짐");
    tap(&ui, "room-4");
    assert!(!ui.has("spot-power-7") && !ui.has("spot-power-8"));
    assert_eq!(ui.text("spot-status-8"), "연결 끊김");
}

#[test]
fn dashboard_controls_fit_full_hd_in_both_room_modes() {
    let ui = dashboard();
    ui.resize(1920., 1080.);
    ui.settle();
    for controls in [
        &["register", "climate-open", "climate-more", "bucket-7"][..],
        &["expand-room", "photos"],
    ] {
        ui.layout();
        for id in controls {
            let view = ui.get(id);
            let end = view.local_to_screen(view.size());
            assert!(end.x <= 1920. && end.y <= 1080., "{id} {end:?}");
            if cfg!(tizen) {
                assert!(end.y <= 980., "{id} {end:?}");
            }
        }
        tap(&ui, "expand-room");
    }
}

#[test]
fn dashboard_fits_a_smaller_display_and_keeps_its_state_on_resize() {
    let ui = dashboard();
    tap(&ui, "scene-moon");
    ui.resize(1024., 768.);
    ui.settle();
    ui.layout();
    for id in ["nav-home", "register", "device-5", "assistant"] {
        let view = ui.get(id);
        let top = view.local_to_screen(Default::default());
        let bottom = view.local_to_screen(view.size());
        let inset = (768. - 1024. * 2. / 3.) / 2.;
        assert!(top.x >= 0. && top.y >= inset, "{id} {top:?}");
        assert!(
            bottom.x <= 1024. && bottom.y <= 768. - inset,
            "{id} {bottom:?}"
        );
        assert!(top.x < bottom.x && top.y < bottom.y);
    }
    ui.resize(1920., 1280.);
    ui.settle();
    ui.layout();
    assert_eq!(ui.text("status-2"), "거실  ·  26°C");
    assert_eq!(ui.check(), []);
}

#[test]
fn power_room_filters_and_offline_recovery() {
    let ui = dashboard();
    assert!(has_icon(&ui, "nav-activity", "dot"));
    assert_eq!(ui.text("device-count"), "4");
    tap(&ui, "power-1");
    assert_eq!(ui.text("status-1"), "거실  ·  꺼짐");
    assert_eq!(ui.text("watts"), "현재 773 W");
    tap(&ui, "room-4");
    assert_eq!(ui.text("device-count"), "2");
    assert!(!ui.has("device-1"));
    assert!(has_icon(&ui, "spot-8", "wifi-off"));
    tap(&ui, "device-7");
    assert!(has_icon(&ui, "security", "d-lock-open"));
    tap(&ui, "security");
    assert!(has_icon(&ui, "security", "d-lock"));
    tap(&ui, "back");
    assert!(has_icon(&ui, "spot-7", "d-lock-open"));
    tap(&ui, "device-8");
    assert!(!ui.has("power-8"));
    tap(&ui, "reconnect");
    tap(&ui, "security");
    assert_eq!(ui.text("viewer-power"), "모니터링 중");
    tap(&ui, "back");
    assert_eq!(ui.text("connected"), "8대 연결 중");
    assert!(!has_icon(&ui, "nav-activity", "dot"));
    assert!(!has_icon(&ui, "spot-8", "wifi-off"));
}

#[test]
fn add_validate_page_and_remove() {
    let ui = dashboard();
    tap(&ui, "register");
    assert!(has_icon(&ui, "suggest", "spark"));
    assert!(has_icon(&ui, "pair-room-1", "unselected"));
    tap(&ui, "submit");
    assert_eq!(ui.text("form-error"), "이름을 1~10자로 입력해 주세요.");
    ui.type_text("device-name", "무드등");
    tap(&ui, "submit");
    assert_eq!(ui.text("form-error"), "이미 사용 중인 이름입니다.");
    tap(&ui, "kind-3");
    tap(&ui, "pair-room-1");
    assert!(has_icon(&ui, "pair-room-1", "check"));
    ui.type_text("device-name", "작은 스피커");
    tap(&ui, "submit");
    assert_eq!(ui.text("viewer-name"), "작은 스피커");
    assert_eq!(ui.text("viewer-room"), "침실");
    assert!(ui.has("usage-empty"));
    tap(&ui, "more");
    assert_eq!(ui.text("level"), "40%");
    tap(&ui, "back");
    tap(&ui, "nav-grid");
    assert_eq!(ui.text("all-count"), "9");
    assert_eq!(ui.text("status-9"), "침실  ·  40%");
    tap(&ui, "next");
    assert!(ui.has("device-8"));
    tap(&ui, "prev");
    tap(&ui, "device-9");
    tap(&ui, "forget");
    assert!(has_icon(&ui, "keep", "close"));
    tap(&ui, "keep");
    assert!(!ui.has("remove"));
    tap(&ui, "forget");
    tap(&ui, "remove");
    assert_eq!(ui.text("all-count"), "8");
    assert!(!ui.has("device-9"));
    tap(&ui, "nav-activity");
    assert_eq!(ui.text("event-0"), "작은 스피커 등록 해제");
}

#[test]
fn long_names_fit_the_dashboard_and_stay_readable_in_detail() {
    let ui = dashboard();
    tap(&ui, "register");
    ui.type_text("device-name", "WWWWWWWWWW");
    tap(&ui, "submit");
    assert_eq!(ui.text("viewer-name"), "WWWWWWWWWW");
    tap(&ui, "back");
    assert_eq!(ui.text("name-9"), "WWWWWWWWWW");
}

#[test]
fn suggested_device_numbers_and_temperature_are_distinct() {
    let ui = dashboard();
    for i in 1..=2 {
        tap(&ui, "register");
        tap(&ui, "kind-1");
        tap(&ui, "suggest");
        tap(&ui, "submit");
        assert_eq!(ui.text("viewer-name"), format!("에어컨 {i}"));
        tap(&ui, "back");
    }
    tap(&ui, "nav-mic");
    tap(&ui, "example-1");
    assert!(ui.text("reply").contains("23°C"));
    ui.type_text("query", "에어컨 2 21도로 맞춰 줘");
    tap(&ui, "send");
    tap(&ui, "nav-home");
    assert_eq!(ui.text("status-2"), "거실  ·  23°C");
    assert_eq!(ui.text("status-10"), "거실  ·  21°C");
    assert_eq!(ui.text("status-9"), "거실  ·  꺼짐");
}

#[test]
fn all_device_viewers_expose_their_actual_controls() {
    let ui = dashboard();
    tap(&ui, "nav-grid");
    for (i, kind) in Kind::ALL.into_iter().enumerate() {
        tap(&ui, &format!("device-{}", i + 1));
        assert_eq!(ui.text("viewer-name"), kind.name());
        if kind.dial().is_some() {
            let before = ui.text("level");
            tap(&ui, "more");
            assert_ne!(ui.text("level"), before);
            tap(&ui, "less");
            assert_eq!(ui.text("level"), before);
        } else {
            if ui.has("reconnect") {
                tap(&ui, "reconnect");
            }
            let before = ui.text("viewer-power");
            tap(&ui, "security");
            assert_ne!(ui.text("viewer-power"), before);
        }
        assert!(ui.back());
        ui.finish_transitions();
    }
}

#[test]
fn chart_buckets_drill_down_and_live_power_are_consistent() {
    let ui = dashboard();
    tap(&ui, "energy-detail");
    let plot = || ui.chart("usage-chart");
    assert_eq!(ui.text("usage"), "4.42 kWh");
    assert_eq!(plot().x_axis().labels().len(), 8);
    assert!(plot().select_point(0, 5));
    assert_eq!(plot().selected_points()[0].data.y, 1.196);
    tap(&ui, "week");
    assert_eq!(ui.text("usage"), "30.52 kWh");
    assert_eq!(plot().x_axis().labels().len(), 7);
    tap(&ui, "next");
    tap(&ui, "prev");
    tap(&ui, "usage-2");
    assert_eq!(ui.text("device-usage"), "23.49 kWh");
    tap(&ui, "device-day");
    assert_eq!(ui.text("device-usage"), "3.40 kWh");
    let plot = || ui.chart("device-chart");
    assert!(plot().select_point(0, 5));
    assert_eq!(plot().selected_points()[0].data.y, 790.);
    tap(&ui, "less");
    assert_eq!(ui.text("level"), "23°C");
    tap(&ui, "back");
    assert_eq!(ui.text("live-power"), "실시간 전력   838 W");
    assert_eq!(ui.text("usage"), "30.52 kWh");
    tap(&ui, "day");
    assert_eq!(ui.text("usage"), "4.42 kWh");
}

#[test]
fn scenes_share_the_controls_and_leave_offline_devices_alone() {
    let ui = dashboard();
    tap(&ui, "scene-movie");
    assert_eq!(ui.text("status-1"), "거실  ·  20%");
    assert_eq!(ui.text("status-4"), "거실  ·  40%");
    tap(&ui, "scene-moon");
    assert_eq!(ui.text("status-2"), "거실  ·  26°C");
    tap(&ui, "scene-away");
    assert_eq!(ui.text("status-2"), "거실  ·  꺼짐");
    tap(&ui, "room-4");
    assert_eq!(ui.text("status-8"), "현관  ·  연결 끊김");
    tap(&ui, "room-1");
    tap(&ui, "scene-sun");
    assert_eq!(ui.text("status-1"), "거실  ·  80%");
}

#[test]
fn room_hotspots_and_thermostat_control_the_same_device() {
    let ui = dashboard();
    tap(&ui, "spot-power-1");
    assert_eq!(ui.text("status-1"), "거실  ·  꺼짐");
    assert_eq!(ui.text("spot-status-1"), "꺼짐");
    tap(&ui, "climate-less");
    assert_eq!(ui.text("climate-level"), "23°C");
    assert_eq!(ui.text("status-2"), "거실  ·  23°C");
    tap(&ui, "climate-power");
    assert_eq!(ui.text("status-2"), "거실  ·  꺼짐");
    tap(&ui, "expand-room");
    assert_eq!(ui.text("spot-status-2"), "꺼짐");
    tap(&ui, "spot-2");
    assert_eq!(ui.text("level"), "23°C");
    tap(&ui, "more");
    tap(&ui, "back");
    tap(&ui, "expand-room");
    assert_eq!(ui.text("climate-level"), "24°C");
    tap(&ui, "bucket-5");
    assert_eq!(ui.text("bucket-value"), "15시  ·  1196 Wh");
    tap(&ui, "room-3");
    tap(&ui, "add-here");
    tap(&ui, "suggest");
    tap(&ui, "submit");
    assert_eq!(ui.text("viewer-room"), "다용도실");
}

#[test]
fn registration_and_temperature_follow_the_selected_room() {
    let ui = dashboard();
    tap(&ui, "room-2");
    tap(&ui, "register");
    tap(&ui, "kind-1");
    tap(&ui, "suggest");
    tap(&ui, "submit");
    assert_eq!(ui.text("viewer-room"), "침실");
    tap(&ui, "back");
    tap(&ui, "climate-more");
    assert_eq!(ui.text("status-9"), "침실  ·  25°C");
    tap(&ui, "room-1");
    assert_eq!(ui.text("climate-level"), "24°C");
}

#[test]
fn paging_and_expanding_preserve_which_devices_the_photo_controls() {
    let ui = dashboard();
    tap(&ui, "register");
    tap(&ui, "suggest");
    tap(&ui, "submit");
    tap(&ui, "back");
    assert_eq!(ui.text("device-count"), "5");
    // A second lamp must not cover the first lamp's controls.
    let lamp = ui.get("spot-1").parent().unwrap();
    let a = lamp.local_to_screen(Default::default());
    let b = ui.get("spot-9").local_to_screen(Default::default());
    assert!((a.x - b.x).abs() >= lamp.size().x || (a.y - b.y).abs() >= lamp.size().y);
    tap(&ui, "next");
    assert!(ui.has("device-5") && ui.has("spot-5"));
    assert!(!ui.has("device-9") && !ui.has("spot-9"));
    tap(&ui, "expand-room");
    tap(&ui, "spot-5");
    assert_eq!(ui.text("viewer-name"), "로봇청소기");
    tap(&ui, "back");
    tap(&ui, "room-2");
    assert!(ui.has("spot-3") && !ui.has("spot-5"));
    assert!(!ui.has("next"));
}

#[test]
fn filter_and_search_work_together() {
    let ui = dashboard();
    tap(&ui, "nav-grid");
    tap(&ui, "filter-1");
    assert_eq!(ui.text("all-count"), "4");
    ui.type_text("search", "에어컨");
    ui.finish_transitions();
    assert_eq!(ui.text("all-count"), "1");
    tap(&ui, "filter-3");
    assert_eq!(ui.text("all-count"), "0");
    tap(&ui, "clear");
    assert_eq!(ui.text("all-count"), "1");
    tap(&ui, "filter-0");
    assert_eq!(ui.text("all-count"), "8");
}

#[test]
fn motion_follows_power_and_only_running_jobs_repeat() {
    let ui = dashboard();
    let player = |id| ui.lottie(id);
    let lamp = player("motion-1");
    assert_eq!(lamp.options().loop_count, 1);
    assert_eq!(lamp.options().desired_size, [0, 0]);
    assert!(lamp.resource_url().ends_with("d-lamp.json"));
    assert!(!ui.has("motion-5") && !ui.has("progress-5"));
    tap(&ui, "power-5");
    let progress = player("progress-5");
    assert_eq!(progress.play_state(), PlayState::Playing);
    assert_eq!(progress.options().loop_count, -1);
    assert_eq!(progress.options().desired_size, [0, 0]);
    assert!(lamp.view() == player("motion-1").view());
    let renders = ui.renders();
    ui.advance(Duration::from_millis(500));
    assert_eq!(ui.renders(), renders);
    tap(&ui, "expand-room");
    assert!(ui.has("progress-5"));
    tap(&ui, "photos");
    assert!(!ui.has("progress-5"));
    tap(&ui, "photos");
    tap(&ui, "spot-power-5");
    assert!(!ui.has("progress-5"));
    tap(&ui, "room-3");
    tap(&ui, "spot-power-6");
    assert!(ui.has("progress-6"));
    tap(&ui, "spot-6");
    assert_eq!(ui.text("viewer-power"), "세탁 중");
    tap(&ui, "power-6");
    assert!(!ui.has("progress-6"));
}

#[test]
fn sample_voice_can_be_cancelled_and_finished_without_a_microphone() {
    let ui = dashboard();
    tap(&ui, "assistant");
    tap(&ui, "listen");
    assert!(has_icon(&ui, "listen", "stop"));
    assert_eq!(ui.text("reply"), "듣는 중…");
    assert!(ui.has("listening-wave"));
    let renders = ui.renders();
    ui.advance(Duration::from_millis(520));
    assert_eq!(ui.renders(), renders);
    tap(&ui, "listen");
    assert!(has_icon(&ui, "listen", "mic"));
    assert!(!ui.has("listening-wave"));
    ui.advance(Duration::from_secs(2));
    assert_eq!(ui.text("reply"), "어떤 일을 도와드릴까요?");
    tap(&ui, "listen");
    tap(&ui, "register");
    ui.advance(Duration::from_secs(2));
    tap(&ui, "cancel");
    assert_eq!(ui.text("reply"), "어떤 일을 도와드릴까요?");
    tap(&ui, "listen");
    ui.advance(Duration::from_millis(1300));
    assert!(!ui.has("listening-wave"));
    assert!(SAMPLES.contains(&ui.text("transcript").as_str()));
    assert_ne!(ui.text("reply"), "듣는 중…");
    assert_eq!(ui.check(), []);
}

#[test]
fn typed_voice_and_touch_converge_on_one_state() {
    let ui = dashboard();
    tap(&ui, "nav-mic");
    tap(&ui, "example-0");
    ui.type_text("query", "에어컨 99도로 맞춰 줘");
    tap(&ui, "send");
    assert!(ui.text("reply").contains("16~30"));
    tap(&ui, "example-1");
    assert!(ui.text("reply").contains("23°C"));
    tap(&ui, "nav-home");
    assert_eq!(ui.text("status-1"), "거실  ·  꺼짐");
    assert_eq!(ui.text("status-2"), "거실  ·  23°C");
    tap(&ui, "nav-activity");
    assert_eq!(ui.text("event-0"), "에어컨 희망 온도 23°C");
}

#[test]
fn demo_actions_are_validated_before_changing_any_display() {
    let api = demo::services(false);
    let home = api.home.snapshot();
    for cmd in [
        Command::Level(1, 33),
        Command::Level(7, 1),
        Command::Power(8, true),
        Command::Remove(99),
    ] {
        assert!(api.home.execute(&home, cmd).is_err());
    }
    assert_eq!(home, api.home.snapshot());
    let expected = [
        Some(Command::Power(1, false)),
        Some(Command::Level(2, 23)),
        Some(Command::Scene(Scene::Movie)),
        None,
        Some(Command::Power(5, true)),
        None,
    ];
    for (s, action) in SAMPLES.iter().zip(expected) {
        let (message, command) = api.assistant.reply(&home, s);
        assert!(!message.is_empty());
        assert_eq!(command, action, "{s}");
    }
    assert_eq!(api.assistant.reply(&home, "모르는 질문").1, None);
    assert_eq!(api.assistant.reply(&home, "현관 도어록 열어 줘").1, None);
}
