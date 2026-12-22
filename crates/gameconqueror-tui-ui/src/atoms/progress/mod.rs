//! Progress as a ratio.

#[cfg(test)]
mod tests;

/// `done / total`, clamped to `0.0..=1.0`, and `0.0` while `total` is 0 (a job that hasn't
/// measured its work yet). `ratatui`'s `Gauge::ratio` panics outside that range.
pub fn ratio(done: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        (done as f64 / total as f64).min(1.0)
    }
}
