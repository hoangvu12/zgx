use std::{cell::RefCell, rc::Rc};
use zgx::{
    compose::prelude::*,
    scene::Rect,
    widgets::{EditorHandle, LineInset, Ui},
};

const ROOM: f32 = 120.;

fn text() -> String {
    (0..30)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn area() -> (Ui, EditorHandle, Rc<RefCell<Vec<Option<Rect>>>>) {
    let mut ui = Ui::new(600., 400.);
    let value = ui.signal(text());
    let drawn: Rc<RefCell<Vec<Option<Rect>>>> = Rc::default();
    let told = drawn.clone();
    let view = ui.mount(
        column().size(600., 400.).child(
            text_area("Doc", value)
                .id("doc")
                .w(400.)
                .h(300.)
                .text_size(14.)
                .line_height(20.)
                .text_wrap(true)
                .line_insets(|i, _, _| match i {
                    3 => LineInset::new(0., 0., ROOM),
                    _ => LineInset::default(),
                })
                .on_mount(move |node| {
                    let editor = node.editor().unwrap();
                    let measured = editor.clone();
                    let told = told.clone();
                    editor.on_drawn(move || told.borrow_mut().push(measured.line_rect(3)));
                }),
        ),
    );
    ui.prepare_frame();
    ui.scene.borrow_mut().flush();
    let editor = ui.editor(view.find("doc").unwrap()).unwrap();
    (ui, editor, drawn)
}

#[test]
fn a_lines_rect_holds_its_room_between_it_and_the_next_line() {
    let (_ui, editor, _) = area();
    let room = editor.line_rect(3).unwrap();
    let line = editor.range_boxes(21..27)[0];
    let next = editor.range_boxes(28..34)[0];
    assert_eq!(room.y, line.y);
    assert_eq!(room.height, line.height + ROOM);
    assert_eq!(room.y + room.height, next.y);
    assert!(room.width >= 300., "{room:?}");
    assert_eq!(editor.line_rect(30), None);
}

#[test]
fn a_lines_rect_follows_a_scroll_and_is_told_as_it_moves() {
    let (ui, editor, drawn) = area();
    let before = editor.line_rect(3).unwrap();
    drawn.borrow_mut().clear();
    editor.set_scroll_offset(50.);
    ui.prepare_frame();
    ui.scene.borrow_mut().flush();
    let after = editor.line_rect(3).unwrap();
    assert_eq!(after.y, before.y - 50.);
    assert_eq!(drawn.borrow().last().copied().flatten(), Some(after));
}
