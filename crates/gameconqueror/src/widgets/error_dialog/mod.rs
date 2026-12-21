//! The error dialog: pops up whenever a new error status arrives, so a failure is never just a
//! red line in a busy status bar; any key dismisses it.

use gameconqueror_tui_ui::atoms::popup;
use gameconqueror_tui_ui::molecules::dialog::Dialog;
use gameconqueror_tui_ui::tokens::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::screens::scanner::ScannerScreen;

#[cfg(test)]
mod tests;

/// What the error dialog shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The error.
    pub text: String,
}

/// What `screen`'s error dialog shows; `None` when it isn't open.
pub fn props(screen: &ScannerScreen) -> Option<Props> {
    if !screen.error_dialog_visible() {
        return None;
    }
    screen.status().map(|status| Props {
        text: status.text.clone(),
    })
}

/// Draws the dialog centred over `area` (60% by 30% of it), in the error style.
pub fn render(props: &Props, theme: &Theme, area: Rect, buf: &mut Buffer) {
    Dialog {
        title: "Error — press any key to dismiss",
        text: props.text.clone(),
        style: theme.status_bar_error,
        wrap: true,
    }
    .render(popup::centered_pct(area, 60, 30), buf);
}
