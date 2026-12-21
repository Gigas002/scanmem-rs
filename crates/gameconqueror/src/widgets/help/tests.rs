use super::*;
use crate::testing::text;

#[test]
fn every_focus_lists_the_global_keys_first_and_each_key_once() {
    for focus in [
        Focus::ProcessPicker,
        Focus::ScanPanel,
        Focus::MatchView,
        #[cfg(feature = "cheat-list")]
        Focus::CheatView,
        #[cfg(feature = "hex-view")]
        Focus::HexView,
    ] {
        let props = props(focus);
        assert_eq!(props.title, format!("Help — {focus} (Esc to close)"));
        let global = keymap::global_bindings();
        assert_eq!(props.rows[0], (global[0].label, global[0].description));
        let unique: HashSet<_> = props.rows.iter().collect();
        assert_eq!(unique.len(), props.rows.len());
    }
}

#[test]
fn it_draws_over_what_is_below() {
    let props = props(Focus::ScanPanel);
    let area = Rect::new(0, 0, 80, 30);
    let mut buf = Buffer::with_lines(vec!["x".repeat(80); 30]);
    render(&props, area, &mut buf);
    let shown = text(&buf);
    assert!(shown.contains("Help — Scan Panel"));
    assert!(shown.contains("Key"));
    // The popup's inside is cleared; outside it, what was there stays.
    assert_eq!(buf[(0, 0)].symbol(), "x");
}
