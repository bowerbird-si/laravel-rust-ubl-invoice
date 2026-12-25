//! Decimal number formatting compatible with `NumNum\UBL\NumberFormatter`.
//!
//! PHP prints a float: `number_format()` rounds the binary double, and without a fixed scale the
//! number of digits after the point is counted on the 14 significant digits of `(string) $number`.
//! The port rounds the exact decimal half away from zero and, without a fixed scale, writes the digits
//! the value has. Both give the same text for every amount whose digits a float holds as they were
//! written (up to 14 significant digits), so `1.005` with two decimals is `1.01` in both. Where PHP
//! prints the binary double's own digits, the result differs, and the README names it.

use crate::Decimal;

/// Formats numeric values for UBL XML elements, preserving decimals or rounding to a fixed scale.
///
/// PHP equivalent: `NumNum\UBL\NumberFormatter`.
#[derive(Clone, Copy, Debug)]
pub struct NumberFormatter;

impl NumberFormatter {
    /// Formats `value` using an optional fixed `decimals` and custom separators.
    ///
    /// - When `decimals` is `None` or `Some(0)` (PHP's loose `$decimals == null` check), the value is
    ///   written with the digits it has.
    /// - A positive `decimals` rounds the value half away from zero to that many places.
    /// - A negative `decimals` rounds it half away from zero to a multiple of a power of ten
    ///   (`Some(-1)` rounds `15` to `20`), and no fraction is written.
    /// - The digits before the point are grouped in threes with `thousands_separator`, and
    ///   `decimal_separator` is written before the fraction when there is one.
    /// - A negative value that rounds to zero is written without its sign, as PHP's
    ///   `number_format(-0.004, 2)` is.
    ///
    /// The result is as long as the digits of `value` plus `decimals`. A value that was read from a
    /// document has no more digits than the document's text, and the generator asks for at most two
    /// places or for the digits the value has.
    ///
    /// PHP equivalent: `NumNum\UBL\NumberFormatter::format($number, $decimals, $decimalSeparator, $thousandsSeparator)`.
    ///
    /// ```
    /// use laravel_rust_ubl_invoice_core::{Decimal, NumberFormatter};
    ///
    /// assert_eq!(NumberFormatter::format(&Decimal::parse("1.236789")?, Some(2), ".", ""), "1.24");
    /// assert_eq!(NumberFormatter::format(&Decimal::parse("1.005")?, Some(2), ".", ""), "1.01");
    /// assert_eq!(NumberFormatter::format(&Decimal::parse("1.50")?, None, ".", ""), "1.5");
    /// assert_eq!(NumberFormatter::format(&Decimal::parse("1234.5")?, Some(2), ",", "."), "1.234,50");
    /// assert_eq!(NumberFormatter::format(&Decimal::parse("15")?, Some(-1), ".", ""), "20");
    /// # Ok::<(), laravel_rust_ubl_invoice_core::UblError>(())
    /// ```
    #[must_use]
    pub fn format(
        value: &Decimal,
        decimals: Option<i32>,
        decimal_separator: &str,
        thousands_separator: &str,
    ) -> String {
        let decimals = match decimals {
            None | Some(0) => i32::try_from(value.scale()).unwrap_or(i32::MAX),
            Some(decimals) => decimals,
        };
        match usize::try_from(decimals) {
            Ok(decimals) => format_rounded(value, decimals, decimal_separator, thousands_separator),
            Err(_) => format_to_tens(value, decimals.unsigned_abs(), thousands_separator),
        }
    }

    /// Formats `value` with standard UBL separators (`.` decimal, no thousands separator).
    ///
    /// PHP equivalent: `NumNum\UBL\NumberFormatter::format($number, $decimals)`.
    #[must_use]
    pub fn format_default(value: &Decimal, decimals: Option<i32>) -> String {
        Self::format(value, decimals, ".", "")
    }
}

