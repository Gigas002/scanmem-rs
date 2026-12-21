//! The terminal UI's loop, over two ports: the [`Terminal`] (drawing the screen, reading keys)
//! and the [`Clock`] (when the next tick is due). The real ones are in `app::tui`; tests drive
//! the loop with fakes, so no test needs a terminal or waits on time.

use std::io;
use std::time::{Duration, Instant};

use ratatui::crossterm::event::KeyEvent;

use crate::screens::scanner::{Msg, ScannerScreen, keys, update};

#[cfg(test)]
mod tests;

/// Where the screen is drawn and keys come from.
pub trait Terminal {
    /// Draws `screen`.
    ///
    /// # Errors
    ///
    /// Writing to the terminal failed.
    fn draw(&mut self, screen: &ScannerScreen) -> io::Result<()>;

    /// The next key pressed within `timeout`; `None` when none was (or another event came, such
    /// as a resize, which the next draw takes care of).
    ///
    /// # Errors
    ///
    /// Reading the terminal's events failed.
    fn poll_key(&mut self, timeout: Duration) -> io::Result<Option<KeyEvent>>;
}

/// What time it is.
pub trait Clock {
    /// Now.
    fn now(&self) -> Instant;
}

/// The loop's ports.
pub struct Ports<'a> {
    /// The terminal.
    pub terminal: &'a mut dyn Terminal,
    /// The clock.
    pub clock: &'a dyn Clock,
}

/// Runs the loop until the user quits: draws, waits for a key until the next tick is due,
/// handles it, ticks every `poll_interval` (rewriting frozen cheats), and polls a running scan
/// every turn so its progress shows while it runs.
///
/// # Errors
///
/// A port failed to draw or to read keys.
pub fn run(screen: &mut ScannerScreen, ports: Ports, poll_interval: Duration) -> io::Result<()> {
    let Ports { terminal, clock } = ports;
    let mut next_tick = clock.now() + poll_interval;
    loop {
        terminal.draw(screen)?;

        let timeout = next_tick.saturating_duration_since(clock.now());
        if let Some(key) = terminal.poll_key(timeout)? {
            keys::handle_key(screen, key);
        }

        let now = clock.now();
        if now >= next_tick {
            #[cfg(feature = "cheat-list")]
            update(screen, Msg::Tick);
            next_tick = next_tick_after(next_tick, now, poll_interval);
        }

        if screen.is_scanning() {
            update(screen, Msg::PollScan);
        }

        if screen.should_quit() {
            break;
        }
    }

    Ok(())
}

/// The tick to schedule after the one due at `due` ran at `now`: one `interval` later, or one
/// `interval` from `now` if the loop fell behind, so missed ticks aren't fired back to back.
fn next_tick_after(due: Instant, now: Instant, interval: Duration) -> Instant {
    let next = due + interval;
    if next <= now { now + interval } else { next }
}
