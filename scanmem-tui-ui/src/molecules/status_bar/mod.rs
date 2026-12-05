//! The one-line status bar.

use ratatui::style::Style;
use ratatui::widgets::Paragraph;

#[cfg(test)]
mod tests;

/// `text` on one line in `style`, filling the bar's width.
pub fn status_bar<'a>(text: String, style: Style) -> Paragraph<'a> {
    Paragraph::new(text).style(style)
}
