//! Cheat View panel: a `Table` over the recorded cheat list — freeze toggling and inline value
//! editing are driven entirely by keys (`ui/keymap.rs`/`ui/input.rs` own the actual bindings,
//! since they need `AppState` to resolve the selected row); this module only renders it.

use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::Style;
use ratatui::widgets::{Cell, Row, TableState};
use scanmem_tui_ui::molecules::{panel, table};

use crate::app::AppState;
use crate::ui::theme::theme;

/// Renders the cheat table into `area`: one row per recorded cheat, with the selected row
/// highlighted, a currently-frozen cheat's Frozen cell styled with `theme().frozen`, and the
/// title showing an in-progress value edit, if any. `focused` highlights the panel border when
/// it's the grid's (or expanded view's) current focus.
pub fn render(frame: &mut Frame, area: Rect, state: &AppState, focused: bool) {
    let cheats = state.cheats();

    let rows = cheats.iter().map(|entry| {
        let frozen_style = if entry.frozen {
            theme().frozen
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
        panel::block(title(state), focused, theme()),
    )
    .row_highlight_style(theme().selection);

    let mut table_state = TableState::default();
    if !cheats.is_empty() {
        table_state.select(Some(state.cheat_selected().min(cheats.len() - 1)));
    }

    frame.render_stateful_widget(table, area, &mut table_state);
}

fn title(state: &AppState) -> String {
    if state.search_active() {
        format!("Cheat View — editing value: {}_", state.cheat_value_input())
    } else {
        "Cheat View — space: freeze, e: edit value, h: hex view".to_owned()
    }
}
