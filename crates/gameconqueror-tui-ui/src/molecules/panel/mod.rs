//! A panel's frame.

use ratatui::widgets::{Block, Borders};

use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// A bordered block titled `title`, its border highlighted when `focused`.
pub fn block<'a>(
    title: impl Into<ratatui::text::Line<'a>>,
    focused: bool,
    theme: &Theme,
) -> Block<'a> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(theme.border(focused))
        .title(title)
}
