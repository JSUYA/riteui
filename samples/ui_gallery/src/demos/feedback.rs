use super::*;
use riteui::DialogDismissPolicy;

pub fn dialog(cx: &Context, log: EventLog) -> impl View {
    let (w, h) = cx.environment::<State<(i32, i32)>>().get();
    let width = (w - 48).min(440);
    let open = cx.state(|| false);
    let color = cx.state(|| PRIMARY);
    let mut view = Column::new()
        .align(Align::Center)
        .spacing(18)
        .child(
            Row::new()
                .width(72)
                .height(72)
                .corner_radius(36)
                .background(Color::hex(color.get())),
        )
        .child(button("open", "색상 선택", move || {
            open.set(true);
            log.record("on_click", "open");
        }));
    if open.get() {
        let mut choices = Row::new().spacing(12);
        for (key, name, rgb) in [("purple", "보라", PRIMARY), ("green", "초록", 0x047762)] {
            choices = choices.child(
                button(key, name, move || {
                    color.set(rgb);
                    open.set(false);
                    log.record("on_click", name);
                })
                .style(button_style(rgb, 12.)),
            );
        }
        view = view.child(
            Dialog::new(choices)
                .header(title("색상 선택", 20))
                .width(width)
                .offset((w - width) / 2, (h - 190) / 2)
                .placement(Align::Center)
                .dismiss_policy(DialogDismissPolicy::BackAndScrim)
                .on_shown(move || log.record("on_shown", "Dialog"))
                .on_dismiss(move || {
                    open.set(false);
                    log.record("on_dismiss", "Dialog");
                }),
        );
    }
    view
}

pub fn alert(cx: &Context, log: EventLog) -> impl View {
    let (w, h) = cx.environment::<State<(i32, i32)>>().get();
    let width = (w - 48).min(440);
    let open = cx.state(|| false);
    let result = cx.state(|| "선택 대기");
    let close = move |choice| {
        result.set(choice);
        open.set(false);
        log.record("action", choice);
    };
    let mut view = Column::new()
        .align(Align::Center)
        .spacing(20)
        .child(title(result.get(), 20).id("answer"))
        .child(button("open", "대화상자 열기", move || {
            open.set(true);
            log.record("on_click", "open");
        }));
    if open.get() {
        view = view.child(
            AlertDialog::new("변경 내용을 저장할까요?")
                .message("선택한 결과를 이벤트 기록에서 확인할 수 있습니다.")
                .width(width)
                .offset((w - width) / 2, (h - 190) / 2)
                .placement(Align::Center)
                .dismiss_policy(DialogDismissPolicy::BackAndScrim)
                .action("취소", move || close("취소"))
                .action("저장", move || close("저장"))
                .on_shown(move || log.record("on_shown", "AlertDialog"))
                .on_dismiss(move || {
                    open.set(false);
                    log.record("on_dismiss", "AlertDialog");
                }),
        );
    }
    view
}

pub fn toast(_: &Context, log: EventLog) -> impl View {
    button("toast", "알림 표시", move || {
        log.record("on_click", "Toast");
        Toast::new("저장했습니다")
            .duration(Duration::from_millis(1500))
            .on_hidden(move || log.record("on_hidden", "Toast"))
            .post();
    })
}
