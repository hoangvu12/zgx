use std::{cell::RefCell, rc::Rc};
use zgx::{
    compose::prelude::*,
    scene::Rect,
    widgets::{EditorHandle, LineSpans, Ui},
};

const PARAGRAPH: &str = "A paragraph long enough to wrap onto a few rows in a narrow text area, \
                         so its geometry has to follow the rows it is drawn on.";

fn plain(_: &str, state: u32) -> (LineSpans, u32) {
    (Vec::new(), state)
}

type Seen = Rc<RefCell<Vec<(Vec<Rect>, Option<Rect>)>>>;

fn drawn_area() -> (Ui, EditorHandle, Seen) {
    let mut ui = Ui::new(600., 400.);
    let value = ui.signal(PARAGRAPH.to_string());
    let seen: Seen = Rc::default();
    let told = seen.clone();
    let view = ui.mount(
        column().size(600., 400.).child(
            text_area("Note", value)
                .id("note")
                .w(300.)
                .h(300.)
                .text_size(14.)
                .line_height(20.)
                .text_wrap(true)
                .span_highlighter(plain)
                .on_mount(move |node| {
                    let editor = node.editor().unwrap();
                    let measured = editor.clone();
                    let told = told.clone();
                    editor.on_drawn(move || {
                        let all = 0..PARAGRAPH.len();
                        told.borrow_mut()
                            .push((measured.range_boxes(all.clone()), measured.text_area(all)));
                    });
                }),
        ),
    );
    ui.prepare_frame();
    let editor = ui.editor(view.find("note").unwrap()).unwrap();
    (ui, editor, seen)
}

#[test]
fn a_wrapped_line_measured_as_it_is_drawn_has_a_box_per_row() {
    let (_ui, _editor, seen) = drawn_area();
    let seen = seen.borrow();
    let (boxes, area) = seen.first().expect("told it was drawn");
    assert!((2..=6).contains(&boxes.len()), "rows: {boxes:?}");
    let area = area.expect("an area");
    assert!(area.width > 150., "area: {area:?}");
    assert!(
        (area.height - 20. * boxes.len() as f32).abs() < 0.5,
        "area: {area:?}"
    );
}

#[test]
fn geometry_asked_while_the_scene_is_read_is_the_last_layouts() {
    let (ui, editor, _) = drawn_area();
    let laid_out = editor.range_boxes(0..PARAGRAPH.len());
    let reading = ui.scene.borrow();
    assert_eq!(editor.range_boxes(0..PARAGRAPH.len()), laid_out);
    assert!(editor.text_area(0..PARAGRAPH.len()).is_some());
    drop(reading);
}
