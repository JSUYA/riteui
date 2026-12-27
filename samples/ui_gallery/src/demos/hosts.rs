//! Local platform adapters for the gallery. Signals enter the same controls as a native host.
use super::*;
use riteui::adapters::{
    CookieWatch, DirectPage, History, ImageType, ImageUrl, ImageView, WebCommand, WebEngine,
    WebEngineType, WebEvent, WebEvents, WebPage, WebProfileBackend, WebRequest, WidgetEngine,
    WidgetEvents, WidgetHost, WidgetInstance,
};
use riteui::{WebViewOverScrolled, WebViewPageLoadError, WebViewScrollEdge, WidgetEvent};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[derive(Clone, Default)]
pub struct Sandbox {
    page: Rc<RefCell<Option<WebEvents>>>,
    html: Rc<RefCell<String>>,
    texture: Rc<RefCell<Option<ImageUrl>>>,
    handlers: Rc<RefCell<Vec<WebRequest>>>,
    widget: Rc<RefCell<Option<WidgetEvents>>>,
    alternate: Rc<Cell<bool>>,
}

impl PartialEq for Sandbox {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.page, &other.page)
    }
}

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

impl Sandbox {
    pub fn widget_event(&self, event: WidgetEvent) {
        let Some(widget) = self.widget.borrow().clone() else {
            return;
        };
        if event == WidgetEvent::CreationAborted {
            widget.emit(WidgetEvent::Deleted);
        }
        widget.emit(event);
        match event {
            WidgetEvent::Added => self.alternate.set(false),
            WidgetEvent::ContentUpdated => self.alternate.set(!self.alternate.get()),
            _ => return,
        }
        let frame: &[u8] = if self.alternate.get() {
            include_bytes!("../../assets/land-1.svg")
        } else {
            include_bytes!("../../assets/land-0.svg")
        };
        widget.frame(Some(ImageUrl::with_type(frame, ImageType::Svg)));
    }

