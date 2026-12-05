use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::Widget;

use super::*;

#[test]
fn the_style_fills_the_whole_bar() {
    let area = Rect::new(0, 0, 8, 1);
    let mut buf = Buffer::empty(area);
    status_bar("ok".to_owned(), Style::default().bg(Color::Red)).render(area, &mut buf);
    assert_eq!(buf[(0, 0)].symbol(), "o");
    assert_eq!(buf[(7, 0)].style().bg, Some(Color::Red));
}
