use super::*;
use demos::DEMOS;
use riteui::{Harness, Role};

fn open(name: &str) -> Harness {
    let h = app().headless();
    h.click(&format!("open-{name}"));
    h.finish_transitions();
    h.layout();
    assert_eq!(h.text("demo-title"), name);
    h
}

#[test]
fn every_documented_component_has_an_example() {
    let api = include_str!("../../../app/llms.txt");
    let components = api
        .split_once("## Components\n")
        .unwrap()
        .1
        .split_once("## Commands")
        .unwrap()
        .0;
    let mut documented = 0;
    for section in components.split("### ").skip(1) {
        let (heading, body) = section.split_once('\n').unwrap();
        let name = heading.split('<').next().unwrap();
        let examples = if name == "Every component" {
            DEMOS
        } else {
            let demo = DEMOS
                .iter()
                .find(|d| d.name == name)
                .unwrap_or_else(|| panic!("missing {name}"));
            documented += 1;
            assert!(
                !matches!(demo.preview, demos::Preview::Example(_)),
                "{name}"
            );
            assert!(demo.source().contains(&format!("{name}::")), "{name}");
            std::slice::from_ref(demo)
        };
        for event in body
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .filter(|s| s.starts_with("on_"))
        {
            assert!(
                examples
                    .iter()
                    .any(|d| d.source().contains(&format!(".{event}("))),
                "missing {name}.{event}"
            );
        }
    }
    assert_eq!(
        DEMOS
            .iter()
            .filter(|d| !matches!(d.preview, demos::Preview::Example(_)))
            .count(),
        documented,
    );
}

#[test]
fn catalog_mounts_riteui_previews_without_taking_input() {
    let h = app().headless();
    for mode in ["view-grid", "view-list"] {
        h.click(mode);
        h.layout();
        h.pump();
        h.layout();
        assert_eq!(h.field("preview-TextField").text(), "RiteUI");
        assert!(h.chart("preview-Chart").frame().is_some());
        assert_eq!(h.pages("preview-PageView").page_count(), 3);
        assert_eq!(h.pages("preview-PageView").current_page(), 1);
        assert_eq!(h.get("preview-Switch").accessible().role(), Role::Switch);
        assert_eq!(
            h.get("preview-Checkbox").accessible().role(),
            Role::CheckBox
        );
        assert!(!h.outline().contains("preview-"));
        assert!(!h.has("web") && !h.has("widget") && !h.has("video"));
        assert_eq!(h.check(), []);
    }
}

#[test]
fn visit_every_example_and_its_source() {
    let h = app().headless();
    h.layout();
    let mut issues = vec![];
    for demo in DEMOS {
        h.click(&format!("open-{}", demo.name));
        h.finish_transitions();
        h.layout();
        assert_eq!(h.text("demo-title"), demo.name);
        h.pump();
        h.layout();
        for issue in h.check() {
            issues.push((demo.name, issue));
        }
        h.click("source");
        assert!(h.text("rust").contains("pub fn "));
        h.click("events");
        h.click("reset");
        h.click("back");
        h.finish_transitions();
    }
    assert_eq!(issues, []);
}

#[test]
fn detail_drops_covered_cards_and_restores_catalog_scroll() {
    let h = app().headless();
    h.layout();
    for mode in ["view-grid", "view-list"] {
        h.click(mode);
        h.layout();
        let catalog = h.scroll("catalog");
        catalog.scroll_to_position(riteui::Vec2::new(0., 180.));
        h.layout();
        assert_eq!(catalog.scroll_position().y, 180.);
        h.click("open-Switch");
        h.finish_transitions();
        h.layout();
        assert!(!h.has("open-Button"));
        assert!(!h.has("preview-Switch"));
        h.click("toggle");
        assert_eq!(h.text("status"), "꺼짐");
        h.click("back");
        h.finish_transitions();
        h.layout();
        assert!(h.has("open-Button"));
        assert_eq!(h.scroll("catalog").scroll_position().y, 180.);
    }
}

