//! Process Picker: lists running processes as a selectable, filterable table; `Enter` attaches
//! to the selected one (`screens/scanner/keys` owns the bindings).

use gameconqueror_tui_ui::molecules::{panel, table};
use gameconqueror_tui_ui::tokens::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Rect};
use ratatui::widgets::{Cell, Row, StatefulWidget, TableState};

use crate::screens::scanner::{ProcessEntry, ScannerScreen};

#[cfg(test)]
mod tests;

/// What the Process Picker shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props<'a> {
    /// The processes the filter keeps.
    pub processes: Vec<&'a ProcessEntry>,
    /// The selected one, clamped to the list.
    pub selected: usize,
    /// The title, with the filter or the search being typed.
    pub title: String,
    /// Whether the panel has focus.
    pub focused: bool,
}

/// What `screen`'s Process Picker shows.
pub fn props(screen: &ScannerScreen, focused: bool) -> Props<'_> {
    Props {
        processes: screen.filtered_processes(),
        selected: screen.process_selected(),
        title: title(screen),
        focused,
    }
}

/// Draws the table into `area`, the selected row highlighted.
pub fn render(props: &Props, theme: &Theme, area: Rect, buf: &mut Buffer) {
    let rows = props.processes.iter().map(|process| {
        Row::new([
            Cell::new(process.pid.to_string()),
            Cell::new(process.name.clone()),
        ])
    });

    let widths = [Constraint::Length(8), Constraint::Min(0)];
    let table = table::table(
        ["PID", "Name"],
        rows,
        widths,
        panel::block(props.title.clone(), props.focused, theme),
    )
    .row_highlight_style(theme.selection);

    let mut table_state = TableState::default();
    if !props.processes.is_empty() {
        table_state.select(Some(props.selected.min(props.processes.len() - 1)));
    }

    StatefulWidget::render(table, area, buf, &mut table_state);
}

/// The panel title: shows the active search (with a cursor), the applied filter, or the key
/// hints when neither is set.
fn title(screen: &ScannerScreen) -> String {
    if screen.search_active() {
        format!("Process Picker — search: {}_", screen.process_filter())
    } else if screen.process_filter().is_empty() {
        "Process Picker — Enter: attach, /: search".to_owned()
    } else {
        format!("Process Picker — filter: {}", screen.process_filter())
    }
}
