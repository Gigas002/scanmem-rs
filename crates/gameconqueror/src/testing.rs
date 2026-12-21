//! Test helpers: fakes for the loop's ports, and reading a drawn buffer back as text.

use std::cell::Cell;
use std::collections::VecDeque;
use std::io;
use std::rc::Rc;
use std::time::{Duration, Instant};

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyEvent;

use crate::screens::scanner::ScannerScreen;
use crate::ui::{Clock, Terminal};

/// Each row of `buf`, as text.
pub(crate) fn lines(buf: &Buffer) -> Vec<String> {
    (0..buf.area.height)
        .map(|y| {
            (0..buf.area.width)
                .map(|x| buf[(buf.area.x + x, buf.area.y + y)].symbol())
                .collect()
        })
        .collect()
}

/// `buf` as one string, rows joined by newlines.
pub(crate) fn text(buf: &Buffer) -> String {
    lines(buf).join("\n")
}

/// A clock that moves only when told.
#[derive(Debug, Clone)]
pub(crate) struct FakeClock {
    now: Rc<Cell<Instant>>,
}

impl FakeClock {
    /// A clock at an arbitrary instant.
    pub(crate) fn new() -> Self {
        Self {
            now: Rc::new(Cell::new(Instant::now())),
        }
    }

    /// Moves it forward by `by`.
    pub(crate) fn advance(&self, by: Duration) {
        self.now.set(self.now.get() + by);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Instant {
        self.now.get()
    }
}

/// A terminal that plays a script: each turn, the time that passes while waiting (moving the
/// shared [`FakeClock`]) and the key pressed, if any. It counts the draws and records each wait
/// it was asked for; running out of script fails the test.
#[derive(Debug)]
pub(crate) struct ScriptedTerminal {
    clock: FakeClock,
    /// What is left to play.
    pub(crate) script: VecDeque<(Duration, Option<KeyEvent>)>,
    /// How many times the screen was drawn.
    pub(crate) draws: usize,
    /// Each timeout `poll_key` was given.
    pub(crate) timeouts: Vec<Duration>,
    /// Makes `draw` fail with `BrokenPipe`.
    pub(crate) fail_draw: bool,
}

impl ScriptedTerminal {
    /// A terminal playing `script` on `clock`.
    pub(crate) fn new(
        clock: &FakeClock,
        script: impl IntoIterator<Item = (Duration, Option<KeyEvent>)>,
    ) -> Self {
        Self {
            clock: clock.clone(),
            script: script.into_iter().collect(),
            draws: 0,
            timeouts: Vec::new(),
            fail_draw: false,
        }
    }
}

impl Terminal for ScriptedTerminal {
    fn draw(&mut self, _screen: &ScannerScreen) -> io::Result<()> {
        if self.fail_draw {
            return Err(io::Error::from(io::ErrorKind::BrokenPipe));
        }
        self.draws += 1;
        Ok(())
    }

    fn poll_key(&mut self, timeout: Duration) -> io::Result<Option<KeyEvent>> {
        self.timeouts.push(timeout);
        let (elapsed, key) = self
            .script
            .pop_front()
            .expect("the loop asked for more keys than the script has");
        self.clock.advance(elapsed);
        Ok(key)
    }
}
