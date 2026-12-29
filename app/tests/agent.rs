use riteui::prelude::*;

#[test]
fn a_click_updates_the_accessible_label() {
    #[derive(PartialEq)]
    struct Power;
    impl Component for Power {
        fn view(&self, cx: &Context) -> impl View {
            let on = cx.state(|| false);
            ui!(Button {
                id: "power",
                text: if on.get() { "On" } else { "Off" },
                on_click: move || on.set(true)
            })
        }
    }

    let app = App::new(Power).headless();
    assert_eq!(app.text("power"), "Off");
    app.click("power");
    assert_eq!(app.text("power"), "On");
}

#[cfg(feature = "agent")]
#[test]
fn a_rejected_update_preserves_the_surface_and_failed_checks_stop_actions() {
    use riteui::agent::{Act, AgentUi, Expect};

    let ui = AgentUi::new(|_| ());
    ui.receive(
        r#"{"createSurface":{"surfaceId":"main","components":[
        {"id":"root","component":"Column","children":["name"]}
    ]}}"#,
    )
    .unwrap();
    assert_eq!(ui.unresolved().len(), 1);
    ui.receive(
        r#"{"updateComponents":{"surfaceId":"main","components":[
        {"id":"name","component":"TextField","placeholder":"Name","value":{"@path":"/name"}}
    ]}}"#,
    )
    .unwrap();
    assert!(ui.unresolved().is_empty());
    let app = App::new(ui.surface("main")).headless();
    app.act(&[Act::Type("name".into(), "Ada".into())]).unwrap();
    assert!(
        ui.receive(
            r#"{"updateComponents":{"surfaceId":"main","components":[
        {"id":"name","component":"TextField","value":"literal"}
    ]}}"#
        )
        .is_err()
    );
    assert!(
        app.act(&[
            Act::Expect("name".into(), Expect::Value("Bob".into())),
            Act::Type("name".into(), "Eve".into()),
        ])
        .is_err()
    );
    app.act(&[Act::Expect("name".into(), Expect::Value("Ada".into()))])
        .unwrap();
    assert!(app.check().is_empty());
}

#[cfg(feature = "agent")]
#[test]
fn agent_reference_matches_the_installed_engine() {
    let catalog = riteui::agent::Catalog::standard();
    assert_eq!(catalog.guide(), include_str!("../agent-guide.md"));
    assert_eq!(
        format!("{:#}", catalog.schema()),
        include_str!("../agent-catalog.json").trim_end()
    );
}

#[cfg(feature = "agent")]
#[test]
fn ratings_accept_only_whole_stars_in_range() {
    use riteui::agent::{AgentUi, Catalog, Contract, Entry};

    #[derive(Contract, PartialEq)]
    struct Rating {
        stars: f64,
    }
    impl Component for Rating {
        fn view(&self, _: &Context) -> impl View {
            ui!(Text { text: self.stars })
        }
    }
    let rating = Entry::of::<Rating>().validate(|name, value| {
        if name == "stars" && !value.as_u64().is_some_and(|n| n <= 5) {
            return Err(("expected 0 to 5 whole stars", r#"use "stars": 3"#));
        }
        Ok(())
    });
    let ui = AgentUi::with_catalog(Catalog::standard().with(rating), |_| ());
    ui.receive(r#"{"createSurface":{"surfaceId":"main","components":[]}}"#)
        .unwrap();
    for (stars, valid) in [
        ("0", true),
        ("3", true),
        ("5", true),
        ("-1", false),
        ("3.5", false),
        ("6", false),
    ] {
        let msg = r#"{"updateComponents":{"surfaceId":"main","components":[
            {"id":"root","component":"Rating","stars":STARS}
        ]}}"#
            .replace("STARS", stars);
        assert_eq!(ui.receive(&msg).is_ok(), valid, "{stars}");
    }
}
