//! The real terminal: raw mode and the alternate screen, drawing with crossterm, and reading
//! its key events.

use std::io::{self, Stdout};
use std::time::Duration;

use gameconqueror_tui_ui::tokens::theme::Theme;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{self, Event, KeyEvent};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};

use crate::screens::scanner::view_model::ScannerVm;
use crate::screens::scanner::{ScannerScreen, view};
use crate::ui::Terminal;

#[cfg(test)]
mod tests;

/// Enters raw mode + the alternate screen on construction, restores the terminal on drop:
/// covers both clean exits and unwinding panics without leaving the terminal broken.
#[derive(Debug)]
pub struct Guard;

impl Guard {
    /// Takes over the terminal.
    ///
    /// # Errors
    ///
    /// The terminal refused raw mode or the alternate screen.
    pub fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        execute!(io::stdout(), EnterAlternateScreen)?;
        Ok(Self)
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
    }
}

/// Installs a panic hook that restores the terminal *before* the default hook prints the panic,
/// so a panic mid-render never leaves the shell in raw mode / the alternate screen. Also logs the
/// panic through `tracing`: the default hook only prints to stderr, which is easy to lose if the
/// terminal that ran gameconqueror closed before anyone read it, but `tracing`'s sink is a file
/// that survives that.
pub fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        tracing::error!(%info, "panic");
        default_hook(info);
    }));
}

/// The terminal on stdout, drawing with `theme`.
pub struct Crossterm {
    terminal: ratatui::Terminal<CrosstermBackend<Stdout>>,
    theme: Theme,
}

impl Crossterm {
    /// Draws on stdout with `theme`.
    ///
    /// # Errors
    ///
    /// The terminal's size couldn't be read.
    pub fn new(theme: Theme) -> io::Result<Self> {
        Ok(Self {
            terminal: ratatui::Terminal::new(CrosstermBackend::new(io::stdout()))?,
            theme,
        })
    }
}

impl Terminal for Crossterm {
    fn draw(&mut self, screen: &ScannerScreen) -> io::Result<()> {
        let theme = &self.theme;
        self.terminal
            .draw(|frame| view::draw(frame, &ScannerVm::new(screen), theme))?;
        Ok(())
    }

    fn poll_key(&mut self, timeout: Duration) -> io::Result<Option<KeyEvent>> {
        if event::poll(timeout)?
            && let Event::Key(key) = event::read()?
        {
            return Ok(Some(key));
        }
        Ok(None)
    }
}
