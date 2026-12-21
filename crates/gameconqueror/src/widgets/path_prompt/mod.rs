//! The path prompt: the file a cheat list is saved to or loaded from, being typed.

use gameconqueror_tui_ui::atoms::popup;
use gameconqueror_tui_ui::molecules::dialog::Dialog;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use crate::screens::scanner::{PathPromptKind, ScannerScreen};

#[cfg(test)]
mod tests;

/// What the path prompt shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// Saving or loading, with the keys.
    pub title: &'static str,
    /// The path typed so far, with its cursor.
    pub input: String,
}

/// What `screen`'s path prompt shows; `None` when it isn't open.
pub fn props(screen: &ScannerScreen) -> Option<Props> {
    let title = match screen.path_prompt()? {
        PathPromptKind::Save => "Save cheat list — path (Enter: confirm, Esc: cancel)",
        PathPromptKind::Load => "Load cheat list — path (Enter: confirm, Esc: cancel)",
    };
    Some(Props {
        title,
        input: format!("{}_", screen.path_input()),
    })
}

/// Draws the prompt centred over `area`: 60% of its width, 3 rows.
pub fn render(props: &Props, area: Rect, buf: &mut Buffer) {
    Dialog {
        title: props.title,
        text: props.input.clone(),
        style: Style::default(),
        wrap: false,
    }
    .render(popup::centered(area, 60, 3), buf);
}
