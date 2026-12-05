use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::screens::scanner::{Msg, ScannerScreen, update};
use crate::testing::text;

fn draw_screen(screen: &ScannerScreen, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| draw(frame, &ScannerVm::new(screen), &Theme::default()))
        .unwrap();
    text(terminal.backend().buffer())
}

#[test]
fn the_grid_shows_every_panel_and_the_status_bar() {
    let shown = draw_screen(&ScannerScreen::default(), 160, 40);
    assert!(shown.contains("Process Picker"));
    assert!(shown.contains("Scan Panel"));
    assert!(shown.contains("Match View"));
    #[cfg(feature = "cheat-list")]
    assert!(shown.contains("Cheat View"));
    #[cfg(feature = "hex-view")]
    assert!(shown.contains("Hex View"));
    assert!(
        shown
            .lines()
            .last()
            .unwrap()
            .starts_with("[Process Picker] not attached")
    );
}

#[test]
fn expanded_shows_the_focused_panel_alone() {
    let mut screen = ScannerScreen::default();
    update(&mut screen, Msg::FocusNext);
    update(&mut screen, Msg::ToggleExpand);
    let shown = draw_screen(&screen, 120, 20);
    assert!(shown.starts_with("┌Scan Panel"), "{shown}");
    assert!(!shown.contains("Process Picker —"));
}

#[test]
fn the_error_dialog_is_drawn_over_the_help() {
    let mut screen = ScannerScreen::default();
    update(&mut screen, Msg::ShowHelp);
    update(&mut screen, Msg::RunScan);
    let shown = draw_screen(&screen, 100, 30);
    assert!(shown.contains("Error — press any key to dismiss"));
}

#[test]
fn a_tiny_terminal_does_not_panic() {
    let mut screen = ScannerScreen::default();
    update(&mut screen, Msg::ShowHelp);
    for (width, height) in [(1, 1), (5, 2), (20, 6)] {
        draw_screen(&screen, width, height);
    }
}