    pub fn web_event(&self, key: &str) {
        let Some(page) = self.page.borrow().clone() else {
            return;
        };
        let url = "gallery://local".to_owned();
        match key {
            "load" => {
                page.emit(WebEvent::PageLoadStarted(url.clone()));
                page.emit(WebEvent::UrlChanged(url.clone()));
                page.emit(WebEvent::PageLoadInProgress(url.clone()));
                page.emit(WebEvent::PageLoadFinished(url));
            }
            "error" => page.emit(WebEvent::PageLoadError(WebViewPageLoadError {
                url,
                description: "Local test".into(),
                ..Default::default()
            })),
            "scroll" => {
                page.emit(WebEvent::ScrollEdgeReached(WebViewScrollEdge::Bottom));
                page.emit(WebEvent::OverScrolled(WebViewOverScrolled::Bottom));
            }
            "find" => page.emit(WebEvent::TextFound(3)),
            "full" => {
                page.emit(WebEvent::FullscreenEntered);
                page.emit(WebEvent::FullscreenExited);
            }
            "crash" => page.emit(WebEvent::WebProcessCrashed),
            "geo" => {
                page.geolocation_permission("local", "gallery");
            }
            _ => {
                for request in self.handlers.borrow().iter() {
                    match (key, request) {
                        ("message", WebRequest::AddMessageHandler(_, f)) => {
                            f("Hello RiteUI".into())
                        }
                        ("alert", WebRequest::RegisterAlert(f)) => {
                            f("Notice".into());
                        }
                        ("confirm", WebRequest::RegisterConfirm(f)) => {
                            f("Confirm?".into());
                        }
                        ("prompt", WebRequest::RegisterPrompt(f)) => {
                            f(("Name".into(), "RiteUI".into()));
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

impl WidgetHost for Sandbox {
    fn open(&self, _: &str) -> Option<Rc<dyn WidgetEngine>> {
        Some(Rc::new(self.clone()))
    }
    fn add_idle(&self, callback: Box<dyn FnOnce()>) -> bool {
        callback();
        true
    }
}

impl WidgetEngine for Sandbox {
    fn create(&self, _: &str, _: &str, _: [i32; 2], _: f32) -> Option<Box<dyn WidgetInstance>> {
        Some(Box::new(self.clone()))
    }
}

impl WidgetInstance for Sandbox {
    fn instance_id(&self) -> &str {
        "gallery"
    }
    fn title(&self) -> &str {
        "RiteUI"
    }
    fn bind(&self, events: WidgetEvents) {
        self.widget.replace(Some(events));
    }
    fn pause(&self, _: bool) -> bool {
        true
    }
    fn resize(&self, _: [i32; 2]) {}
    fn cancel_touch(&self) -> bool {
        true
    }
    fn retry(&self) {
        self.widget_event(WidgetEvent::Added);
    }
}

impl WebEngine for Sandbox {
    fn available(&self, _: WebEngineType) -> bool {
        true
    }
    fn initialize(&self, _: WebEngineType, _: &[String]) -> bool {
        true
    }
    fn create_profile(
        self: Rc<Self>,
        _: &str,
        _: bool,
        _: &str,
    ) -> Option<Rc<dyn WebProfileBackend>> {
        Some(self)
    }
}

impl WebProfileBackend for Sandbox {
    fn is_active(&self) -> bool {
        true
    }
    fn create_page(&self) -> Option<Rc<dyn WebPage>> {
        self.handlers.borrow_mut().clear();
        self.texture.take();
        Some(Rc::new(self.clone()))
    }
    fn create_direct_page(&self) -> Option<DirectPage> {
        None
    }
    fn clear_cache(&self) {}
    fn clear_cookies(&self) {}
    fn set_cookie_watch(&self, _: Option<CookieWatch>) {}
}

impl WebPage for Sandbox {
    fn bind(&self, events: WebEvents) {
        self.page.replace(Some(events));
    }
    fn request(&self, request: WebRequest) -> bool {
        self.handlers.borrow_mut().push(request);
        true
    }
    fn send(&self, command: WebCommand) -> bool {
        if let WebCommand::LoadHtml(html) = command {
            self.html.replace(html);
        }
        true
    }
    fn target_texture(&self) -> Option<ImageUrl> {
        self.texture.borrow().clone()
    }
    fn default_font_size(&self) -> u32 {
        16
    }
    fn extra_feature_value(&self, _: &str) -> String {
        String::new()
    }
    fn is_extra_feature_enabled(&self, _: &str) -> bool {
        false
    }
    fn history(&self) -> History {
        History {
            items: vec![],
            current: None,
        }
    }
    fn url(&self) -> String {
        "gallery://local".into()
    }
    fn user_agent(&self) -> String {
        "Gallery".into()
    }
    fn title(&self) -> String {
        "Local".into()
    }
    fn selected_text(&self) -> String {
        String::new()
    }
    fn load_progress_percentage(&self) -> f32 {
        1.
    }
    fn can_go_forward(&self) -> bool {
        false
    }
    fn can_go_back(&self) -> bool {
        false
    }
    fn scroll_position(&self) -> [f32; 2] {
        [0.; 2]
    }
    fn scroll_size(&self) -> [f32; 2] {
        [0.; 2]
    }
    fn content_size(&self) -> [f32; 2] {
        [0.; 2]
    }
    fn scale_factor(&self) -> f32 {
        1.
    }
    fn page_zoom_factor(&self) -> f32 {
        1.
    }
    fn text_zoom_factor(&self) -> f32 {
        1.
    }
    fn screenshot(&self, _: [i32; 4], _: f32) -> Option<ImageView> {
        None
    }
    fn favicon(&self) -> Option<ImageView> {
        None
    }
}

#[cfg(target_os = "macos")]
impl Sandbox {
    pub fn webkit(&self, cx: &Context, status: State<String>) -> impl Fn() + 'static {
        use std::io::{Read, Write};
        use std::process::{Child, Command, Stdio};

        // Render the 650 × 84 point page at twice its size, like the gallery artwork.
        const WIDTH: u32 = 1300;
        const HEIGHT: u32 = 168;
        struct Browser(Child);
        impl Drop for Browser {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }

        let session = cx.memo((), |_| RefCell::new(None::<Browser>));
        let clicks = cx.state(|| 0u32);
        let next = cx.state(|| 0u32);
        // Drain rapid clicks in order. A task waiting for unsolicited frames blocks Harness::settle.
        let request = clicks.get().min(next.get());
        let host = self.clone();
        cx.task(request, move || async move {
            if request == 0 {
                status.set("WebKit 시작 중".into());
                if let Some(page) = host.page.borrow().as_ref() {
                    page.emit(WebEvent::PageLoadStarted(host.url()));
                }
            }
            let browser = session.take();
            let html = host.html.take();
            let reply = riteui::background(move || -> std::io::Result<_> {
                let mut browser = match browser {
                    None => Browser(
                        Command::new("/usr/bin/swift")
                            .args(["-e", include_str!("webkit.swift")])
                            .arg(html)
                            .args([WIDTH.to_string(), HEIGHT.to_string()])
                            .stdin(Stdio::piped())
                            .stdout(Stdio::piped())
                            .spawn()?,
                    ),
                    Some(mut browser) => {
                        browser.0.stdin.as_mut().unwrap().write_all(&[1])?;
                        browser
                    }
                };
                // One big-endian JS counter followed by the RGBA snapshot.
                let mut frame = vec![0; 4 + (WIDTH * HEIGHT * 4) as usize];
                browser.0.stdout.as_mut().unwrap().read_exact(&mut frame)?;
                Ok((browser, frame))
            })
            .await;
            let Ok((browser, frame)) = reply else {
                status.set("WebKit 연결 실패 · Swift를 확인하고 초기화하세요".into());
                host.web_event("crash");
                return;
            };
            session.replace(Some(browser));
            let count = u32::from_be_bytes(frame[..4].try_into().unwrap());
            host.texture
                .replace(ImageUrl::from_pixels(WIDTH, HEIGHT, &frame[4..], true));
            if let Some(page) = host.page.borrow().as_ref() {
                page.emit(WebEvent::FrameRendered);
                page.request_frame();
                if count == 0 {
                    page.emit(WebEvent::PageLoadFinished(host.url()));
                }
            }
            if count == 0 {
                status.set("WebKit 준비 완료".into());
            } else {
                let message = format!("WebKit · {count}회 클릭");
                status.set(message.clone());
                for req in host.handlers.borrow().iter() {
                    if let WebRequest::AddMessageHandler(name, f) = req
                        && name == "gallery"
                    {
                        f(message.clone());
                    }
                }
            }
            next.set(count + 1);
        });
        move || clicks.update(|n| *n += 1)
    }
}
