use scanmem_core::value::ByteOrWildcard;

use super::*;

fn number(text: &str) -> UserValue {
    UserValue::Number(value::parse_number(text).unwrap())
}

#[test]
fn a_number_for_a_comparison() {
    let scan = expr(ScanDataType::Integer32, MatchType::GreaterThan, " 42 ").unwrap();
    assert_eq!(scan.criterion, ScanCriterion::Value(number("42")));
    assert_eq!(scan.match_type, MatchType::GreaterThan);
}

#[test]
fn no_value_for_a_comparison_with_the_previous_scan() {
    let scan = expr(ScanDataType::AnyNumber, MatchType::Increased, "").unwrap();
    assert_eq!(scan.criterion, ScanCriterion::None);
    assert_eq!(
        expr(ScanDataType::AnyNumber, MatchType::Changed, "3"),
        Err(ExprError::NoValueExpected)
    );
}

#[test]
fn two_bounds_for_a_range() {
    let scan = expr(ScanDataType::Float64, MatchType::Range, "1.5 2").unwrap();
    let ScanCriterion::Range(low, high) = scan.criterion else {
        panic!("{:?}", scan.criterion);
    };
    assert_eq!((low.f64, high.f64), (Some(1.5), Some(2.0)));
    for bad in ["1", "1 2 3", ""] {
        assert_eq!(
            expr(ScanDataType::Float64, MatchType::Range, bad),
            Err(ExprError::RangeBounds)
        );
    }
}

#[test]
fn one_value_where_one_is_needed() {
    assert_eq!(
        expr(ScanDataType::Integer8, MatchType::EqualTo, "  "),
        Err(ExprError::MissingValue)
    );
    assert_eq!(
        expr(ScanDataType::Integer8, MatchType::EqualTo, "1 2"),
        Err(ExprError::TooManyValues)
    );
    assert!(matches!(
        expr(ScanDataType::Integer8, MatchType::EqualTo, "x"),
        Err(ExprError::Value(_))
    ));
}

#[test]
fn bytes_and_strings_match_equal_values_only() {
    let scan = expr(ScanDataType::ByteArray, MatchType::EqualTo, "de ?? ad").unwrap();
    assert_eq!(
        scan.criterion,
        ScanCriterion::Value(UserValue::Bytes(vec![
            ByteOrWildcard::Fixed(0xde),
            ByteOrWildcard::Wildcard,
            ByteOrWildcard::Fixed(0xad),
        ]))
    );
    let scan = expr(ScanDataType::String, MatchType::EqualTo, " two  words ").unwrap();
    assert_eq!(
        scan.criterion,
        ScanCriterion::Value(value::parse_string("two  words"))
    );
    assert_eq!(
        expr(ScanDataType::String, MatchType::EqualTo, ""),
        Err(ExprError::MissingString)
    );
    assert_eq!(
        expr(ScanDataType::ByteArray, MatchType::NotEqualTo, "de"),
        Err(ExprError::OnlyEqualTo)
    );
}
