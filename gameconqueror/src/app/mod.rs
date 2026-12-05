//! Start-up: the scanner screen from the settings, then the terminal UI over it with the real
//! ports (`tui`).

#[cfg(feature = "tui")]
pub mod tui;

use std::process::ExitCode;

use crate::screens::scanner::ScannerScreen;
use crate::settings::Settings;

/// Runs gameconqueror: the scanner screen from `settings`, attached to `settings.pid` if
/// given, then the terminal UI until the user quits.
#[cfg(feature = "tui")]
pub fn run(settings: Settings) -> ExitCode {
    let mut screen = ScannerScreen::new(&settings);
    tui::run(&mut screen, &settings)
}

/// Without the `tui` feature there is nothing to run: says so and fails.
#[cfg(not(feature = "tui"))]
pub fn run(settings: Settings) -> ExitCode {
    let _ = ScannerScreen::new(&settings);
    eprintln!("gameconqueror: built without the `tui` feature; nothing to run");
    ExitCode::FAILURE
}