#[test]
fn explorer_categories_bookmarks_and_view_modes() {
    let h = app().headless();
    h.layout();
    assert_eq!(h.check(), []);
    h.click("group-controls");
    h.click("save-Switch");
    h.click("group-saved");
    assert_eq!(h.text("result-count"), "1");
    h.click("view-list");
    h.click("open-Switch");
    h.click("save-current");
    h.click("back");
    assert!(h.has("empty"));
    h.click("show-all");
    h.click("group-text");
    assert_eq!(h.text("result-count"), "4");
    assert!(h.has("open-Text") && h.has("open-TextEditor") && h.has("open-TextField"));
    assert!(!h.has("open-Button"));
    h.click("group-all");
    h.click("view-grid");
    assert_eq!(h.text("result-count"), DEMOS.len().to_string());
    assert_eq!(h.check(), []);
}

#[test]
fn resize_and_navigate_between_examples() {
    let h = app().headless();
    for (width, height) in [(820., 730.), (1920., 1080.), (1920., 1280.)] {
        h.resize(width, height);
        h.layout();
        assert!(!h.has("search"));
        assert!(h.has("group-all") && h.has("group-saved"));
        h.click("open-Button");
        h.finish_transitions();
        h.click("next");
        h.finish_transitions();
        h.layout();
        assert_eq!(h.text("demo-title"), "Switch");
        assert_eq!(h.check(), []);
        h.click("previous");
        h.finish_transitions();
        assert_eq!(h.text("demo-title"), "Button");
        assert!(h.back());
        h.finish_transitions();
        assert!(h.has("open-Button"));
    }
}

#[test]
fn reset_and_clear_are_independent() {
    let h = open("Button");
    h.click("press-me");
    assert_eq!(h.text("clicks"), "1회 클릭");
    assert_eq!(h.text("event-0"), "on_click");
    h.click("clear");
    assert!(h.has("no-events"));
    assert_eq!(h.text("clicks"), "1회 클릭");
    h.click("reset");
    assert_eq!(h.text("clicks"), "0회 클릭");
}

#[track_caller]
fn recorded(h: &Harness, name: &str) {
    let entries: Vec<_> = (0..32)
        .map(|i| format!("event-{i}"))
        .take_while(|id| h.has(id))
        .map(|id| h.text(&id))
        .collect();
    assert!(
        entries.iter().any(|n| n == name),
        "missing {name} in {entries:?}"
    );
}

#[test]
fn control_events_change_the_preview() {
    for (name, id, output, value, event) in [
        ("Switch", "toggle", "status", "꺼짐", "on_change"),
        ("Checkbox", "updates", "total", "2개 선택", "on_change"),
        ("IconButton", "mark", "mark-label", "저장 취소", "on_click"),
        ("Radio", "pm", "choice", "오후", "on_select"),
        (
            "RadioGroup",
            "size-2",
            "size-label",
            "Aa  30 px",
            "on_change",
        ),
        ("ProgressIndicator", "more", "percent", "50%", "on_click"),
        ("PageView", "next-page", "page-number", "2 / 3", "page"),
    ] {
        let h = open(name);
        h.click(id);
        h.layout();
        assert_eq!(h.text(output), value, "{name}");
        recorded(&h, event);
        assert_eq!(h.check(), [], "{name}");
    }
}

#[test]
fn keyboard_edits_survive_events_before_text_changed() {
    for (demo, id) in [("TextField", "field"), ("TextEditor", "editor")] {
        let h = open(demo);
        let field = h.field(id);
        // The window delivers text changes after cursor and selection signals.
        let initial = field.text();
        let edited = format!("a{initial}");
        field.sync_software_edit(edited.clone(), 0..0, 1);
        field.emit_native_cursor_position_changed(1);
        field.queue_software_text_changed();
        assert!(h.window.deliver_text_changes());
        assert_eq!(h.text(id), edited);
        assert_eq!(field.cursor_position(), 1);
        assert_eq!(h.text("value-0"), edited.replace('\n', " ↵ "));

        assert!(!h.get("select-all").is_focus_on_touch_enabled());
        h.click("select-all");
        assert!(field.view().is_effectively_focused());
        assert_eq!(field.selected_text(), edited);
        let len = field.text_length();
        field.sync_software_edit("한글".into(), 0..len, 2);
        field.emit_native_selection_cleared();
        field.emit_native_cursor_position_changed(2);
        field.queue_software_text_changed();
        assert!(h.window.deliver_text_changes());
        assert_eq!(h.text(id), "한글");
        assert_eq!(h.text("event-0"), "on_change");
        assert_eq!(h.text("value-0"), "한글");
        if id == "field" {
            assert_eq!(h.text("length"), "2 / 24");
            assert!(!h.get("erase").is_focus_on_touch_enabled());
            h.click("erase");
            assert!(field.view().is_effectively_focused());
            assert_eq!(h.text("length"), "0 / 24");
        } else {
            h.click("select-all");
            h.click("clear-selection");
            assert!(field.view().is_effectively_focused());
            assert!(field.selected_text().is_empty());
        }
    }
}

