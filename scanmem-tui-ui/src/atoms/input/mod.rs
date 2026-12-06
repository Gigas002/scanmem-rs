//! A field being typed.

#[cfg(test)]
mod tests;

/// `text` with a trailing `_` cursor while it is being edited, as is otherwise.
pub fn with_cursor(text: &str, editing: bool) -> String {
    if editing {
        format!("{text}_")
    } else {
        text.to_owned()
    }
}
