use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

use super::*;

#[test]
fn a_focused_panel_has_the_focused_border() {
    let theme = Theme::default();
    let area = Rect::new(0, 0, 12, 3);
    let mut buf = Buffer::empty(area);
    block("Title", true, &theme).render(area, &mut buf);
    assert_eq!(buf[(0, 0)].symbol(), "┌");
    assert_eq!(buf[(0, 0)].style().fg, theme.focused_border.fg);
    assert_eq!(buf[(1, 0)].symbol(), "T");

    let mut buf = Buffer::empty(area);
    block("Title", false, &theme).render(area, &mut buf);
    assert_eq!(buf[(0, 0)].style().fg, Some(ratatui::style::Color::Reset));
}
