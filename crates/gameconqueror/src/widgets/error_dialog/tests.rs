use super::*;
use crate::screens::scanner::{Msg, update};
use crate::testing::text;

#[test]
fn an_error_opens_it_and_a_key_closes_it() {
    let mut screen = ScannerScreen::default();
    assert_eq!(props(&screen), None);
    update(&mut screen, Msg::RunScan);
    let props_open = props(&screen).expect("open");
    assert_eq!(props_open.text, "this match type requires a value");
    update(&mut screen, Msg::DismissError);
    assert_eq!(props(&screen), None);

    let area = Rect::new(0, 0, 80, 20);
    let mut buf = Buffer::empty(area);
    let theme = Theme::default();
    render(&props_open, &theme, area, &mut buf);
    let shown = text(&buf);
    assert!(shown.contains("Error — press any key to dismiss"));
    assert!(shown.contains("this match type"));
}
