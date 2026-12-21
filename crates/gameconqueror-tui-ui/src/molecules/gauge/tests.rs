use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

use super::*;

fn line(buf: &Buffer) -> String {
    (0..buf.area.width).map(|x| buf[(x, 0)].symbol()).collect()
}

#[test]
fn the_label_says_how_far_it_got() {
    let area = Rect::new(0, 0, 30, 1);
    let mut buf = Buffer::empty(area);
    gauge(Block::default(), 1, 4, "bytes", &Theme::default()).render(area, &mut buf);
    assert!(line(&buf).contains("1/4 bytes (25%)"), "{}", line(&buf));
}

#[test]
fn nothing_measured_yet_is_zero_percent() {
    let area = Rect::new(0, 0, 30, 1);
    let mut buf = Buffer::empty(area);
    gauge(Block::default(), 0, 0, "bytes", &Theme::default()).render(area, &mut buf);
    assert!(line(&buf).contains("0/0 bytes (0%)"));
}
