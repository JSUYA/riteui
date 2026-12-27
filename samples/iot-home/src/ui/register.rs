use super::*;

#[derive(PartialEq)]
pub(super) struct Register {
    pub room: Room,
}

impl Component for Register {
    fn view(&self, cx: &Context) -> impl View {
        let panel = cx.environment::<Panel>();
        let kind = cx.state(|| Kind::Lamp);
        let room = cx.state(|| self.room);
        let room_slot = |i: usize| (198 * (i % 2) as i32, 64 * (i / 2) as i32, 186, 52);
        let selected_room = Room::ALL.iter().position(|&r| r == room.get()).unwrap();
        let name = cx.state(String::new);
        let error = cx.state(String::new);
        let submit = move || {
            let api = panel.services.read();
            match api
                .home
                .register(&panel.data.read(), kind.get(), room.get(), &name.get())
            {
                Ok((home, id)) => {
                    panel.data.set(home);
                    panel.path.update(|p| {
                        p.pop();
                        p.push(Page::Detail(id, Period::Today));
                    });
                }
                Err(e) => error.set(e),
            }
        };
        ui!(Row {
            width: Fill,
            height: 612,
            spacing: 20,
            children: [
                Column {
                    width: 756,
                    height: 612,
                    padding: 28,
                    background: GLASS,
                    border: (1, EDGE),
                    corner_radius: 26,
                    spacing: 20,
                    children: [
                        bold("어떤 기기를 등록할까요?", 27),
                        label("등록할 기기 유형을 선택하세요.", 17, DIM),
                        Grid {
                            columns: [px(166); 4],
                            rows: [px(204); 2],
                            spacing: 12,
                            children: [for (i, item) in Kind::ALL.into_iter().enumerate() {
                                let selected = item == kind.get();
                                Column {
                                    width: 166,
                                    height: 204,
                                    padding: (18, 6),
                                    align: Align::Center,
                                    spacing: 14,
                                    corner_radius: 20,
                                    background: if selected { EDGE } else { CHIP },
                                    border: (2, if selected { color(ACCENT) } else { EDGE }),
                                    animate: 0.12,
                                    id: format!("kind-{i}"),
                                    accessible_role: Role::Button,
                                    accessible_label: item.name(),
                                    accessible_state: (AccessibleState::Selected, selected),
                                    focusable: true,
                                    feedback: 0.95,
                                    on_click: move || kind.set(item),
                                    children: [product(item, 124), bold(item.name(), 18)],
                                }
                            }]
                        },
                    ]
                },
                Column {
                    width: 440,
                    height: 612,
                    padding: 28,
                    background: GLASS,
                    border: (1, EDGE),
                    corner_radius: 26,
                    spacing: 16,
                    children: [
                        bold("기기 정보", 26),
                        label(kind.get().name(), 18, ACCENT).id("kind"),
                        Row {
                            width: Fill,
                            align: Align::Center,
                            children: [
                                bold("이름", 17),
                                spacer(),
                                action(
                                    "suggest",
                                    "이름 추천",
                                    "spark",
                                    CHIP,
                                    ACCENT,
                                    move || {
                                        let data = panel.data.read();
                                        let base = kind.get().name();
                                        let mut n = 1;
                                        while data
                                            .devices
                                            .iter()
                                            .any(|d| d.name == format!("{base} {n}"))
                                        {
                                            n += 1;
                                        }
                                        name.set(format!("{base} {n}"));
                                        error.set(String::new());
                                    }
                                )
                            ]
                        },
                        TextField {
                            field_feedback: 14,
                            id: "device-name",
                            value: name,
                            placeholder: "기기 이름 (최대 10자)",
                            accessible_label: "기기 이름",
                            font_size: 18,
                            color: color(TEXT),
                            vertical_text_align: TextAlign::Center,
                            placeholder_color: color(DIM),
                            width: Fill,
                            height: 58,
                            background: CHIP,
                            padding: (0, 16),
                            max_length: 10,
                            on_change: move |_| error.set(String::new())
                        },
                        bold("공간", 17).margin((12, 0, 0, 0)),
                        ZStack {
                            width: 384,
                            height: 116,
                            children: [
                                indicator(room_slot(selected_room), 22, EDGE)
                                    .border(2, color(ACCENT)),
                                for (i, r) in Room::ALL.into_iter().enumerate() {
                                    let selected = r == room.get();
                                    action(
                                        format!("pair-room-{i}"),
                                        r.name(),
                                        if selected { "check" } else { "unselected" },
                                        CHIP,
                                        if selected { ACCENT } else { TEXT },
                                        move || room.set(r),
                                    )
                                    .at(room_slot(i))
                                    .accessible_state(AccessibleState::Selected, selected)
                                }
                            ]
                        },
                        label(error.get(), 16, ALERT).id("form-error").height(26),
                        spacer(),
                        action("submit", "등록하기", "plus", color(ACCENT), NIGHT, submit)
                            .height(56)
                            .width(Fill)
                            .padding((0, 137)),
                    ]
                },
            ]
        })
    }
}
