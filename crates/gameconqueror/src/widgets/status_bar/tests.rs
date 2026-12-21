use super::*;
use crate::screens::scanner::{Msg, update};
use crate::testing::text;

#[test]
fn detached_it_names_the_focus_and_the_hints() {
    let props = props(&ScannerScreen::default());
    assert_eq!(props.tone, Tone::Detached);
    assert!(
        props
            .text
            .starts_with("[Process Picker] not attached · Ctrl+arrows")
    );
}

#[test]
fn an_error_takes_the_error_tone_and_follows_the_hints() {
    let mut screen = ScannerScreen::default();
    update(&mut screen, Msg::RunScan);
    let props = props(&screen);
    assert_eq!(props.tone, Tone::Error);
    assert!(
        props.text.ends_with("— this match type requires a value"),
        "{}",
        props.text
    );
}

#[test]
fn each_tone_has_its_style() {
    let theme = Theme::default();
    let area = Rect::new(0, 0, 10, 1);
    for (tone, style) in [
        (Tone::Detached, theme.status_bar),
        (Tone::Attached, theme.status_bar_attached),
        (Tone::Error, theme.status_bar_error),
    ] {
        let mut buf = Buffer::empty(area);
        let props = Props {
            text: "x".to_owned(),
            tone,
        };
        render(&props, &theme, area, &mut buf);
        assert_eq!(buf[(5, 0)].style().bg, style.bg);
        assert_eq!(text(&buf).trim(), "x");
    }
}
