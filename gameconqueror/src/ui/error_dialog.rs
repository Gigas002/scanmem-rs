//! Error dialog modal: pops up automatically whenever `app::update` resolves a new error status,
//! so a failure is never just a red line at the bottom of a busy status bar — dismissed by any
//! keypress (`ui/input.rs`), unlike the help overlay's `Esc`-only dismissal.

use ratatui::Frame;
use scanmem_tui_ui::atoms::popup;
use scanmem_tui_ui::molecules::dialog::Dialog;

use crate::app::AppState;

/// Renders the error dialog, centered within `frame`'s full area, if `state.status()` currently
/// holds an error message. A no-op otherwise, so callers can render this unconditionally last.
pub fn render(frame: &mut Frame, state: &AppState) {
    if !state.error_dialog_visible() {
        return;
    }
    let Some(status) = state.status() else {
        return;
    };

    let area = popup::centered_pct(frame.area(), 60, 30);
    Dialog {
        title: "Error — press any key to dismiss",
        text: status.text.clone(),
        style: crate::ui::theme::theme().status_bar_error,
        wrap: true,
    }
    .render(area, frame.buffer_mut());
}
