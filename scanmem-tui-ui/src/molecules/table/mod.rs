//! A table with a bold header.

use ratatui::layout::Constraint;
use ratatui::widgets::{Block, Row, Table};

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// A table of `rows` in `widths` columns under a bold `header`, inside `block`.
pub fn table<'a, const N: usize>(
    header: [&'a str; N],
    rows: impl IntoIterator<Item = Row<'a>>,
    widths: [Constraint; N],
    block: Block<'a>,
) -> Table<'a> {
    Table::new(rows, widths)
        .header(Row::new(header).style(theme::header()))
        .block(block)
}