/// PHP's `number_format($number, $decimals, $decimal_separator, $thousands_separator)` for the
/// digits of `value`: exactly `decimals` digits after the point, the rest grouped in threes.
fn format_rounded(
    value: &Decimal,
    decimals: usize,
    decimal_separator: &str,
    thousands_separator: &str,
) -> String {
    let (integer, fraction, negative) = rounded_digits(value, decimals);
    let mut out = grouped(&integer, negative, thousands_separator);
    if decimals > 0 {
        out.push_str(decimal_separator);
        for digit in &fraction {
            out.push(char::from(*digit));
        }
    }
    out
}

/// PHP's `number_format($number, -$places)`: `value` rounded half away from zero to a multiple of
/// `10^places`, without a fraction.
fn format_to_tens(value: &Decimal, places: u32, thousands_separator: &str) -> String {
    let places = places as usize;
    let integer = value.integer_digits().as_bytes();
    // Zeros in front leave one digit when the value has fewer digits than the power of ten.
    let mut digits = vec![b'0'; places + 1];
    digits.extend_from_slice(integer);
    let cut = digits.len() - places;
    let round_up = digits
        .get(cut)
        .or_else(|| value.fraction_digits().as_bytes().first())
        .is_some_and(|digit| *digit >= b'5');
    digits.truncate(cut);
    if round_up {
        increment(&mut digits);
    }
    while digits.len() > 1 && digits[0] == b'0' {
        digits.remove(0);
    }
    // A value that rounds to zero is `0`, without the zeros of the power of ten.
    if digits.iter().all(|digit| *digit == b'0') {
        digits.truncate(1);
    } else {
        digits.resize(digits.len() + places, b'0');
    }
    grouped(
        &digits,
        value.is_negative() && digits.iter().any(|digit| *digit != b'0'),
        thousands_separator,
    )
}

/// The digits of `value` rounded half away from zero to `decimals` places: those before the point,
/// exactly `decimals` after it, and whether a negative sign stays (it does not when the value rounds
/// to zero).
fn rounded_digits(value: &Decimal, decimals: usize) -> (Vec<u8>, Vec<u8>, bool) {
    let fraction = value.fraction_digits().as_bytes();
    let (kept, round_up) = match fraction.get(..decimals) {
        Some(kept) => (kept, fraction.get(decimals).is_some_and(|digit| *digit >= b'5')),
        None => (fraction, false),
    };
    // The digits before the point and those that stay after it form one whole number, so that rounding
    // `1.005` up carries into the second decimal place and not into the integer part.
    let mut digits = Vec::with_capacity(value.integer_digits().len() + decimals.max(kept.len()));
    digits.extend_from_slice(value.integer_digits().as_bytes());
    digits.extend_from_slice(kept);
    if round_up {
        increment(&mut digits);
    }
    // A value that has fewer digits after the point than asked for is padded, never rounded up.
    digits.resize(digits.len() + decimals.saturating_sub(kept.len()), b'0');
    let negative = value.is_negative() && digits.iter().any(|digit| *digit != b'0');
    let (integer, fraction) = digits.split_at(digits.len() - decimals);
    (integer.to_vec(), fraction.to_vec(), negative)
}

/// Adds one to a number written as digits.
fn increment(digits: &mut Vec<u8>) {
    let mut overflow = true;
    for digit in digits.iter_mut().rev() {
        if *digit == b'9' {
            *digit = b'0';
        } else {
            *digit += 1;
            overflow = false;
            break;
        }
    }
    if overflow {
        digits.insert(0, b'1');
    }
}

