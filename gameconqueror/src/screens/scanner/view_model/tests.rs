use super::*;
use crate::screens::scanner::{Msg, update};

#[test]
fn the_focused_panel_is_the_only_focused_one() {
    let mut screen = ScannerScreen::default();
    let vm = ScannerVm::new(&screen);
    assert!(vm.process_picker.focused);
    assert!(!vm.scan_panel.focused && !vm.match_view.focused);
    assert_eq!(vm.expanded, None);

    update(&mut screen, Msg::FocusNext);
    let vm = ScannerVm::new(&screen);
    assert!(vm.scan_panel.focused && !vm.process_picker.focused);
}

#[test]
fn expanding_names_the_focused_panel() {
    let mut screen = ScannerScreen::default();
    update(&mut screen, Msg::FocusNext);
    update(&mut screen, Msg::ToggleExpand);
    assert_eq!(ScannerVm::new(&screen).expanded, Some(Focus::ScanPanel));
}

#[test]
fn the_overlays_follow_the_screen() {
    let mut screen = ScannerScreen::default();
    let vm = ScannerVm::new(&screen);
    assert_eq!((vm.help.is_some(), vm.error.is_some()), (false, false));

    update(&mut screen, Msg::ShowHelp);
    assert!(ScannerVm::new(&screen).help.is_some());
    update(&mut screen, Msg::Dismiss);
    update(&mut screen, Msg::RunScan);
    let vm = ScannerVm::new(&screen);
    assert!(vm.help.is_none());
    assert!(vm.error.is_some());
}
