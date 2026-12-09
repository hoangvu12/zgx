use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use zgx::{
    compose::prelude::*,
    widgets::{EditorHandle, LineInset, SpanStyle, Ui},
};

const LINES: usize = 40;

struct Model {
    headings: RefCell<Vec<bool>>,
    asked: RefCell<Vec<(usize, String)>>,
    hidden: Cell<Option<usize>>,
}

fn text() -> String {
    (0..LINES)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn line_start(text: &str, line: usize) -> usize {
    text.split('\n').take(line).map(|l| l.len() + 1).sum()
}

fn styled() -> (Ui, EditorHandle, Rc<Model>) {
    styled_in(1900.)
}

fn styled_in(height: f32) -> (Ui, EditorHandle, Rc<Model>) {
    let mut ui = Ui::new(600., 2000.);
    let model = Rc::new(Model {
        headings: RefCell::new(vec![false; LINES]),
        asked: RefCell::default(),
        hidden: Cell::new(None),
    });
    let (styles, room) = (model.clone(), model.clone());
    let value = ui.signal(text());
    let view = ui.mount(
        text_area("Doc", value)
            .size(400., height)
            .text_size(14.)
            .line_height(20.)
            .text_wrap(true)
            .line_styler(move |i, line| {
                styles.asked.borrow_mut().push((i, line.to_string()));
                match styles.headings.borrow().get(i) {
                    Some(true) => vec![(
                        0..line.len(),
                        SpanStyle::default().size(28.).line_height(36.).weight(700),
                    )],
                    _ => Vec::new(),
                }
            })
            .line_insets(move |i, _, _| match i {
                _ if room.hidden.get() == Some(i) => LineInset::hidden(),
                _ => LineInset::default(),
            }),
    );
    ui.prepare_frame();
    ui.scene.borrow_mut().flush();
    let editor = ui.editor(view.node()).unwrap();
    (ui, editor, model)
}

fn frame(ui: &mut Ui) {
    ui.prepare_frame();
    ui.scene.borrow_mut().flush();
}

fn row_height(editor: &EditorHandle, line: usize) -> f32 {
    let text = text();
    let start = line_start(&text, line);
    editor.range_boxes(start..start + 4)[0].height
}

#[test]
fn the_styler_is_asked_for_each_line_by_its_index() {
    let (_ui, _editor, model) = styled();
    let asked = model.asked.borrow();
    assert!(asked.len() >= LINES, "asked {asked:?}");
    for (i, line) in asked.iter() {
        assert_eq!(*line, format!("line {i}"));
    }
}

#[test]
fn an_edit_asks_for_the_lines_it_changes_and_keeps_the_rest() {
    let (mut ui, editor, model) = styled();
    model.headings.borrow_mut()[30] = true;
    editor.restyle_lines(30..31);
    frame(&mut ui);
    let heading = row_height(&editor, 30);
    assert!(heading > row_height(&editor, 29) * 1.5);
    model.asked.borrow_mut().clear();
    let at = line_start(&text(), 10) + 4;
    model.headings.borrow_mut().insert(11, false);
    editor.replace_text(at..at, "\n");
    frame(&mut ui);
    let mut asked: Vec<usize> = model.asked.borrow().iter().map(|(i, _)| *i).collect();
    asked.sort();
    assert_eq!(asked, vec![10, 11]);
    let text = editor.editor.borrow().text().to_string();
    let start = line_start(&text, 31);
    assert_eq!(&text[start..start + 7], "line 30");
    assert_eq!(editor.range_boxes(start..start + 4)[0].height, heading);
}

#[test]
fn restyled_lines_show_what_the_model_says_now() {
    let (mut ui, editor, model) = styled();
    let plain = row_height(&editor, 5);
    model.asked.borrow_mut().clear();
    model.headings.borrow_mut()[5] = true;
    editor.restyle_lines(5..6);
    frame(&mut ui);
    let asked: Vec<usize> = model.asked.borrow().iter().map(|(i, _)| *i).collect();
    assert_eq!(asked, vec![5]);
    assert!(row_height(&editor, 5) > plain * 1.5);
    assert_eq!(row_height(&editor, 6), plain);
}

#[test]
fn a_line_restyled_hidden_above_the_view_moves_the_lines_in_view_up() {
    let (mut ui, editor, model) = styled_in(200.);
    editor.set_scroll_offset(400.);
    frame(&mut ui);
    let start = line_start(&text(), 25);
    let before = editor.range_boxes(start..start + 4)[0].y;
    model.hidden.set(Some(5));
    editor.restyle_lines(5..6);
    frame(&mut ui);
    assert_eq!(editor.range_boxes(start..start + 4)[0].y, before - 20.);
}
