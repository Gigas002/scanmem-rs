//! The status bar: the focused panel, whether a process is attached, a running scan's
//! progress, the global hints and the last message.

use gameconqueror_tui_ui::molecules::status_bar;
use gameconqueror_tui_ui::tokens::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

use crate::screens::scanner::{ScannerScreen, StatusLevel};

#[cfg(test)]
mod tests;

/// What the status bar shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The line.
    pub text: String,
    /// Its colour.
    pub tone: Tone,
}

/// The status bar's colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Nothing attached.
    Detached,
    /// A process is attached.
    Attached,
    /// The last message is an error.
    Error,
}

/// What `screen`'s status bar shows.
pub fn props(screen: &ScannerScreen) -> Props {
    let attach_label = match screen.attached() {
        Some(process) => format!("attached: {} ({})", process.pid, process.name),
        None => "not attached".to_owned(),
    };
    // Read live off `scan_progress` (not the one-shot "scanning…" status message) so this
    // updates every frame regardless of which panel is focused, not just the Scan Panel.
    let scan_label = screen.scan_progress().map(|(done, total)| {
        let percent = if total == 0 {
            0.0
        } else {
            (done as f64 / total as f64 * 100.0).min(100.0)
        };
        format!(" · scanning {percent:.0}% (Esc: cancel)")
    });
    let expanded_label = if screen.expanded() { " (expanded)" } else { "" };
    let mut text = format!(
        "[{}{expanded_label}] {attach_label}{} · Ctrl+arrows: switch panel · Ctrl+E: expand \
         · Tab: cycle · ?: help · Ctrl+Q: quit",
        screen.focus(),
        scan_label.unwrap_or_default(),
    );
    let mut tone = if screen.attached().is_some() {
        Tone::Attached
    } else {
        Tone::Detached
    };
    if let Some(status) = screen.status() {
        text = format!("{text} — {}", status.text);
        if status.level == StatusLevel::Error {
            tone = Tone::Error;
        }
    }
    Props { text, tone }
}

/// Draws the bar into `area`.
pub fn render(props: &Props, theme: &Theme, area: Rect, buf: &mut Buffer) {
    let style = match props.tone {
        Tone::Detached => theme.status_bar,
        Tone::Attached => theme.status_bar_attached,
        Tone::Error => theme.status_bar_error,
    };
    status_bar::status_bar(props.text.clone(), style).render(area, buf);
}
