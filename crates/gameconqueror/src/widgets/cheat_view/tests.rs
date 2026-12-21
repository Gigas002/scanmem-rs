use scanmem_core::value::Value;

use super::*;
use crate::testing::text;

#[test]
fn a_frozen_cheat_is_marked() {
    let cheats = [
        CheatEntry {
            address: 0x10,
            description: "health".to_owned(),
            value: Value::I32(100),
            frozen: true,
        },
        CheatEntry {
            address: 0x20,
            description: String::new(),
            value: Value::U8(1),
            frozen: false,
        },
    ];
    let props = Props {
        cheats: &cheats,
        selected: 0,
        title: "T".to_owned(),
        focused: false,
    };
    let area = Rect::new(0, 0, 60, 6);
    let mut buf = Buffer::empty(area);
    let theme = Theme::default();
    render(&props, &theme, area, &mut buf);
    let lines = crate::testing::lines(&buf);
    assert!(lines[2].contains("0x10") && lines[2].contains("health") && lines[2].contains("yes"));
    assert!(!lines[3].contains("yes"));
    let yes = lines[2].find("yes").unwrap();
    let column = lines[2][..yes].chars().count() as u16;
    assert_eq!(buf[(column, 2)].style().fg, theme.frozen.fg);
    assert!(text(&buf).contains("Frozen"));
}

#[test]
fn the_title_shows_the_value_being_typed() {
    let screen = ScannerScreen::default();
    assert_eq!(
        props(&screen, true).title,
        "Cheat View — space: freeze, e: edit value, h: hex view"
    );
}
