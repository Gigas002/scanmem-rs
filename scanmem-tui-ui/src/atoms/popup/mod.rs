//! Centring a popup in an area.

use ratatui::layout::Rect;

#[cfg(test)]
mod tests;

/// A `width_pct`-wide, `height_pct`-tall `Rect` centered within `area` (percentages of it).
pub fn centered_pct(area: Rect, width_pct: u16, height_pct: u16) -> Rect {
    centered(area, width_pct, area.height * height_pct / 100)
}

/// A `width_pct`-wide (percent of `area`), `height`-row `Rect` centered within `area`,
/// never taller than it.
pub fn centered(area: Rect, width_pct: u16, height: u16) -> Rect {
    let width = area.width * width_pct / 100;
    let height = height.min(area.height);
    let x = area.x + (area.width.saturating_sub(width)) / 2;
    let y = area.y + (area.height.saturating_sub(height)) / 2;
    Rect::new(x, y, width, height)
}
