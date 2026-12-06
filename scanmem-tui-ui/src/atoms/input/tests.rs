use super::*;

#[test]
fn the_cursor_shows_only_while_editing() {
    assert_eq!(with_cursor("42", true), "42_");
    assert_eq!(with_cursor("42", false), "42");
    assert_eq!(with_cursor("", true), "_");
}
