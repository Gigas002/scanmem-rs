//! The help overlay: every key binding available in the focused panel, global ones first.

use std::collections::HashSet;

use gameconqueror_tui_ui::atoms::popup;
use gameconqueror_tui_ui::molecules::table;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Rect};
use ratatui::widgets::{Block, Borders, Cell, Clear, Row, Widget};

use crate::screens::scanner::Focus;
use crate::screens::scanner::keys::keymap;

#[cfg(test)]
mod tests;

/// What the help overlay shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The title, naming the focused panel.
    pub title: String,
    /// Each binding: its key and what it does.
    pub rows: Vec<(&'static str, &'static str)>,
}

/// The help for `focus`: global bindings, the panel's own, then its contextual ones, each key
/// once.
pub fn props(focus: Focus) -> Props {
    let mut seen = HashSet::new();
    let rows = keymap::global_bindings()
        .iter()
        .map(|binding| (binding.label, binding.description))
        .chain(
            keymap::focus_bindings(focus)
                .iter()
                .map(|binding| (binding.label, binding.description)),
        )
        .chain(
            keymap::dynamic_bindings(focus)
                .iter()
                .map(|binding| (binding.label, binding.description)),
        )
        .filter(|entry| seen.insert(*entry))
        .collect();
    Props {
        title: format!("Help — {focus} (Esc to close)"),
        rows,
    }
}

/// Draws the overlay centred over `area` (70% by 80% of it).
pub fn render(props: &Props, area: Rect, buf: &mut Buffer) {
    let area = popup::centered_pct(area, 70, 80);
    let rows = props
        .rows
        .iter()
        .map(|&(label, description)| Row::new([Cell::new(label), Cell::new(description)]));
    let widths = [Constraint::Length(12), Constraint::Min(0)];
    let table = table::table(
        ["Key", "Action"],
        rows,
        widths,
        Block::default()
            .borders(Borders::ALL)
            .title(props.title.clone()),
    );
    Clear.render(area, buf);
    table.render(area, buf);
}
