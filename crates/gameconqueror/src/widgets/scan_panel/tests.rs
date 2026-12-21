use super::*;
use crate::screens::scanner::{Msg, update};
use crate::testing::text;

#[test]
fn the_controls_show_the_types_and_the_value() {
    let mut screen = ScannerScreen::default();
    update(&mut screen, Msg::SetScanInput("42".to_owned()));
    let props = props(&screen, false);
    assert_eq!(
        props.body,
        Body::Controls("Type: i32    Match: =    Value: 42".to_owned())
    );

    let area = Rect::new(0, 0, 90, 3);
    let mut buf = Buffer::empty(area);
    render(&props, &Theme::default(), area, &mut buf);
    assert!(text(&buf).contains("Scan Panel — t: type"));
    assert!(text(&buf).contains("Value: 42"));
}

#[test]
fn a_running_scan_shows_its_progress() {
    let props = Props {
        body: Body::Progress {
            done: 50,
            total: 200,
        },
        focused: true,
    };
    let area = Rect::new(0, 0, 60, 3);
    let mut buf = Buffer::empty(area);
    render(&props, &Theme::default(), area, &mut buf);
    let shown = text(&buf);
    assert!(shown.contains("scanning… (Esc: cancel)"));
    assert!(shown.contains("50/200 bytes (25%)"));
}

#[test]
fn every_type_has_a_label() {
    use scanmem_core::scanroutines::{MatchType, ScanDataType};
    assert_eq!(data_type_label(ScanDataType::ByteArray), "bytes");
    assert_eq!(match_type_label(MatchType::DecreasedBy), "-");
}
