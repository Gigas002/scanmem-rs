//! Hex View: a window of the attached process's memory as offset, hex and ASCII columns, the
//! cursor byte highlighted in both; typing hex digits edits it (`screens/scanner/keys` owns
//! the bindings).

use gameconqueror_tui_ui::molecules::{panel, table};
use gameconqueror_tui_ui::tokens::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Row, Widget};

use crate::screens::scanner::{HEX_BYTES_PER_ROW, ScannerScreen};

#[cfg(test)]
mod tests;

/// What the Hex View shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props<'a> {
    /// The memory loaded.
    pub buffer: &'a [u8],
    /// The address of its first byte.
    pub base: usize,
    /// The cursor, an index into `buffer`.
    pub cursor: usize,
    /// The byte being typed at the cursor; empty when none.
    pub edit_input: &'a str,
    /// The title, with the cursor's address and the byte being typed.
    pub title: String,
    /// Whether the panel has focus.
    pub focused: bool,
}

/// What `screen`'s Hex View shows.
pub fn props(screen: &ScannerScreen, focused: bool) -> Props<'_> {
    let title = match screen.hex_cursor_address() {
        Some(address) if !screen.hex_edit_input().is_empty() => {
            format!(
                "Hex View @ {address:#x} — editing byte: {}_",
                screen.hex_edit_input()
            )
        }
        Some(address) => format!("Hex View @ {address:#x} — type hex digits, Enter to write"),
        None => "Hex View — h: open at the selected match/cheat".to_owned(),
    };
    Props {
        buffer: screen.hex_buffer(),
        base: screen.hex_base_address(),
        cursor: screen.hex_cursor(),
        edit_input: screen.hex_edit_input(),
        title,
        focused,
    }
}

/// Draws the table into `area`: one row per [`HEX_BYTES_PER_ROW`] bytes.
pub fn render(props: &Props, theme: &Theme, area: Rect, buf: &mut Buffer) {
    let rows = props
        .buffer
        .chunks(HEX_BYTES_PER_ROW)
        .enumerate()
        .map(|(row, chunk)| {
            let row_start = row * HEX_BYTES_PER_ROW;
            let offset = Cell::new(format!("{:#010x}", props.base + row_start));

            let mut hex_spans = Vec::with_capacity(chunk.len() * 2);
            let mut ascii_spans = Vec::with_capacity(chunk.len());
            for (column, &byte) in chunk.iter().enumerate() {
                let is_cursor = row_start + column == props.cursor;
                let style = if is_cursor {
                    theme.selection
                } else {
                    Style::default()
                };

                let hex_text = if is_cursor && !props.edit_input.is_empty() {
                    format!("{:<2}", props.edit_input)
                } else {
                    format!("{byte:02x}")
                };
                hex_spans.push(Span::styled(hex_text, style));
                hex_spans.push(Span::raw(" "));

                let ascii_char = if byte.is_ascii_graphic() || byte == b' ' {
                    byte as char
                } else {
                    '.'
                };
                ascii_spans.push(Span::styled(ascii_char.to_string(), style));
            }

            Row::new([
                offset,
                Cell::from(Line::from(hex_spans)),
                Cell::from(Line::from(ascii_spans)),
            ])
        });

    let widths = [
        Constraint::Length(12),
        Constraint::Length((HEX_BYTES_PER_ROW * 3) as u16),
        Constraint::Length(HEX_BYTES_PER_ROW as u16),
    ];
    table::table(
        ["Offset", "Hex", "ASCII"],
        rows,
        widths,
        panel::block(props.title.clone(), props.focused, theme),
    )
    .render(area, buf);
}
