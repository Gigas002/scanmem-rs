use super::*;

#[test]
fn match_view_scrolls_like_a_table_state() {
    // Selection within the window: unchanged.
    assert_eq!(scroll_offset(10, 12, 5, 100), 10);
    // Moving below the window scrolls by just enough.
    assert_eq!(scroll_offset(10, 15, 5, 100), 11);
    // Moving above it scrolls up to the selection.
    assert_eq!(scroll_offset(10, 3, 5, 100), 3);
    // Wrapping from the last row to the first, and back.
    assert_eq!(scroll_offset(95, 0, 5, 100), 0);
    assert_eq!(scroll_offset(0, 99, 5, 100), 95);
    // A list shorter than the window, or emptied by a new scan, starts at 0.
    assert_eq!(scroll_offset(40, 2, 5, 3), 0);
    assert_eq!(scroll_offset(40, 0, 5, 0), 0);
}

use ratatui::style::Modifier;
use scanmem_core::value::{MatchFlags, Value};

use crate::testing::text;

fn matches(n: usize) -> Vec<MatchView> {
    (0..n)
        .map(|i| MatchView {
            address: 0x1000 + i * 4,
            old_value: Value::I32(i as i32),
            flags: MatchFlags::S32,
        })
        .collect()
}

#[test]
fn only_the_rows_on_screen_are_drawn_and_the_selection_scrolls_into_view() {
    let matches = matches(100);
    let changed = HashSet::from([0x1000 + 41 * 4]);
    let offset = Cell::new(0);
    let props = Props {
        matches: &matches,
        changed: &changed,
        selected: 41,
        offset: &offset,
        title: "T".to_owned(),
        focused: true,
    };
    // 10 rows: 2 borders and a header leave 7 for matches.
    let area = Rect::new(0, 0, 30, 10);
    let mut buf = Buffer::empty(area);
    render(&props, &Theme::default(), area, &mut buf);
    assert_eq!(offset.get(), 35);
    let shown = text(&buf);
    assert!(shown.contains("0x108c"), "{shown}");
    assert!(!shown.contains("0x1088"), "{shown}");
    // The selected (last visible) row is highlighted; its changed value is too.
    assert!(
        buf[(1, 8)]
            .style()
            .add_modifier
            .contains(Modifier::REVERSED)
    );
    assert_eq!(
        buf[(20, 8)].style().fg,
        Theme::default().match_changed.fg,
        "{shown}"
    );
}

#[test]
fn the_title_shows_the_sort_and_the_filter() {
    let screen = ScannerScreen::default();
    assert!(
        props(&screen, true)
            .title
            .starts_with("Match View — sort: address · o: sort")
    );
}
