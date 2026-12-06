//! The real clock.

use std::time::Instant;

use crate::ui::Clock;

/// The system's monotonic clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct System;

impl Clock for System {
    fn now(&self) -> Instant {
        Instant::now()
    }
}