#[test]
fn input_and_selection_events_are_inspectable() {
    for (demo, id) in [("TextField", "field"), ("TextEditor", "editor")] {
        let h = open(demo);
        let field = h.field(id);
        let (at, link) = if id == "field" {
            (7, "rite")
        } else {
            (1, "note")
        };
        assert_eq!(field.activate_anchor_at(at).as_deref(), Some(link));
        field.emit_native_input_rejected(riteui::RejectReason::Denied);
        recorded(&h, "on_reject");
        field.emit_native_maximum_length_reached();
        recorded(&h, "on_max_length");
        field.emit_native_cursor_position_changed(2);
        recorded(&h, "on_cursor_change");
        field.emit_native_typing_style_changed(1);
        recorded(&h, "on_typing_style_change");
        h.type_text(id, "한글 abc");
        assert_eq!(h.text(id), "한글 abc");
        recorded(&h, "on_change");
        h.click("select-all");
        recorded(&h, "on_selection_change");
    }
    let h = open("Markdown");
    h.click("md-toggle");
    h.type_text("md-input", "## Hello");
    h.click("md-toggle");
    assert!(h.has("markdown"));
    h.click("md-toggle");
    assert_eq!(h.text("md-input"), "## Hello");
}

#[test]
fn gestures_focus_and_keys_reach_the_input_pad() {
    use riteui::testing::{InputEvent, InputSource, LongPressEvent, LongPressState, WheelType};
    use riteui::{InputPoint, KeyEvent, KeyState, PointState, PointerEvent, WheelEvent};
    let h = open("PointerEvents");
    let pad = h.get("pad");
    let point = InputPoint {
        device_id: 1,
        position: [4., 12.],
        time_ms: 0,
    };
    let event = |state| PointerEvent { point, state };
    let send = |source| pad.dispatch_input(&InputEvent::new(source));
    send(InputSource::Hover(event(PointState::Motion)));
    send(InputSource::Touch(event(PointState::Started)));
    send(InputSource::LongPress(LongPressEvent {
        point,
        state: LongPressState::Started,
    }));
    send(InputSource::Touch(event(PointState::Finished)));
    assert!(send(InputSource::Wheel(WheelEvent {
        kind: WheelType::Mouse,
        direction: 0,
        modifiers: 0,
        position: [4., 12.],
        delta: -1,
        time_ms: 1
    })));
    h.window.dispatch_key(
        &pad,
        KeyEvent {
            name: "a".into(),
            state: KeyState::Down,
            time_ms: 2,
        },
    );
    for name in [
        "on_hover_event",
        "on_touch_event",
        "on_long_press",
        "on_key",
        "on_wheel",
        "on_layout",
    ] {
        recorded(&h, name);
    }
    let h = open("DragDrop");
    assert!(h.drag("from", "to"));
    assert_eq!(h.text("to"), "RiteUI");
    recorded(&h, "on_drop");
}

#[test]
fn chart_callbacks_and_all_six_plots() {
    use riteui::Vec2;
    let h = open("Chart");
    let chart = h.chart("plot");
    let point = chart
        .frame()
        .unwrap()
        .scale
        .unwrap()
        .to_canvas(Vec2::new(1., 5.))
        .unwrap();
    assert!(chart.hover_at(Some(point)));
    assert!(chart.select_at(point));
    assert!(chart.activate_legend(1));
    assert!(chart.wheel_zoom(point, -1));
    for event in ["on_hover", "on_select", "on_legend", "on_viewport_change"] {
        recorded(&h, event);
    }
    for i in 0..6 {
        h.click(&format!("chart-{i}"));
        h.layout();
        let plot = h.chart("plot");
        let frame = plot.frame().unwrap();
        if i == 1 {
            let point = frame.scale.unwrap().to_canvas(Vec2::new(1., 5.)).unwrap();
            assert!(plot.select_at(point));
            assert_eq!(plot.selected_points().len(), 2);
            recorded(&h, "on_select_all");
        }
        assert_eq!(h.check(), [], "plot {i}");
    }
}

