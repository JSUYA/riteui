use super::{app, catalog::*};
use riteui::Harness;
use std::collections::HashSet;

fn tap(ui: &Harness, id: &str) {
    ui.click(id);
    ui.finish_transitions();
    assert_eq!(ui.check(), [], "after {id}");
}

#[test]
fn the_catalog_has_unique_ids_art_sources_and_matching_detail_actions() {
    let ui = app(false).headless();
    ui.layout();
    assert_eq!(ui.check(), []);
    tap(&ui, "search");
    let mut seen = HashSet::new();
    for (id, film) in FILMS.iter().enumerate() {
        assert!(seen.insert(film.slug));
        assert!(asset(&format!("art/{}.jpg", film.slug)).is_file());
        if let Some(file) = film.file {
            assert!(asset(&format!("film/{file}")).is_file());
        }
        tap(&ui, &format!("item-{}", film.slug));
        assert_eq!(ui.text("title"), film.title);
        assert_eq!(ui.text("credit"), film.credit);
        assert_eq!(ui.has("play"), film.file.is_some());
        assert_eq!(ui.has("official"), id != LIVE);
        assert_eq!(ui.has("episode"), film.series());
        tap(&ui, "back");
    }
}

#[test]
fn search_tabs_episodes_and_saved_titles_preserve_selection() {
    let ui = app(false).headless();
    tap(&ui, "tab-saved");
    assert!(ui.has("empty"));
    tap(&ui, "tab-movies");
    assert!(!ui.has("item-live") && !ui.has("item-caminandes-3"));
    tap(&ui, "tab-series");
    tap(&ui, "item-caminandes-2");
    tap(&ui, "episode");
    assert_eq!(ui.text("title"), "카미난데스 3");
    tap(&ui, "save");
    tap(&ui, "back");
    tap(&ui, "tab-live");
    assert!(ui.has("item-live") && !ui.has("item-caminandes-2"));
    tap(&ui, "search");
    for query in ["강철의 눈물", "tears OF steel", "드라마"] {
        ui.type_text("query", query);
        ui.layout();
        assert!(ui.has("item-tears-of-steel"));
        assert!(!ui.has("item-sintel"));
    }
    tap(&ui, "item-tears-of-steel");
    tap(&ui, "save");
    tap(&ui, "back");
    assert_eq!(ui.text("query"), "드라마");
    ui.type_text("query", "없는 제목");
    ui.layout();
    assert!(ui.has("empty"));
    tap(&ui, "clear");
    assert!(ui.has("item-sintel"));
    tap(&ui, "tab-saved");
    for slug in ["tears-of-steel", "caminandes-3"] {
        tap(&ui, &format!("item-{slug}"));
        tap(&ui, "save");
        tap(&ui, "back");
        assert!(!ui.has(&format!("item-{slug}")));
    }
    assert!(ui.has("empty"));
    tap(&ui, "about");
    tap(&ui, "profile-home");
    assert!(ui.has("banner"));
}

#[test]
fn full_hd_playback_keeps_the_video_ratio_and_controls_in_view() {
    let ui = app(false).headless();
    ui.resize(1920., 1080.);
    tap(&ui, "play");
    ui.layout();
    let picture = ui.get("picture");
    let size = picture.size();
    assert_eq!(size.x * 9., size.y * 16.);
    if cfg!(tizen) {
        assert_eq!(
            picture.local_to_screen(Default::default()),
            Default::default()
        );
    }
    for id in ["seek", "toggle", "forward"] {
        let view = ui.get(id);
        let end = view.local_to_screen(view.size());
        assert!(end.x <= 1920. && end.y <= 1080., "{id} {end:?}");
    }
    tap(&ui, "exit");
}

#[test]
fn banners_and_shelves_wrap_and_fit_resized_windows() {
    let ui = app(false).headless();
    for (w, h) in [(1152., 720.), (1440., 900.), (1920., 1080.)] {
        ui.resize(w, h);
        assert_eq!(ui.check(), []);
        tap(&ui, "previous");
        tap(&ui, "details");
        assert_eq!(ui.text("title"), "빅 벅 버니");
        tap(&ui, "back");
        tap(&ui, "next");
        assert_eq!(ui.text("feature"), "SINTEL");
        tap(&ui, "hot-back");
        assert!(ui.has("hot-wing-it") && !ui.has("hot-live"));
        tap(&ui, "hot-next");
        assert!(ui.has("hot-live"));
    }
}
