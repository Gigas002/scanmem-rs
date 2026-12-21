use super::*;

#[test]
fn a_dialog_covers_what_was_below_it() {
    let area = Rect::new(0, 0, 12, 4);
    let mut buf = Buffer::with_lines(["xxxxxxxxxxxx"; 4]);
    Dialog {
        title: "T",
        text: "one two three".to_owned(),
        style: Style::default(),
        wrap: true,
    }
    .render(area, &mut buf);
    assert_eq!(buf[(1, 0)].symbol(), "T");
    assert_eq!(buf[(1, 1)].symbol(), "o");
    assert_eq!(buf[(1, 2)].symbol(), "t");
    assert_eq!(buf[(10, 2)].symbol(), " ");
}