/// The digits of a whole number with its sign, grouped in threes.
fn grouped(integer: &[u8], negative: bool, thousands_separator: &str) -> String {
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    let length = integer.len();
    for (index, digit) in integer.iter().enumerate() {
        if index > 0 && (length - index).is_multiple_of(3) {
            out.push_str(thousands_separator);
        }
        out.push(char::from(*digit));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::NumberFormatter;
    use crate::Decimal;

    fn format(
        text: &str,
        decimals: Option<i32>,
        decimal_separator: &str,
        thousands_separator: &str,
    ) -> String {
        NumberFormatter::format(
            &Decimal::parse(text).expect("a decimal"),
            decimals,
            decimal_separator,
            thousands_separator,
        )
    }

    #[test]
    fn a_half_rounds_away_from_zero_exactly() {
        let cases = [
            ("1.005", 2, "1.01"),
            ("-1.005", 2, "-1.01"),
            ("2.675", 2, "2.68"),
            ("0.125", 2, "0.13"),
            ("9.995", 2, "10.00"),
            ("999.95", 1, "1000.0"),
            ("0.0500001", 1, "0.1"),
            ("0.0499999", 1, "0.0"),
            ("12345678901234567890.125", 2, "12345678901234567890.13"),
            (
                "0.1000000000000000055511151231257827",
                20,
                "0.10000000000000000555",
            ),
        ];
        for (text, decimals, expected) in cases {
            assert_eq!(
                format(text, Some(decimals), ".", ""),
                expected,
                "{text} at {decimals}"
            );
        }
    }

    #[test]
    fn a_negative_count_rounds_to_a_power_of_ten() {
        let cases = [
            ("15", -1, "20"),
            ("14", -1, "10"),
            ("4", -1, "0"),
            ("5", -1, "10"),
            ("50", -2, "100"),
            ("40", -2, "0"),
            ("1234", -1, "1230"),
            ("1234", -3, "1000"),
            ("950", -2, "1000"),
            ("995", -2, "1000"),
            ("999999", -3, "1,000,000"),
            ("-15", -1, "-20"),
            ("-14", -1, "-10"),
            ("1250.5", -2, "1,300"),
            ("0", -1, "0"),
            ("10", -2, "0"),
            ("-1", -1, "0"),
        ];
        for (text, decimals, expected) in cases {
            let separator = if expected.contains(',') { "," } else { "" };
            assert_eq!(
                format(text, Some(decimals), ".", separator),
                expected,
                "{text} at {decimals}"
            );
        }
    }

    #[test]
    fn a_value_that_rounds_to_zero_loses_its_sign() {
        assert_eq!(format("-0.004", Some(2), ".", ""), "0.00");
        assert_eq!(format("-0.04", Some(1), ".", ""), "0.0");
        assert_eq!(format("-0.06", Some(1), ".", ""), "-0.1");
        assert_eq!(format("-0.001", None, ".", ""), "-0.001");
        assert_eq!(format("-0.000", Some(2), ".", ""), "0.00");
        assert_eq!(format("-4", Some(-1), ".", ""), "0");
    }

    #[test]
    fn without_a_scale_the_digits_stay() {
        assert_eq!(format("1.5", None, ".", ""), "1.5");
        assert_eq!(format("1.5", Some(0), ".", ""), "1.5");
        assert_eq!(format("100", None, ".", ""), "100");
        assert_eq!(format("1.2300", None, ".", ""), "1.23");
        assert_eq!(format("-0.12005", None, ".", ""), "-0.12005");
        assert_eq!(
            format(
                "123456789012345678901234567890.1234567890123456789",
                None,
                ".",
                ""
            ),
            "123456789012345678901234567890.1234567890123456789"
        );
    }

    #[test]
    fn separators_group_in_threes() {
        assert_eq!(format("1234.5", Some(2), ",", "."), "1.234,50");
        assert_eq!(format("1234567.891", Some(2), ".", ","), "1,234,567.89");
        assert_eq!(format("123456789", Some(2), ".", "'"), "123'456'789.00");
        assert_eq!(format("999.995", Some(2), ".", " "), "1 000.00");
        assert_eq!(format("1000.5", Some(1), "", ""), "10005");
        assert_eq!(format("-1234.5", Some(2), ".", ","), "-1,234.50");
        // Zero asks for the digits the value has, as in PHP, and does not round to a whole number.
        assert_eq!(format("1000", Some(0), ".", ","), "1,000");
    }
}
