use riteui_session::Session;
use serde_json::json;

#[test]
fn malformed_windows_fail_before_opening_a_display() {
    for input in [
        "",
        "!",
        r#"{"createSurface":{"surfaceId":"other","components":[]}}"#,
        r#"{"createSurface":{"surfaceId":"main","components":[{"id":"root","component":"Column","children":["missing"]}]}}"#,
    ] {
        assert!(riteui_session::run_surface(input, 350, 240, false).is_err());
    }
}

#[test]
fn edits_and_diagnostics_survive_the_binary_boundary() {
    assert!(Session::new(0, 100).is_err());
    let mut app = Session::new(350, 240).unwrap();
    let surface = json!({"createSurface":{"surfaceId":"main","components":[
        {"id":"root","component":"Column","children":["name","save"]},
        {"id":"name","component":"Text","text":{"@path":"/label"}},
        {"id":"save","component":"Button","text":"Save",
         "on_click":{"@call":"set","args":{"path":"/label","value":"Saved"}}}
    ],"dataModel":{"label":"Ready"}}});
    let render = |v: &serde_json::Value| json!({"messages":v.to_string()});
    let r = app.call("render", render(&surface)).unwrap();
    assert_eq!(r["isError"], false, "{r}");
    let invalid = json!({"updateComponents":{"surfaceId":"main","components":[
        {"id":"name","component":"Text","text":null}
    ]}});
    let r = app.call("render", render(&invalid)).unwrap();
    assert_eq!(r["isError"], true, "{r}");
    let issue = &r["structuredContent"]["issues"][0];
    assert_eq!(issue["path"], "/updateComponents/components/0/text");
    assert!(!issue["hint"].as_str().unwrap().is_empty());
    let steps = json!({"steps":[{"expect":{"id":"name","name":"Ready"}},{"click":"save"},
                                {"expect":{"id":"name","name":"Saved"}}]});
    let r = app.call("act", steps).unwrap();
    assert_eq!(r["isError"], false, "{r}");
    let mut other = Session::new(350, 240).unwrap();
    let view = other.call("observe", json!({})).unwrap();
    assert!(!view.to_string().contains("Saved"));
}
