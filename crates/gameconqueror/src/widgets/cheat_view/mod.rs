//! Cheat View: the recorded cheats as a table, with their freeze state (`screens/scanner/keys`
//! owns the bindings).

use gameconqueror_tui_ui::molecules::{panel, table};
use gameconqueror_tui_ui::tokens::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::Style;
use ratatui::widgets::{Cell, Row, StatefulWidget, TableState};

use crate::screens::scanner::{CheatEntry, ScannerScreen};

#[cfg(test)]
mod tests;

/// What the Cheat View shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Props<'a> {
    /// The cheats.
    pub cheats: &'a [CheatEntry],
    /// The selected one, clamped to the list.
    pub selected: usize,
    /// The title, with the value being typed.
    pub title: String,
    /// Whether the panel has focus.
    pub focused: bool,
}

/// What `screen`'s Cheat View shows.
pub fn props(screen: &ScannerScreen, focused: bool) -> Props<'_> {
    let title = if screen.search_active() {
        format!(
            "Cheat View — editing value: {}_",
            screen.cheat_value_input()
        )
    } else {
        "Cheat View — space: freeze, e: edit value, h: hex view".to_owned()
    };
    Props {
        cheats: screen.cheats(),
        selected: screen.cheat_selected(),
        title,
        focused,
    }
}

/// Draws the table into `area`, the selected row highlighted and a frozen cheat's mark in the
/// theme's `frozen` style.
pub fn render(props: &Props, theme: &Theme, area: Rect, buf: &mut Buffer) {
    let rows = props.cheats.iter().map(|entry| {
        let frozen_style = if entry.frozen {
            theme.frozen
        } else {
            Style::default()
        };
        Row::new([
            Cell::new(format!("{:#x}", entry.address)),
            Cell::new(entry.description.clone()),
            Cell::new(entry.value.to_string()),
            Cell::new(if entry.frozen { "yes" } else { "" }).style(frozen_style),
        ])
    });

    let widths = [
        Constraint::Length(12),
        Constraint::Min(0),
        Constraint::Length(16),
        Constraint::Length(7),
    ];
    let table = table::table(
        ["Address", "Description", "Value", "Frozen"],
        rows,
        widths,
        panel::block(props.title.clone(), props.focused, theme),
    )
    .row_highlight_style(theme.selection);

    let mut table_state = TableState::default();
    if !props.cheats.is_empty() {
        table_state.select(Some(props.selected.min(props.cheats.len() - 1)));
    }

    StatefulWidget::render(table, area, buf, &mut table_state);
}
