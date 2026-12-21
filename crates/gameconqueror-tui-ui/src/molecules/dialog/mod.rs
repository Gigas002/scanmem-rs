//! A popup over the screen.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Widget, Wrap};

#[cfg(test)]
mod tests;

/// A bordered popup with a title and a text, drawn over what is below it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialog<'a> {
    /// The title on the border.
    pub title: &'a str,
    /// The text inside.
    pub text: String,
    /// The text's style.
    pub style: Style,
    /// Whether long lines wrap (trimmed) instead of being cut.
    pub wrap: bool,
}

impl Dialog<'_> {
    /// Clears `area` and draws the dialog into it.
    pub fn render(self, area: Rect, buf: &mut Buffer) {
        Clear.render(area, buf);
        let mut paragraph = Paragraph::new(self.text)
            .style(self.style)
            .block(Block::default().borders(Borders::ALL).title(self.title));
        if self.wrap {
            paragraph = paragraph.wrap(Wrap { trim: true });
        }
        paragraph.render(area, buf);
    }
}
