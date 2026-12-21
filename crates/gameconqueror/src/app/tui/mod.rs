//! The terminal UI's start-up: the theme, the terminal, then the loop over the real ports.

pub mod clock;
pub mod terminal;
pub mod theme;

use std::process::ExitCode;
use std::time::Duration;

use crate::screens::scanner::{Msg, ScannerScreen, update};
use crate::settings::Settings;
use crate::ui::{self, Ports};

/// Runs the terminal UI over `screen` until the user quits: lists the processes, resolves the
/// theme from `settings`, takes over the terminal and gives it back on the way out (a panic
/// included).
pub fn run(screen: &mut ScannerScreen, settings: &Settings) -> ExitCode {
    terminal::install_panic_hook();
    update(screen, Msg::RefreshProcessList);

    #[cfg(feature = "config")]
    let resolved_theme = theme::resolve(Some(&settings.theme));
    #[cfg(not(feature = "config"))]
    let resolved_theme = theme::resolve();
    let resolved_theme = match resolved_theme {
        Ok(resolved) => resolved,
        Err(err) => {
            eprintln!("gameconqueror: {err}");
            return ExitCode::FAILURE;
        }
    };

    let guard = match terminal::Guard::enter() {
        Ok(guard) => guard,
        Err(err) => {
            eprintln!("gameconqueror: failed to initialize terminal: {err}");
            return ExitCode::FAILURE;
        }
    };

    let result = terminal::Crossterm::new(resolved_theme).and_then(|mut terminal| {
        let ports = Ports {
            terminal: &mut terminal,
            clock: &clock::System,
        };
        ui::run(
            screen,
            ports,
            Duration::from_millis(settings.poll_interval_ms),
        )
    });
    drop(guard);

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("gameconqueror: {err}");
            ExitCode::FAILURE
        }
    }
}
