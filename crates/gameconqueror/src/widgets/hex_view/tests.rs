use super::*;
use crate::testing::lines;

#[test]
fn the_cursor_byte_is_highlighted_in_both_columns_and_shows_the_edit() {
    let buffer: Vec<u8> = (0x41..0x41 + 32).collect();
    let props = Props {
        buffer: &buffer,
        base: 0x1000,
        cursor: 17,
        edit_input: "f",
        title: "T".to_owned(),
        focused: true,
    };
    let area = Rect::new(0, 0, 80, 6);
    let mut buf = Buffer::empty(area);
    let theme = Theme::default();
    render(&props, &theme, area, &mut buf);
    let lines = lines(&buf);
    assert!(
        lines[2].contains("0x00001000") && lines[2].contains("41 42"),
        "{lines:?}"
    );
    assert!(
        lines[3].contains("0x00001010") && lines[3].contains("51 f "),
        "{lines:?}"
    );
    assert!(lines[3].contains("QRSTU"));
}

#[test]
fn an_empty_buffer_draws_just_the_frame() {
    let props = Props {
        buffer: &[],
        base: 0,
        cursor: 0,
        edit_input: "",
        title: "T".to_owned(),
        focused: false,
    };
    let area = Rect::new(0, 0, 80, 4);
    let mut buf = Buffer::empty(area);
    render(&props, &Theme::default(), area, &mut buf);
    assert!(lines(&buf)[1].contains("Offset"));
}

#[test]
fn the_title_says_how_to_open_it_until_it_is() {
    let screen = ScannerScreen::default();
    assert_eq!(
        props(&screen, true).title,
        "Hex View — h: open at the selected match/cheat"
    );
}
