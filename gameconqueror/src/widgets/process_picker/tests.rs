use ratatui::style::Modifier;

use super::*;
use crate::screens::scanner::{Msg, update};
use crate::testing::text;

fn entries() -> Vec<ProcessEntry> {
    vec![
        ProcessEntry {
            pid: 10,
            name: "game".to_owned(),
        },
        ProcessEntry {
            pid: 20,
            name: "editor".to_owned(),
        },
    ]
}

#[test]
fn the_selected_process_is_highlighted() {
    let entries = entries();
    let props = Props {
        processes: entries.iter().collect(),
        selected: 1,
        title: "T".to_owned(),
        focused: true,
    };
    let area = Rect::new(0, 0, 30, 6);
    let mut buf = Buffer::empty(area);
    render(&props, &Theme::default(), area, &mut buf);
    let shown = text(&buf);
    assert!(shown.contains("PID"));
    assert!(shown.contains("10       game"), "{shown}");
    assert!(
        buf[(1, 3)]
            .style()
            .add_modifier
            .contains(Modifier::REVERSED)
    );
    assert!(
        !buf[(1, 2)]
            .style()
            .add_modifier
            .contains(Modifier::REVERSED)
    );
}

#[test]
fn a_selection_past_the_end_stays_on_the_last_row() {
    let entries = entries();
    let props = Props {
        processes: entries.iter().collect(),
        selected: 9,
        title: "T".to_owned(),
        focused: false,
    };
    let area = Rect::new(0, 0, 30, 6);
    let mut buf = Buffer::empty(area);
    render(&props, &Theme::default(), area, &mut buf);
    assert!(
        buf[(1, 3)]
            .style()
            .add_modifier
            .contains(Modifier::REVERSED)
    );
}

#[test]
fn the_title_shows_the_search_then_the_filter() {
    let mut screen = ScannerScreen::default();
    assert_eq!(
        props(&screen, true).title,
        "Process Picker — Enter: attach, /: search"
    );
    update(&mut screen, Msg::ToggleSearch);
    update(&mut screen, Msg::FilterProcesses("ga".to_owned()));
    assert_eq!(props(&screen, true).title, "Process Picker — search: ga_");
    update(&mut screen, Msg::ToggleSearch);
    assert_eq!(props(&screen, true).title, "Process Picker — filter: ga");
}
