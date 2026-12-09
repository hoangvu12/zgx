use zgx::{
    compose::prelude::*,
    widgets::{EditorHandle, Ui},
};

const WORDS: &str = "words that wrap onto more rows as they are typed into a narrow area ";

fn area() -> (Ui, EditorHandle) {
    let mut ui = Ui::new(600., 800.);
    let value = ui.signal(String::from("one line"));
    let view = ui.mount(
        column().size(600., 800.).child(
            text_area("Note", value)
                .id("note")
                .w(300.)
                .text_size(14.)
                .line_height(20.)
                .text_wrap(true)
                .fit_text_height(),
        ),
    );
    let editor = ui.editor(view.find("note").unwrap()).unwrap();
    frames(&mut ui);
    (ui, editor)
}

fn frames(ui: &mut Ui) {
    for _ in 0..3 {
        ui.prepare_frame();
        ui.scene.borrow_mut().flush();
    }
}

fn height(ui: &Ui, editor: &EditorHandle) -> f32 {
    ui.scene.borrow().bounds(editor.node).height
}

fn text_height(editor: &EditorHandle) -> f32 {
    let len = editor.editor.borrow().text().len();
    editor.text_area(0..len).unwrap().height
}

#[test]
fn a_fitted_text_area_is_as_tall_as_its_text_and_its_padding() {
    let (ui, editor) = area();
    assert_eq!(text_height(&editor), 20.);
    assert_eq!(height(&ui, &editor), 20. + 12.);
}

#[test]
fn a_fitted_text_area_grows_as_its_text_wraps_and_never_scrolls() {
    let (mut ui, editor) = area();
    let len = editor.editor.borrow().text().len();
    editor.replace_text(len..len, &WORDS.repeat(4));
    frames(&mut ui);
    let rows = text_height(&editor);
    assert!(rows >= 80., "{rows}");
    assert_eq!(height(&ui, &editor), rows + 12.);
    assert_eq!(editor.scroll_offset(), (0., 0.));
    let len = editor.editor.borrow().text().len();
    editor.replace_text(0..len, "short");
    frames(&mut ui);
    assert_eq!(height(&ui, &editor), 20. + 12.);
}
