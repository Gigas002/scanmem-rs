//! A scan expression from what the user chose and typed: the data type, the match type and
//! the value text.

use scanmem_core::scanroutines::{MatchType, ScanDataType};
use scanmem_core::session::{ScanCriterion, ScanExpr};
use scanmem_core::value::{self, UserValue, ValueParseError};
use thiserror::Error;

#[cfg(test)]
mod tests;

/// Why the value text doesn't make a scan with that data type and match type. Frontends say
/// it in their own words.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ExprError {
    /// Byte-array and string scans compare for equality only.
    #[error("byte and string scans only match values equal to the one given")]
    OnlyEqualTo,
    /// A string scan without a string.
    #[error("a string scan needs a string")]
    MissingString,
    /// The match type compares with the previous scan, but a value was given.
    #[error("this match type takes no value")]
    NoValueExpected,
    /// A range without exactly two bounds.
    #[error("a range needs a low and a high bound")]
    RangeBounds,
    /// No value where the match type needs one.
    #[error("this match type needs a value")]
    MissingValue,
    /// More than one value where the match type needs one.
    #[error("this match type takes one value")]
    TooManyValues,
    /// The value isn't a number, or a byte pattern.
    #[error(transparent)]
    Value(#[from] ValueParseError),
}

/// The scan for `data_type` and `match_type` with `value`, the text typed (trimmed here): a
/// byte pattern (`de ad ?? ef`) or a string for those data types, else nothing, one number
/// or two bounds, as the match type needs.
///
/// # Errors
///
/// [`ExprError`]: the value doesn't fit the data type and match type.
pub fn expr(
    data_type: ScanDataType,
    match_type: MatchType,
    value: &str,
) -> Result<ScanExpr, ExprError> {
    let value = value.trim();
    if matches!(data_type, ScanDataType::ByteArray | ScanDataType::String) {
        if match_type != MatchType::EqualTo {
            return Err(ExprError::OnlyEqualTo);
        }
        let criterion = if data_type == ScanDataType::ByteArray {
            ScanCriterion::Value(UserValue::Bytes(value::parse_bytearray(
                value.split_whitespace(),
            )?))
        } else if value.is_empty() {
            return Err(ExprError::MissingString);
        } else {
            ScanCriterion::Value(value::parse_string(value))
        };
        return Ok(ScanExpr {
            data_type,
            match_type,
            criterion,
        });
    }

    let tokens: Vec<&str> = value.split_whitespace().collect();
    let criterion = match match_type {
        MatchType::Any
        | MatchType::Update
        | MatchType::NotChanged
        | MatchType::Changed
        | MatchType::Increased
        | MatchType::Decreased => match tokens.as_slice() {
            [] => ScanCriterion::None,
            _ => return Err(ExprError::NoValueExpected),
        },
        MatchType::Range => match tokens.as_slice() {
            [low, high] => {
                ScanCriterion::Range(value::parse_number(low)?, value::parse_number(high)?)
            }
            _ => return Err(ExprError::RangeBounds),
        },
        MatchType::EqualTo
        | MatchType::NotEqualTo
        | MatchType::GreaterThan
        | MatchType::LessThan
        | MatchType::IncreasedBy
        | MatchType::DecreasedBy => match tokens.as_slice() {
            [] => return Err(ExprError::MissingValue),
            [number] => ScanCriterion::Value(UserValue::Number(value::parse_number(number)?)),
            _ => return Err(ExprError::TooManyValues),
        },
    };
    Ok(ScanExpr {
        data_type,
        match_type,
        criterion,
    })
}
