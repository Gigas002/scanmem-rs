use super::*;
use crate::screens::scanner::{Msg, update};
use crate::testing::text;

#[test]
fn closed_it_shows_nothing_open_it_shows_the_path() {
    let mut screen = ScannerScreen::default();
    assert_eq!(props(&screen), None);
    update(&mut screen, Msg::SaveCheatList);
    update(&mut screen, Msg::SetPathInput("/tmp/a".to_owned()));
    let props = props(&screen).expect("open");
    assert!(props.title.starts_with("Save cheat list"));
    assert_eq!(props.input, "/tmp/a_");

    let area = Rect::new(0, 0, 80, 9);
    let mut buf = Buffer::empty(area);
    render(&props, area, &mut buf);
    assert!(text(&buf).contains("/tmp/a_"));
}
