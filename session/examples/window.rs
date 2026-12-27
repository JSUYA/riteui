use riteui_session::run_surface;

fn main() -> Result<(), String> {
    let messages = r#"{"createSurface":{"surfaceId":"main","dataModel":{"label":"Ready"},"components":[
        {"id":"root","component":"Column","children":["status","save"]},
        {"id":"status","component":"Text","text":{"@path":"/label"}},
        {"id":"save","component":"Button","text":"Save",
         "on_click":{"@call":"set","args":{"path":"/label","value":"Saved"}}}
    ]}}"#;
    run_surface(messages, 350, 240, std::env::args().any(|a| a == "--agent"))
}
