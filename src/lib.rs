//! Exact formatting helpers for unsigned wei amounts.
//!
//! The crate deliberately uses integer arithmetic only. A wei value is kept as
//! `u128`, and the decimal ether representation is built by splitting that
//! integer at 18 decimal places.

use std::fmt;

/// Number of wei in one ether.
pub const WEI_PER_ETHER: u128 = 1_000_000_000_000_000_000;

/// Errors returned while parsing a decimal wei string.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseWeiError {
    /// The input was empty.
    Empty,
    /// A character was not an ASCII digit.
    InvalidDigit(char),
    /// The number did not fit into `u128`.
    Overflow,
}

impl fmt::Display for ParseWeiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "wei amount is empty"),
            Self::InvalidDigit(ch) => write!(f, "invalid character in wei amount: {ch:?}"),
            Self::Overflow => write!(f, "wei amount is too large for u128"),
        }
    }
}

impl std::error::Error for ParseWeiError {}

/// Parse an unsigned decimal wei string into an integer.
///
/// Leading zeroes are accepted. Signs, spaces, underscores, and decimal points
/// are rejected so the CLI has one predictable input format.
pub fn parse_wei(input: &str) -> Result<u128, ParseWeiError> {
    if input.is_empty() {
        return Err(ParseWeiError::Empty);
    }

    let mut value = 0u128;
    for ch in input.chars() {
        let digit = ch.to_digit(10).ok_or(ParseWeiError::InvalidDigit(ch))?;
        value = value
            .checked_mul(10)
            .ok_or(ParseWeiError::Overflow)?
            .checked_add(u128::from(digit))
            .ok_or(ParseWeiError::Overflow)?;
    }
    Ok(value)
}

/// Format a wei amount as an ether string, trimming trailing fractional zeroes.
pub fn format_wei(wei: u128) -> String {
    format_wei_with(wei, true)
}

/// Format a wei amount as an ether string.
///
/// When `trim` is true, trailing zeroes in the fractional part are removed.
/// When it is false, exactly 18 decimal places are printed.
pub fn format_wei_with(wei: u128, trim: bool) -> String {
    let whole = wei / WEI_PER_ETHER;
    let fraction = wei % WEI_PER_ETHER;
    if fraction == 0 {
        return whole.to_string();
    }

    let padded = format!("{fraction:018}");
    let fractional = if trim {
        padded.trim_end_matches('0')
    } else {
        padded.as_str()
    };
    format!("{whole}.{fractional}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_is_plain_zero() {
        assert_eq!(format_wei(0), "0");
    }

    #[test]
    fn whole_ether_has_no_decimal_point() {
        assert_eq!(format_wei(WEI_PER_ETHER), "1");
    }

    #[test]
    fn trims_fractional_zeroes() {
        assert_eq!(format_wei(1_234_500_000_000_000_000), "1.2345");
    }

    #[test]
    fn can_keep_all_decimals() {
        assert_eq!(format_wei_with(1, false), "0.000000000000000001");
    }

    #[test]
    fn parses_leading_zeroes() {
        assert_eq!(parse_wei("00042").unwrap(), 42);
    }

    #[test]
    fn rejects_empty_input() {
        assert_eq!(parse_wei(""), Err(ParseWeiError::Empty));
    }

    #[test]
    fn rejects_non_digits() {
        assert_eq!(parse_wei("12x"), Err(ParseWeiError::InvalidDigit('x')));
    }
}
