use super::*;

#[test]
fn monochrome_keeps_no_color_but_keeps_every_style_distinct_from_plain() {
    let theme = Theme::default().monochrome();
    for style in [
        theme.status_bar_attached,
        theme.status_bar_error,
        theme.scan_progress,
        theme.selection,
        theme.match_changed,
        theme.frozen,
        theme.focused_border,
    ] {
        assert_eq!((style.fg, style.bg), (None, None));
        assert_ne!(style, Style::default());
    }
    assert_eq!(theme.status_bar, Style::default());
}

#[test]
fn only_a_focused_border_is_styled() {
    let theme = Theme::default();
    assert_eq!(theme.border(true), theme.focused_border);
    assert_eq!(theme.border(false), Style::default());
}
