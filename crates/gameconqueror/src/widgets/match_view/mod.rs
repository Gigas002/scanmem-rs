//! Match View: the attached session's matches as a table, sortable and filterable by key; the
//! selection scrolls like ratatui's own `TableState`. Only the rows on screen are formatted, so
//! a frame costs the same with a million matches as with ten.

use std::cell::Cell;
use std::collections::HashSet;

use gameconqueror_tui_ui::molecules::{panel, table};
use gameconqueror_tui_ui::tokens::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::Style;
use ratatui::widgets::{Cell as TableCell, Row, StatefulWidget, TableState};
use scanmem_core::session::MatchView;

use crate::screens::scanner::{MatchSortColumn, ScannerScreen};

#[cfg(test)]
mod tests;

/// What the Match View shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Props<'a> {
    /// The matches the filter keeps, sorted.
    pub matches: &'a [MatchView],
    /// The addresses whose value changed on the last scan or refresh: highlighted.
    pub changed: &'a HashSet<usize>,
    /// The selected match.
    pub selected: usize,
    /// The first row on screen; kept between frames so the selection scrolls smoothly, and
    /// updated by [`render`].
    pub offset: &'a Cell<usize>,
    /// The title, with the sort, the filter and the hints.
    pub title: String,
    /// Whether the panel has focus.
    pub focused: bool,
}

/// What `screen`'s Match View shows.
pub fn props(screen: &ScannerScreen, focused: bool) -> Props<'_> {
    Props {
        matches: screen.filtered_matches(),
        changed: screen.match_changed_addresses(),
        selected: screen.match_selected(),
        offset: &screen.match_offset,
        title: title(screen),
        focused,
    }
}

/// Draws the rows that fit into `area`, the selected one highlighted and a value that just
/// changed in the theme's `match_changed` style.
pub fn render(props: &Props, theme: &Theme, area: Rect, buf: &mut Buffer) {
    let matches = props.matches;
    let height = usize::from(area.height.saturating_sub(3)).max(1);
    let selected = props.selected.min(matches.len().saturating_sub(1));
    let offset = scroll_offset(props.offset.get(), selected, height, matches.len());
    props.offset.set(offset);
    let visible = &matches[offset..(offset + height).min(matches.len())];

    let rows = visible.iter().map(|entry| {
        let value_style = if props.changed.contains(&entry.address) {
            theme.match_changed
        } else {
            Style::default()
        };
        Row::new([
            TableCell::new(format!("{:#x}", entry.address)),
            TableCell::new(entry.old_value.to_string()).style(value_style),
        ])
    });

    let widths = [Constraint::Length(18), Constraint::Min(0)];
    let table = table::table(
        ["Address", "Value"],
        rows,
        widths,
        panel::block(props.title.clone(), props.focused, theme),
    )
    .row_highlight_style(theme.selection);

    let mut table_state = TableState::default();
    if !matches.is_empty() {
        table_state.select(Some(selected - offset));
    }

    StatefulWidget::render(table, area, buf, &mut table_state);
}

/// The first row to show so `selected` is on screen: unchanged while it already is, else
/// scrolled by just enough; never past the end.
pub(crate) fn scroll_offset(offset: usize, selected: usize, height: usize, len: usize) -> usize {
    let offset = if selected < offset {
        selected
    } else if selected >= offset + height {
        selected + 1 - height
    } else {
        offset
    };
    offset.min(len.saturating_sub(height))
}

#[cfg(feature = "cheat-list")]
const DYNAMIC_HINT: &str = "h: hex view, a: add cheat";
#[cfg(not(feature = "cheat-list"))]
const DYNAMIC_HINT: &str = "h: hex view";

fn title(screen: &ScannerScreen) -> String {
    let sort = match screen.match_sort() {
        MatchSortColumn::Address => "address",
        MatchSortColumn::Value => "value",
    };

    if screen.search_active() {
        return format!(
            "Match View — sort: {sort}, search: {}_",
            screen.match_filter()
        );
    }

    if screen.match_filter().is_empty() {
        format!("Match View — sort: {sort} · o: sort, /: filter, {DYNAMIC_HINT}")
    } else {
        format!(
            "Match View — sort: {sort}, filter: {} · {DYNAMIC_HINT}",
            screen.match_filter()
        )
    }
}
