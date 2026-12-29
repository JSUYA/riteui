use super::*;
use riteui::{FlexDirection, FlexWrap};

pub const COLORS: [u32; 6] = [0x6e51e7, 0x18a68a, 0xef8256, 0x518eef, 0xd468ae, 0xf0af42];

pub(super) fn tile(i: usize, w: i32, h: i32) -> Text {
    title(i + 1, 18)
        .width(w)
        .height(h)
        .text_align(TextAlign::Center)
        .color(Color::hex(WHITE))
        .background(Color::hex(COLORS[i % COLORS.len()]))
        .corner_radius(12)
}

fn settings(align: State<usize>, gap: State<bool>, log: EventLog) -> Row {
    Row::new()
        .spacing(10)
        .child(button("align", "정렬 변경", move || {
            align.set((align.get() + 1) % 3);
            log.record("on_click", ["Start", "Center", "End"][align.get()]);
        }))
        .child(button("gap", "간격 변경", move || {
            gap.set(!gap.get());
            log.record("on_click", if gap.get() { 24 } else { 6 });
        }))
}

pub fn row(cx: &Context, log: EventLog) -> impl View {
    let align = cx.state(|| 0);
    let gap = cx.state(|| false);
    let mut row = Row::new()
        .height(136)
        .spacing(if gap.get() { 24 } else { 6 })
        .align([Align::Start, Align::Center, Align::End][align.get()])
        .id("row");
    for i in 0..3 {
        row = row.child(tile(i, 70, 56 + i as i32 * 40));
    }
    Column::new()
        .align(Align::Center)
        .spacing(26)
        .child(row)
        .child(settings(align, gap, log))
}

pub fn column(cx: &Context, log: EventLog) -> impl View {
    let align = cx.state(|| 0);
    let gap = cx.state(|| false);
    let mut column = Column::new()
        .width(260)
        .spacing(if gap.get() { 24 } else { 6 })
        .align([Align::Start, Align::Center, Align::End][align.get()])
        .id("column");
    for i in 0..3 {
        column = column.child(tile(i, 132 + i as i32 * 64, 40));
    }
    Column::new()
        .align(Align::Center)
        .spacing(20)
        .child(column)
        .child(settings(align, gap, log))
}

pub fn grid(cx: &Context, log: EventLog) -> impl View {
    let columns = cx.state(|| 4_usize);
    let picked = cx.state(|| 0);
    let n = columns.get();
    let mut grid = Grid::new()
        .columns(vec![Fill; n])
        .rows([px(54); 3])
        .spacing(8)
        .width(Fill)
        .height(178)
        .id("grid");
    for i in 0..n * 3 - 1 {
        let cell = Button::new((i + 1).to_string())
            .width(Fill)
            .height(Fill)
            .style(button_style(COLORS[i % 6], 12.))
            .corner_radius(12)
            .padding(0)
            .id(format!("cell-{i}"))
            .accessible_label(format!("셀 {}", i + 1))
            .accessible_state(riteui::AccessibleState::Selected, picked.get() == i)
            .border(
                3,
                Color::hex(if picked.get() == i {
                    INK
                } else {
                    COLORS[i % 6]
                }),
            )
            .on_click(move || {
                picked.set(i);
                log.record("on_click", i + 1);
            });
        grid = grid.child(if i == 0 {
            cell.cell(0, 0..2)
        } else {
            cell.cell(((i + 1) / n) as u32, ((i + 1) % n) as u32)
        });
    }
    Column::new()
        .width(Fill)
        .align(Align::Center)
        .spacing(18)
        .child(grid)
        .child(button("columns", "열 수 바꾸기", move || {
            columns.set(if n == 4 { 3 } else { 4 });
            picked.set(0);
            log.record("columns", columns.get());
        }))
}

pub fn flex(cx: &Context, log: EventLog) -> impl View {
    let wide = cx.state(|| true);
    let mut flex = Flex::new()
        .direction(FlexDirection::Row)
        .wrap(FlexWrap::Wrap)
        .width(if wide.get() { 280 } else { 218 })
        .height(172)
        .id("flex");
    for i in 0..8 {
        flex = flex.child(tile(i, 60, 34).margin(4));
    }
    Column::new()
        .align(Align::Center)
        .spacing(12)
        .child(flex)
        .child(button("wrap", "너비 바꾸기", move || {
            wide.set(!wide.get());
            log.record("width", if wide.get() { 280 } else { 218 });
        }))
}

pub fn stack(cx: &Context, log: EventLog) -> impl View {
    let front = cx.state(|| 2);
    let mut layers = ZStack::new().width(272).height(196).id("stack");
    for (i, &color) in COLORS.iter().take(3).enumerate() {
        layers = layers.child(
            Button::new((i + 1).to_string())
                .width(148)
                .height(104)
                .style(button_style(color, 12.))
                .at((i as i32 * 60, i as i32 * 44))
                .z_index(if front.get() == i { 3 } else { 0 })
                .id(format!("layer-{i}"))
                .accessible_label(format!("레이어 {}", i + 1))
                .on_click(move || {
                    front.set(i);
                    log.record("on_click", i + 1);
                })
                .scale(if front.get() == i { 1.0 } else { 0.9 })
                .animate(0.18),
        );
    }
    layers
}

pub fn place(cx: &Context, log: EventLog) -> impl View {
    let right = cx.state(|| false);
    let rect = if right.get() {
        (152, 46, 100, 100)
    } else {
        (16, 16, 64, 64)
    };
    ui!(Column {
        align: Align::Center,
        spacing: 15,
        children: [
            ZStack {
                width: 270,
                height: 162,
                background: Color::hex(WHITE),
                corner_radius: 16,
                child: Place {
                    child: Text {
                        text: "R",
                        font_size: 28,
                        color: Color::hex(WHITE),
                        background: Color::hex(PRIMARY),
                        text_align: TextAlign::Center,
                        vertical_text_align: TextAlign::Center,
                        corner_radius: 24,
                        width: Fill,
                        height: Fill,
                    },
                    id: "badge",
                    at: rect
                }
            },
            button("move", "위치 바꾸기", move || {
                right.set(!right.get());
                log.record("on_click", if right.get() { "right" } else { "left" });
            })
        ]
    })
}
