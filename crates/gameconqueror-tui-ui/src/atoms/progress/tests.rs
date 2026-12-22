use super::*;

#[test]
fn the_ratio_stays_within_zero_and_one() {
    assert_eq!(ratio(0, 0), 0.0);
    assert_eq!(ratio(5, 0), 0.0);
    assert_eq!(ratio(1, 4), 0.25);
    assert_eq!(ratio(9, 4), 1.0);
}
