//! The scanner screen's widgets: each a `Props` (what it shows, as plain values or borrowed
//! slices), `props(screen, ...)` building it from the screen, and `render(props, theme, area,
//! buf)` drawing it with the design system.

#[cfg(feature = "cheat-list")]
pub mod cheat_view;
pub mod error_dialog;
pub mod help;
#[cfg(feature = "hex-view")]
pub mod hex_view;
pub mod match_view;
#[cfg(feature = "cheat-list")]
pub mod path_prompt;
pub mod process_picker;
pub mod scan_panel;
pub mod status_bar;
