use super::*;
use riteui::{InputFilter, Markdown, StyledText, TextReveal, TransitionEasing};

pub fn text(cx: &Context, log: EventLog) -> impl View {
    let ctrl = cx.controller::<Text>();
    Column::new()
        .align(Align::Center)
        .spacing(20)
        .child(
            title("Hello, RiteUI", 34)
                .id("headline")
                .reveal(TextReveal::default())
                .reveal_progress(1.)
                .controller(ctrl)
                .async_rendering(true)
                .on_render(move |size| {
                    log.record(
                        "on_render",
                        format!("{:.0} × {:.0}", size.width, size.height),
                    )
                }),
        )
        .child(
            Text::styled(StyledText::from_markup(
                "일반 · <b>굵게</b> · <a href='gallery'>링크</a>",
            ))
            .id("rich")
            .font_size(18)
            .color(Color::hex(INK))
            .link_color(Color::hex(PRIMARY))
            .on_link(move |href| log.record("on_link", href)),
        )
        .child(button("reveal", "다시 표시", move || {
            ctrl.reveal(0., Duration::ZERO, TransitionEasing::Linear);
            ctrl.reveal(1., Duration::from_millis(900), TransitionEasing::EaseOut);
            log.record("on_click", "reveal");
        }))
}

fn filter() -> InputFilter {
    let mut filter = InputFilter::default();
    filter.set_deny_pattern("#");
    filter
}

// The r2 engine reconciles the binding after each event, before it delivers on_change.
fn sync_edit(value: State<String>, text: Option<String>) {
    if let Some(text) = text
        && *value.read() != text
    {
        value.set(text);
    }
}

fn edit_button(id: &str, text: &str, click: impl Fn() + 'static) -> Button {
    // Moving focus to the button would dismiss the Tizen keyboard mid-edit.
    button(id, text, click).focus_on_touch(false)
}

pub fn field(cx: &Context, log: EventLog) -> impl View {
    let input = cx.state(|| "Hello RiteUI".to_owned());
    let control = cx.controller::<TextField>();
    let sync = move || sync_edit(input, control.read(|field| field.text()));
    Column::new()
        .width(Fill)
        .spacing(14)
        .align(Align::Center)
        .child(
            TextField::new(input)
                .controller(control)
                .id("field")
                .accessible_label("이름")
                .initial_style(StyledText::from_markup("Hello <a href='rite'>RiteUI</a>"))
                .vertical_text_align(TextAlign::Center)
                .width(Fill)
                .height(56)
                .padding((0, 16))
                .font_size(18)
                .placeholder("이름 입력")
                .color(Color::hex(INK))
                .background(Color::hex(WHITE))
                .corner_radius(12)
                .border(1, Color::hex(0xa8aec0))
                .filter(filter())
                .max_length(24)
                .on_change(move |v| log.record("on_change", v))
                .on_cursor_change(move |v| {
                    sync();
                    log.record("on_cursor_change", v)
                })
                .on_selection_change(move |v| {
                    sync();
                    log.record("on_selection_change", format!("{v:?}"))
                })
                .on_typing_style_change(move |v| {
                    log.record("on_typing_style_change", format!("{v:?}"))
                })
                .on_max_length(move || log.record("on_max_length", 24))
                .on_reject(move |v| log.record("on_reject", format!("{v:?}")))
                .on_link(move |v| log.record("on_link", v))
                .on_focus_change(move |v| log.record("on_focus_change", v)),
        )
        .child(label(format!("{} / 24", input.read().chars().count()), 14, MUTED).id("length"))
        .child(
            Row::new()
                .spacing(10)
                .child(edit_button("select-all", "전체 선택", move || {
                    control.focus();
                    control.select_all()
                }))
                .child(edit_button("erase", "지우기", move || {
                    input.set(String::new());
                    control.focus();
                    log.record("on_click", "clear");
                })),
        )
}

pub fn editor(cx: &Context, log: EventLog) -> impl View {
    let value = cx.state(|| "RiteUI 메모\n여러 줄을 편집해 보세요.".to_owned());
    let control = cx.controller::<TextEditor>();
    let sync = move || sync_edit(value, control.read(|field| field.text()));
    Column::new()
        .width(Fill)
        .spacing(16)
        .align(Align::Center)
        .child(
            TextEditor::new(value)
                .id("editor")
                .controller(control)
                .accessible_label("메모")
                .initial_style(StyledText::from_markup(
                    "<a href='note'>RiteUI</a> <b>메모</b>\n여러 줄을 편집해 보세요.",
                ))
                .width(Fill)
                .height(142)
                .padding(14)
                .font_size(17)
                .filter(filter())
                .max_length(120)
                .background(Color::hex(WHITE))
                .border(1, Color::hex(0xa8aec0))
                .corner_radius(12)
                .color(Color::hex(INK))
                .placeholder("메모 입력")
                .on_change(move |v| log.record("on_change", v))
                .on_cursor_change(move |v| {
                    sync();
                    log.record("on_cursor_change", v)
                })
                .on_selection_change(move |v| {
                    sync();
                    log.record("on_selection_change", format!("{v:?}"))
                })
                .on_typing_style_change(move |v| {
                    log.record("on_typing_style_change", format!("{v:?}"))
                })
                .on_max_length(move || log.record("on_max_length", 120))
                .on_reject(move |v| log.record("on_reject", format!("{v:?}")))
                .on_link(move |v| log.record("on_link", v)),
        )
        .child(
            Row::new()
                .spacing(10)
                .child(edit_button("select-all", "전체 선택", move || {
                    control.focus();
                    control.select_all()
                }))
                .child(edit_button("clear-selection", "선택 해제", move || {
                    control.focus();
                    control.clear_selection()
                })),
        )
}

pub fn markdown(cx: &Context, log: EventLog) -> impl View {
    let source = cx
        .state(|| "## RiteUI\n\n**Markdown** 미리보기\n\n- 글머리 기호\n- `ui!()` 코드".to_owned());
    let edit = cx.state(|| false);
    let mut box_ = Column::new().width(Fill).align(Align::Center).spacing(12);
    if edit.get() {
        box_ = box_.child(
            TextEditor::new(source)
                .width(Fill)
                .height(194)
                .font_size(16)
                .padding(12)
                .background(Color::hex(WHITE))
                .color(Color::hex(INK))
                .id("md-input")
                .accessible_label("마크다운 원문")
                .on_change(move |v| log.record("on_change", v)),
        );
    } else {
        box_ = box_.child(
            ScrollView::new(Markdown::new(source.get()).id("markdown").width(Fill))
                .width(Fill)
                .height(194)
                .background(Color::hex(WHITE))
                .padding(12)
                .corner_radius(12),
        );
    }
    box_.child(button(
        "md-toggle",
        if edit.get() {
            "미리보기"
        } else {
            "원문 편집"
        },
        move || {
            edit.set(!edit.get());
            log.record("on_click", if edit.get() { "edit" } else { "preview" });
        },
    ))
}
