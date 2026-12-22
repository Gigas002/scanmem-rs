//! Draws the scanner screen's view model: the panels (as a grid, or the focused one full
//! screen), the status bar, then the path prompt, the help and the error dialog over them.

use gameconqueror_tui_ui::tokens::theme::Theme;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};

use super::Focus;
use super::view_model::ScannerVm;
#[cfg(feature = "hex-view")]
use crate::widgets::hex_view;
#[cfg(feature = "cheat-list")]
use crate::widgets::{cheat_view, path_prompt};
use crate::widgets::{error_dialog, help, match_view, process_picker, scan_panel, status_bar};

#[cfg(test)]
mod tests;

/// Draws `vm` over the whole frame with `theme`.
pub fn draw(frame: &mut Frame, vm: &ScannerVm, theme: &Theme) {
    let screen = frame.area();
    let buf = frame.buffer_mut();
    let chunks = Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).split(screen);

    match vm.expanded {
        Some(focus) => draw_panel(vm, focus, theme, chunks[0], buf),
        None => draw_grid(vm, theme, chunks[0], buf),
    }
    status_bar::render(&vm.status_bar, theme, chunks[1], buf);

    #[cfg(feature = "cheat-list")]
    if let Some(props) = &vm.path_prompt {
        path_prompt::render(props, screen, buf);
    }
    if let Some(props) = &vm.help {
        help::render(props, screen, buf);
    }
    // Last, so it is on top of every other overlay: an error is the most urgent thing on
    // screen.
    if let Some(props) = &vm.error {
        error_dialog::render(props, theme, screen, buf);
    }
}

/// Draws the panel `focus` names into `area`.
fn draw_panel(vm: &ScannerVm, focus: Focus, theme: &Theme, area: Rect, buf: &mut Buffer) {
    match focus {
        Focus::ProcessPicker => process_picker::render(&vm.process_picker, theme, area, buf),
        Focus::ScanPanel => scan_panel::render(&vm.scan_panel, theme, area, buf),
        Focus::MatchView => match_view::render(&vm.match_view, theme, area, buf),
        #[cfg(feature = "cheat-list")]
        Focus::CheatView => cheat_view::render(&vm.cheat_view, theme, area, buf),
        #[cfg(feature = "hex-view")]
        Focus::HexView => hex_view::render(&vm.hex_view, theme, area, buf),
    }
}

/// Draws every panel into `area` as a fixed grid: Process Picker | Scan Panel on top, Match
/// View | Cheat View (or Match View alone without `cheat-list`) in the middle, and the Hex View
/// across the bottom with `hex-view` (a 2-row grid without it). `Focus::towards` encodes
/// `Ctrl+<Arrow>` navigation over exactly this arrangement, so changing it here means updating
/// that too.
fn draw_grid(vm: &ScannerVm, theme: &Theme, area: Rect, buf: &mut Buffer) {
    #[cfg(feature = "hex-view")]
    let row_constraints = vec![
        Constraint::Percentage(30),
        Constraint::Percentage(40),
        Constraint::Min(0),
    ];
    #[cfg(not(feature = "hex-view"))]
    let row_constraints = vec![Constraint::Percentage(30), Constraint::Min(0)];

    let rows = Layout::vertical(row_constraints).split(area);

    let top =
        Layout::horizontal([Constraint::Percentage(35), Constraint::Percentage(65)]).split(rows[0]);
    draw_panel(vm, Focus::ProcessPicker, theme, top[0], buf);
    draw_panel(vm, Focus::ScanPanel, theme, top[1], buf);

    #[cfg(feature = "cheat-list")]
    {
        let middle = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(rows[1]);
        draw_panel(vm, Focus::MatchView, theme, middle[0], buf);
        draw_panel(vm, Focus::CheatView, theme, middle[1], buf);
    }
    #[cfg(not(feature = "cheat-list"))]
    draw_panel(vm, Focus::MatchView, theme, rows[1], buf);

    #[cfg(feature = "hex-view")]
    draw_panel(vm, Focus::HexView, theme, rows[2], buf);
}
