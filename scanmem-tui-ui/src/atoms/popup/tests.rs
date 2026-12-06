use super::*;

#[test]
fn a_popup_sits_in_the_middle() {
    let area = Rect::new(10, 5, 100, 40);
    assert_eq!(centered_pct(area, 60, 30), Rect::new(30, 19, 60, 12));
    assert_eq!(centered(area, 60, 3), Rect::new(30, 23, 60, 3));
}

#[test]
fn a_popup_is_never_taller_than_its_area() {
    assert_eq!(
        centered(Rect::new(0, 0, 10, 2), 50, 3),
        Rect::new(2, 0, 5, 2)
    );
}
