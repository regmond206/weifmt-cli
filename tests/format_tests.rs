use wei_formatter::{format_wei, format_wei_with, parse_wei, ParseWeiError, WEI_PER_ETHER};

#[test]
fn formats_zero() {
    assert_eq!(format_wei(0), "0");
}

#[test]
fn formats_one_ether() {
    assert_eq!(format_wei(WEI_PER_ETHER), "1");
}

#[test]
fn formats_fractional_ether() {
    assert_eq!(format_wei(1_234_500_000_000_000_000), "1.2345");
}

#[test]
fn formats_single_wei() {
    assert_eq!(format_wei(1), "0.000000000000000001");
}

#[test]
fn keeps_trailing_zeroes_when_asked() {
    assert_eq!(format_wei_with(1, false), "0.000000000000000001");
    assert_eq!(format_wei_with(1_200_000_000_000_000_000, false), "1.200000000000000000");
}

#[test]
fn parses_plain_and_padded_values() {
    assert_eq!(parse_wei("42").unwrap(), 42);
    assert_eq!(parse_wei("00042").unwrap(), 42);
}

#[test]
fn rejects_bad_input() {
    assert_eq!(parse_wei(""), Err(ParseWeiError::Empty));
    assert_eq!(parse_wei("12x"), Err(ParseWeiError::InvalidDigit('x')));
    assert_eq!(parse_wei("-1"), Err(ParseWeiError::InvalidDigit('-')));
}
