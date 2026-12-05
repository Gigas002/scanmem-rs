//! Resolves the user's (optional) `theme.toml` — plain color strings carried unparsed through
//! `settings::Settings` — into the concrete `ratatui::style::Style`s every panel renders with.
//! The only place `ratatui::style::Color` parsing happens, so `config/`/`settings/` stay
//! toolkit-independent. Also folds in `NO_COLOR` handling: once [`resolve`] returns, every
//! `Style` on it is already `NO_COLOR`-appropriate, so panels never check it themselves.

use std::io::IsTerminal;
#[cfg(feature = "config")]
use std::str::FromStr;
use std::sync::OnceLock;

#[cfg(feature = "config")]
use ratatui::style::{Color, Style};
pub(crate) use scanmem_tui_ui::tokens::theme::Theme;
use thiserror::Error;

#[cfg(feature = "config")]
use crate::theme::FileTheme;

/// Failure parsing a `theme.toml` color string — `field` is the `theme.toml` key it came from.
#[derive(Debug, Error, PartialEq, Eq)]
#[error(
    "invalid color {value:?} for theme.{field} (expected a name like \"cyan\"/\"light red\", \
     \"#rrggbb\" hex, or a 0-255 palette index)"
)]
pub struct ThemeError {
    field: &'static str,
    value: String,
}

/// Resolves the final `Theme`: [`Theme::default`], overridden field-by-field by `file` (if
/// given — absent fields keep the default), then stripped of every `Color` (keeping
/// structural modifiers like `BOLD`/`REVERSED`, which work on monochrome terminals too) when
/// [`color_enabled`] is `false`.
#[cfg(feature = "config")]
pub(crate) fn resolve(file: Option<&FileTheme>) -> Result<Theme, ThemeError> {
    resolve_with_color(file, color_enabled())
}

/// [`resolve`] with the color-vs-`NO_COLOR` decision passed in explicitly instead of
/// read live from [`color_enabled`] — the seam that makes both branches deterministically
/// testable regardless of whether the test process's `stdout` happens to be a real terminal.
#[cfg(feature = "config")]
pub(super) fn resolve_with_color(
    file: Option<&FileTheme>,
    use_color: bool,
) -> Result<Theme, ThemeError> {
    let mut theme = Theme::default();

    if let Some(file) = file {
        if let Some(v) = &file.focused_border {
            theme.focused_border = theme.focused_border.fg(parse_color("focused-border", v)?);
        }
        if let Some(v) = &file.status_bar_fg {
            theme.status_bar = theme.status_bar.fg(parse_color("status-bar-fg", v)?);
        }
        if let Some(v) = &file.status_bar_bg {
            theme.status_bar = theme.status_bar.bg(parse_color("status-bar-bg", v)?);
        }
        if let Some(v) = &file.status_bar_attached_fg {
            theme.status_bar_attached = theme
                .status_bar_attached
                .fg(parse_color("status-bar-attached-fg", v)?);
        }
        if let Some(v) = &file.status_bar_attached_bg {
            theme.status_bar_attached = theme
                .status_bar_attached
                .bg(parse_color("status-bar-attached-bg", v)?);
        }
        if let Some(v) = &file.status_bar_error_fg {
            theme.status_bar_error = theme
                .status_bar_error
                .fg(parse_color("status-bar-error-fg", v)?);
        }
        if let Some(v) = &file.status_bar_error_bg {
            theme.status_bar_error = theme
                .status_bar_error
                .bg(parse_color("status-bar-error-bg", v)?);
        }
        if let Some(v) = &file.scan_progress {
            theme.scan_progress = theme.scan_progress.fg(parse_color("scan-progress", v)?);
        }
        if let Some(v) = &file.selection {
            // An explicit color replaces the default reverse-video convention outright,
            // rather than layering a background under it.
            theme.selection = Style::default().bg(parse_color("selection", v)?);
        }
        if let Some(v) = &file.match_changed {
            theme.match_changed = theme.match_changed.fg(parse_color("match-changed", v)?);
        }
        if let Some(v) = &file.frozen {
            theme.frozen = theme.frozen.fg(parse_color("frozen", v)?);
        }
    }

    if !use_color {
        theme = theme.monochrome();
    }

    Ok(theme)
}

/// Same as the `config`-feature [`resolve`], minus reading a theme file (there is
/// none to read without `config`) — still applies [`color_enabled`].
#[cfg(not(feature = "config"))]
pub(crate) fn resolve() -> Result<Theme, ThemeError> {
    Ok(resolve_with_color(color_enabled()))
}

/// See the `config`-feature [`resolve_with_color`] — same testable seam.
#[cfg(not(feature = "config"))]
pub(super) fn resolve_with_color(use_color: bool) -> Theme {
    let mut theme = Theme::default();
    if !use_color {
        theme = theme.monochrome();
    }
    theme
}

#[cfg(feature = "config")]
fn parse_color(field: &'static str, value: &str) -> Result<Color, ThemeError> {
    Color::from_str(value).map_err(|_| ThemeError {
        field,
        value: value.to_owned(),
    })
}

/// Whether `ui/` should use ANSI colors, honoring `NO_COLOR` — the same convention (and the same
/// `NO_COLOR`-then-`IsTerminal` check) as `scanmem`'s CLI `commands::formatter::color_enabled`,
/// reused here rather than inventing a second color-detection policy. `stdout` is the relevant
/// stream since that's what `CrosstermBackend` renders to.
fn color_enabled() -> bool {
    std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal()
}

static THEME: OnceLock<Theme> = OnceLock::new();

/// Stores `theme` as the process-wide resolved theme — called exactly once, in `ui::run`, before
/// the first frame renders.
pub(crate) fn init(theme: Theme) {
    let _ = THEME.set(theme);
}

/// The process-wide resolved theme, set by [`init`]. Every panel reads styling through this
/// rather than threading a `&Theme` through every render function's signature.
pub(crate) fn theme() -> &'static Theme {
    THEME.get_or_init(Theme::default)
}
