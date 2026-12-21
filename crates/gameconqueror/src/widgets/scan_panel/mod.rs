//! Scan Panel: the scan's data type, match type and value input, or a progress gauge while a
//! scan runs (`screens/scanner/keys` owns the bindings).

use gameconqueror_tui_ui::atoms::input;
use gameconqueror_tui_ui::molecules::{gauge, panel};
use gameconqueror_tui_ui::tokens::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::{Paragraph, Widget};
use scanmem_core::scanroutines::{MatchType, ScanDataType};

use crate::screens::scanner::ScannerScreen;

#[cfg(test)]
mod tests;

/// What the Scan Panel shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The controls, or the running scan's progress.
    pub body: Body,
    /// Whether the panel has focus.
    pub focused: bool,
}

/// The Scan Panel's body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    /// The data type, match type and value, as one line.
    Controls(String),
    /// A scan is running: bytes done of the total.
    Progress {
        /// Bytes scanned.
        done: usize,
        /// Bytes to scan.
        total: usize,
    },
}

/// What `screen`'s Scan Panel shows. While a scan or refresh runs on its background thread, a
/// progress gauge instead of the controls: the scan never blocks drawing, so it visibly advances.
pub fn props(screen: &ScannerScreen, focused: bool) -> Props {
    let body = match screen.scan_progress() {
        Some((done, total)) => Body::Progress { done, total },
        None => Body::Controls(format!(
            "Type: {}    Match: {}    Value: {}",
            data_type_label(screen.scan_data_type()),
            match_type_label(screen.scan_match_type()),
            input::with_cursor(screen.scan_input(), screen.search_active()),
        )),
    };
    Props { body, focused }
}

/// Draws the panel into `area`.
pub fn render(props: &Props, theme: &Theme, area: Rect, buf: &mut Buffer) {
    match &props.body {
        Body::Controls(text) => {
            let block = panel::block(
                "Scan Panel — t: type, m: match, /: value, s: scan, n: new scan, r: refresh",
                props.focused,
                theme,
            );
            Paragraph::new(text.as_str()).block(block).render(area, buf);
        }
        Body::Progress { done, total } => {
            let block = panel::block("Scan Panel — scanning… (Esc: cancel)", props.focused, theme);
            gauge::gauge(block, *done, *total, "bytes", theme).render(area, buf);
        }
    }
}

fn data_type_label(data_type: ScanDataType) -> &'static str {
    match data_type {
        ScanDataType::AnyNumber => "any",
        ScanDataType::AnyInteger => "anyint",
        ScanDataType::AnyFloat => "anyfloat",
        ScanDataType::Integer8 => "i8",
        ScanDataType::Integer16 => "i16",
        ScanDataType::Integer32 => "i32",
        ScanDataType::Integer64 => "i64",
        ScanDataType::Float32 => "f32",
        ScanDataType::Float64 => "f64",
        ScanDataType::ByteArray => "bytes",
        ScanDataType::String => "string",
    }
}

fn match_type_label(match_type: MatchType) -> &'static str {
    match match_type {
        MatchType::Any => "any",
        MatchType::EqualTo => "=",
        MatchType::NotEqualTo => "!=",
        MatchType::GreaterThan => ">",
        MatchType::LessThan => "<",
        MatchType::Range => "range",
        MatchType::Update => "update",
        MatchType::NotChanged => "unchanged",
        MatchType::Changed => "changed",
        MatchType::Increased => "increased",
        MatchType::Decreased => "decreased",
        MatchType::IncreasedBy => "+",
        MatchType::DecreasedBy => "-",
    }
}
