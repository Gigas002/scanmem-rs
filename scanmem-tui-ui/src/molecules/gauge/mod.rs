//! A progress gauge in a panel.

use ratatui::widgets::{Block, Gauge};

use crate::atoms::progress;
use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// A gauge in `block`, filled to `done / total` with the label `done/total unit (percent%)`.
pub fn gauge<'a>(
    block: Block<'a>,
    done: usize,
    total: usize,
    unit: &str,
    theme: &Theme,
) -> Gauge<'a> {
    let ratio = progress::ratio(done, total);
    Gauge::default()
        .block(block)
        .gauge_style(theme.scan_progress)
        .ratio(ratio)
        .label(format!("{done}/{total} {unit} ({:.0}%)", ratio * 100.0))
}
