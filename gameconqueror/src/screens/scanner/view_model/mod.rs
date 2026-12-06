//! What the scanner screen shows, as each widget's props: everything [`super::view`] draws,
//! built from the screen in one place.

use super::{Focus, ScannerScreen};
#[cfg(feature = "hex-view")]
use crate::widgets::hex_view;
#[cfg(feature = "cheat-list")]
use crate::widgets::{cheat_view, path_prompt};
use crate::widgets::{error_dialog, help, match_view, process_picker, scan_panel, status_bar};

#[cfg(test)]
mod tests;

/// The scanner screen's view model.
#[derive(Debug, Clone, PartialEq)]
pub struct ScannerVm<'a> {
    /// The panel shown full screen; `None` shows the grid.
    pub expanded: Option<Focus>,
    /// The Process Picker.
    pub process_picker: process_picker::Props<'a>,
    /// The Scan Panel.
    pub scan_panel: scan_panel::Props,
    /// The Match View.
    pub match_view: match_view::Props<'a>,
    /// The Cheat View.
    #[cfg(feature = "cheat-list")]
    pub cheat_view: cheat_view::Props<'a>,
    /// The Hex View.
    #[cfg(feature = "hex-view")]
    pub hex_view: hex_view::Props<'a>,
    /// The status bar.
    pub status_bar: status_bar::Props,
    /// The cheat-list path prompt, while open.
    #[cfg(feature = "cheat-list")]
    pub path_prompt: Option<path_prompt::Props>,
    /// The help, while open.
    pub help: Option<help::Props>,
    /// The error dialog, while open: drawn over everything else.
    pub error: Option<error_dialog::Props>,
}

impl<'a> ScannerVm<'a> {
    /// What `screen` shows now.
    pub fn new(screen: &'a ScannerScreen) -> Self {
        let focus = screen.focus();
        Self {
            expanded: screen.expanded().then_some(focus),
            process_picker: process_picker::props(screen, focus == Focus::ProcessPicker),
            scan_panel: scan_panel::props(screen, focus == Focus::ScanPanel),
            match_view: match_view::props(screen, focus == Focus::MatchView),
            #[cfg(feature = "cheat-list")]
            cheat_view: cheat_view::props(screen, focus == Focus::CheatView),
            #[cfg(feature = "hex-view")]
            hex_view: hex_view::props(screen, focus == Focus::HexView),
            status_bar: status_bar::props(screen),
            #[cfg(feature = "cheat-list")]
            path_prompt: path_prompt::props(screen),
            help: screen.help_visible().then(|| help::props(focus)),
            error: error_dialog::props(screen),
        }
    }
}
