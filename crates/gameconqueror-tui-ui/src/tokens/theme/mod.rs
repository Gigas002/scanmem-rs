//! Every style the UI uses, its defaults, and its monochrome form.

use ratatui::style::{Color, Modifier, Style};

#[cfg(test)]
mod tests;

/// Every `Style` a panel might render with. Field names match `theme.toml`'s keys
/// (kebab-case on disk), which gameconqueror reads into it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    /// Border of whichever panel currently has focus.
    pub focused_border: Style,
    /// Status bar while nothing is attached (and no error is showing).
    pub status_bar: Style,
    /// Status bar while a process is attached (and no error is showing): the main "did my
    /// attach actually take" visual cue, distinct from [`Self::status_bar`].
    pub status_bar_attached: Style,
    /// Status bar while showing an error status: takes priority over both of the above
    /// regardless of attach state.
    pub status_bar_error: Style,
    /// Scan Panel's progress gauge fill.
    pub scan_progress: Style,
    /// Selected row, in every table (Process Picker, Match View, Cheat View) and the Hex View's
    /// cursor cell.
    pub selection: Style,
    /// Match View's value cell for a match whose value changed on the most recent scan/refresh.
    pub match_changed: Style,
    /// Cheat View's Frozen column for a currently-frozen cheat.
    pub frozen: Style,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            focused_border: Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
            status_bar: Style::default().fg(Color::Black).bg(Color::Gray),
            status_bar_attached: Style::default().fg(Color::Black).bg(Color::Green),
            status_bar_error: Style::default().fg(Color::White).bg(Color::Red),
            scan_progress: Style::default().fg(Color::Cyan),
            selection: Style::default().add_modifier(Modifier::REVERSED),
            match_changed: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            frozen: Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        }
    }
}

impl Theme {
    /// The same theme without colors (for `NO_COLOR`), keeping structural modifiers like
    /// `BOLD`/`REVERSED`, which work on monochrome terminals too, plus a modifier for the
    /// styles whose only difference from plain text was a color.
    pub fn monochrome(self) -> Self {
        fn strip(style: Style) -> Style {
            Style {
                fg: None,
                bg: None,
                ..style
            }
        }
        Self {
            focused_border: strip(self.focused_border),
            status_bar: strip(self.status_bar),
            status_bar_attached: strip(self.status_bar_attached).add_modifier(Modifier::BOLD),
            status_bar_error: strip(self.status_bar_error)
                .add_modifier(Modifier::REVERSED | Modifier::BOLD),
            scan_progress: strip(self.scan_progress).add_modifier(Modifier::REVERSED),
            selection: strip(self.selection).add_modifier(Modifier::REVERSED),
            match_changed: strip(self.match_changed).add_modifier(Modifier::BOLD),
            frozen: strip(self.frozen).add_modifier(Modifier::BOLD),
        }
    }

    /// A panel's border: [`Self::focused_border`] when it has focus, plain otherwise.
    pub fn border(&self, focused: bool) -> Style {
        if focused {
            self.focused_border
        } else {
            Style::default()
        }
    }
}

/// A table's header row: bold.
pub fn header() -> Style {
    Style::default().add_modifier(Modifier::BOLD)
}