#[test]
fn platform_events_pass_through_mounted_controls() {
    let h = open("WebView");
    for (key, expected) in [
        ("load", "load_start url_change load_progress load_finish"),
        ("error", "load_error"),
        ("scroll", "scroll_edge over_scroll"),
        ("message", "message"),
        ("alert", "alert"),
        ("confirm", "confirm"),
        ("prompt", "prompt"),
        ("find", "find"),
        ("full", "fullscreen_change"),
        ("geo", "geolocation"),
        ("crash", "crash"),
    ] {
        h.click(&format!("send-{key}"));
        for event in expected.split_whitespace() {
            recorded(&h, &format!("on_{event}"));
        }
    }
    let h = open("AppWidget");
    for (key, name) in [
        ("add", "Added"),
        ("update", "ContentUpdated"),
        ("period", "UpdatePeriodChanged"),
        ("fault", "Faulted"),
        ("retry", "Added"),
        ("delete", "Deleted"),
        ("abort", "CreationAborted"),
        ("retry", "Added"),
    ] {
        h.click(&format!("send-{key}"));
        assert_eq!(h.text("widget-state"), name);
        recorded(&h, "on_event");
        assert_eq!(h.check(), [], "{key}");
    }
    h.click("widget");
    assert_eq!(h.text("widget-state"), "ContentUpdated");
    h.click("send-abort");
    h.click("widget");
    assert_eq!(h.text("widget-state"), "Added");
    let h = open("VideoPlayer");
    recorded(&h, "on_ready");
    for (command, status) in [
        ("play", "재생 중"),
        ("pause", "일시 정지"),
        ("stop", "정지"),
    ] {
        h.click(command);
        recorded(&h, command);
        assert_eq!(h.text("playback"), status);
        let movie = h.lottie("video-preview");
        assert_eq!(
            movie.play_state() == riteui::testing::PlayState::Playing,
            command == "play"
        );
    }
    let h = open("MediaSurface");
    h.click("flip");
    h.click("run");
    recorded(&h, "flip_horizontal");
    recorded(&h, "playing");
    let h = open("GlSurface");
    h.click("render");
    recorded(&h, "render");
}

#[test]
fn layouts_collections_and_motion_change() {
    for (demo, id, event) in [
        ("Grid", "cell-2", "on_click"),
        ("Grid", "columns", "columns"),
        ("GridList", "tile-1", "on_click"),
        ("List", "item-2", "on_click"),
        ("Section", "item-0", "on_click"),
        ("ScrollView", "item-1", "on_click"),
        ("Column", "gap", "on_click"),
        ("Row", "align", "on_click"),
        ("ZStack", "layer-1", "on_click"),
        ("Place", "move", "on_click"),
        ("Flex", "wrap", "width"),
        ("Canvas", "draw", "on_click"),
        ("Motion", "animate", "on_click"),
        ("Image", "zoom", "zoom"),
        ("AnimatedImage", "play", "on_click"),
        ("Lottie", "seek", "on_click"),
        ("Text", "reveal", "on_click"),
    ] {
        let h = open(demo);
        h.click(id);
        h.layout();
        recorded(&h, event);
    }
    let h = open("List");
    h.click("jump");
    h.layout();
    assert!(h.has("item-499"));
    recorded(&h, "on_visible_change");
    h.click("first");
    h.layout();
    assert!(h.has("item-0"));
}

#[test]
fn dialogs_routes_and_toast() {
    let h = open("Dialog");
    h.click("open");
    h.finish_transitions();
    h.click("green");
    h.finish_transitions();
    assert_eq!(h.text("value-0"), "초록");
    let h = open("AlertDialog");
    h.click("open");
    h.finish_transitions();
    assert!(h.back());
    h.finish_transitions();
    recorded(&h, "on_dismiss");
    let h = open("NavigationStack");
    h.click("push-1");
    h.finish_transitions();
    assert!(h.has("screen-2"));
    h.click("pop-2");
    h.finish_transitions();
    assert!(h.has("screen-1"));
    recorded(&h, "on_appear");
    recorded(&h, "on_disappear");
    recorded(&h, "on_screen_change");
    let h = open("Toast");
    h.click("toast");
    recorded(&h, "on_click");
}
