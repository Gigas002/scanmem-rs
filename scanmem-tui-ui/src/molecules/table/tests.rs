use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::widgets::{Cell, Widget};

use super::*;

#[test]
fn the_header_is_bold_and_the_rows_follow() {
    let area = Rect::new(0, 0, 10, 2);
    let mut buf = Buffer::empty(area);
    let rows = [Row::new([Cell::new("1"), Cell::new("a")])];
    table(
        ["N", "S"],
        rows,
        [Constraint::Length(2), Constraint::Min(0)],
        Block::default(),
    )
    .render(area, &mut buf);
    assert_eq!(buf[(0, 0)].symbol(), "N");
    assert!(buf[(0, 0)].style().add_modifier.contains(Modifier::BOLD));
    assert_eq!(buf[(0, 1)].symbol(), "1");
    assert_eq!(buf[(3, 1)].symbol(), "a");
}
