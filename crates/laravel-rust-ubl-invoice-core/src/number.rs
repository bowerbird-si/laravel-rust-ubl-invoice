//! Decimal number formatting compatible with `NumNum\UBL\NumberFormatter`.
//!
//! The steps are PHP's own, in order: the conversion of the float to a string that `(string) $number`
//! does (14 significant digits), the decimal count of `NumberFormatter::format`, and the rounding and
//! fixed formatting of `number_format()`. The arithmetic is float arithmetic wherever PHP's is, so a
//! value such as `1e23` prints the same long digits that PHP prints.

use crate::UblError;

/// The number of significant digits PHP uses when it converts a float to a string (its `precision`).
const PRECISION: usize = 14;

/// Formats numeric values for UBL XML elements, preserving decimals or rounding to a fixed scale.
///
/// PHP equivalent: `NumNum\UBL\NumberFormatter`.
#[derive(Clone, Copy, Debug)]
pub struct NumberFormatter;

impl NumberFormatter {
    /// Formats `number` using optional fixed `decimals` and custom separators.
    ///
    /// - When `decimals` is `None` (or `Some(0)`, matching PHP's loose `$decimals == null` check), the
    ///   number of decimals is counted from the string PHP would print for the value, without trailing zeros.
    /// - When `decimals` is `Some(d)` with `d > 0`, the value is rounded half away from zero to `d`
    ///   decimal places.
    /// - Non-finite values (`NaN`, `INFINITY`, `NEG_INFINITY`) return [`UblError::InvalidNumber`], where
    ///   PHP writes `NAN` or `INF`.
    ///
    /// PHP equivalent: `NumNum\UBL\NumberFormatter::format($number, $decimals, $decimalSeparator, $thousandsSeparator)`.
    ///
    /// ```
    /// use laravel_rust_ubl_invoice_core::NumberFormatter;
    ///
    /// assert_eq!(NumberFormatter::format(1.236789, Some(2), ".", "")?, "1.24");
    /// assert_eq!(NumberFormatter::format(0.1200500, None, ".", "")?, "0.12005");
    /// assert_eq!(NumberFormatter::format(1.0, None, ".", "")?, "1");
    /// assert_eq!(NumberFormatter::format(1.005, Some(2), ".", "")?, "1.01");
    /// # Ok::<(), laravel_rust_ubl_invoice_core::UblError>(())
    /// ```
    pub fn format(
        number: f64,
        decimals: Option<usize>,
        decimal_separator: &str,
        thousands_separator: &str,
    ) -> Result<String, UblError> {
        if !number.is_finite() {
            return Err(UblError::InvalidNumber);
        }

        let decimals = match decimals {
            None | Some(0) => detected_decimals(number),
            Some(d) => d,
        };

        Ok(number_format(
            number,
            decimals as i32,
            decimal_separator,
            thousands_separator,
        ))
    }

    /// Formats `number` with standard UBL separators (`"."` decimal, no thousands separator).
    ///
    /// PHP equivalent: `NumNum\UBL\NumberFormatter::format($number, $decimals)`.
    pub fn format_default(number: f64, decimals: Option<usize>) -> Result<String, UblError> {
        Self::format(number, decimals, ".", "")
    }
}

/// The number of decimals `NumberFormatter::format` counts for a value: the digits after the point of
/// `(string) $number`, without trailing zeros.
fn detected_decimals(number: f64) -> usize {
    match php_float_to_string(number).split_once('.') {
        Some((_, fraction)) => fraction.trim_end_matches('0').len(),
        None => 0,
    }
}

/// PHP's `(string) $float`: `zend_gcvt` with 14 significant digits (`zend_dtoa` mode 2, which rounds
/// half to even and drops trailing zeros).
///
/// Up to 14 significant digits are written in plain notation, and at least three zeros follow the
/// point before the first digit (`0.0001`). Outside that range the value is written as `1.0E+25`.
pub(crate) fn php_float_to_string(value: f64) -> String {
    if value == 0.0 {
        return if value.is_sign_negative() { "-0" } else { "0" }.to_owned();
    }

    let scientific = format!("{value:.13e}");
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or_default();
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let negative = mantissa.starts_with('-');
    let digits: String = mantissa
        .trim_start_matches('-')
        .chars()
        .filter(|ch| *ch != '.')
        .collect();
    let digits = digits.trim_end_matches('0');
    let decimal_point = exponent + 1;

    let mut out = String::with_capacity(24);
    if negative {
        out.push('-');
    }
    if (decimal_point >= 0 && decimal_point as usize > PRECISION) || decimal_point < -3 {
        out.push_str(&digits[..1]);
        out.push('.');
        match digits.get(1..) {
            Some(rest) if !rest.is_empty() => out.push_str(rest),
            _ => out.push('0'),
        }
        out.push('E');
        let exponent = decimal_point - 1;
        if exponent < 0 {
            out.push('-');
        } else {
            out.push('+');
        }
        out.push_str(&exponent.unsigned_abs().to_string());
    } else if decimal_point < 0 {
        out.push_str("0.");
        for _ in 0..-decimal_point {
            out.push('0');
        }
        out.push_str(digits);
    } else {
        let mut consumed = 0;
        for _ in 0..decimal_point {
            match digits.get(consumed..).and_then(|rest| rest.chars().next()) {
                Some(digit) => {
                    out.push(digit);
                    consumed += digit.len_utf8();
                }
                None => out.push('0'),
            }
        }
        if let Some(rest) = digits.get(consumed..)
            && !rest.is_empty()
        {
            if consumed == 0 {
                out.push('0');
            }
            out.push('.');
            out.push_str(rest);
        }
    }
    out
}

/// PHP's `number_format($number, $decimals, $decimal_separator, $thousands_separator)` for a float:
/// the absolute value is rounded, printed with exactly `$decimals` digits after the point (negative
/// decimals print none), and the integer part is grouped in threes. A negative value that rounds to
/// zero loses its sign.
fn number_format(number: f64, decimals: i32, decimal_separator: &str, thousands_separator: &str) -> String {
    let negative = number < 0.0;
    let magnitude = if negative { -number } else { number };
    let rounded = php_round_half_up(magnitude, decimals);
    let places = usize::try_from(decimals).unwrap_or(0);
    let fixed = if rounded == 0.0 {
        format!("{:.*}", places, 0.0)
    } else {
        format!("{rounded:.places$}")
    };
    let (integer, fraction) = fixed.split_once('.').unwrap_or((fixed.as_str(), ""));

    let mut out = String::with_capacity(fixed.len() + 8);
    if negative && rounded != 0.0 {
        out.push('-');
    }
    let length = integer.len();
    for (index, digit) in integer.char_indices() {
        if index > 0 && (length - index).is_multiple_of(3) {
            out.push_str(thousands_separator);
        }
        out.push(digit);
    }
    if decimals > 0 {
        out.push_str(decimal_separator);
        out.push_str(fraction);
    }
    out
}

/// PHP's `_php_math_round` in its half-up mode (`ext/standard/math.c`), step by step with the same
/// float operations: the value is scaled, cut at the integer, and rounded away from zero when it is at
/// least the midpoint. Because the midpoint is computed with the same scaling error as the value, a
/// literal such as `1.005` rounds up, as it does in PHP.
///
/// Values whose scaled magnitude is `1e16` or more are returned unchanged, as in PHP.
fn php_round_half_up(value: f64, places: i32) -> f64 {
    if !value.is_finite() || value == 0.0 {
        return value;
    }
    if places == 0 && value == value.trunc() {
        return value;
    }

    let exponent = pow10(places.unsigned_abs());
    let scaled = if places > 0 {
        value * exponent
    } else {
        value / exponent
    };
    let (mut integral, neighbour) = if value >= 0.0 {
        (scaled.floor(), scaled.floor() + 1.0)
    } else {
        (scaled.ceil(), scaled.ceil() - 1.0)
    };
    let restored = if places > 0 {
        neighbour / exponent
    } else {
        neighbour * exponent
    };
    if restored == value {
        integral = neighbour;
    }
    if integral.abs() >= 1e16 {
        return value;
    }

    let halfway = 0.5_f64.copysign(integral);
    let midpoint = if places > 0 {
        ((integral + halfway) / exponent).abs()
    } else {
        ((integral + halfway) * exponent).abs()
    };
    let rounded = if value.abs() >= midpoint {
        integral + 1.0_f64.copysign(integral)
    } else {
        integral
    };

    if places.unsigned_abs() < 23 {
        if places > 0 {
            rounded / exponent
        } else {
            rounded * exponent
        }
    } else {
        // PHP rounds through a string and back; the correctly rounded parse gives the same double.
        format!("{rounded:.6}e{}", -places)
            .parse::<f64>()
            .unwrap_or(value)
    }
}

/// `pow(10.0, n)` as PHP computes it: the exact powers of ten up to 10^22 come from a table.
fn pow10(power: u32) -> f64 {
    const POWERS: [f64; 23] = [
        1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16, 1e17,
        1e18, 1e19, 1e20, 1e21, 1e22,
    ];
    match POWERS.get(power as usize) {
        Some(value) => *value,
        None => 10f64.powf(f64::from(power)),
    }
}

#[cfg(test)]
mod tests {
    use super::{NumberFormatter, number_format, php_float_to_string, php_round_half_up};

    #[test]
    fn float_to_string_follows_php_precision() {
        assert_eq!(php_float_to_string(100.0), "100");
        assert_eq!(php_float_to_string(1.5), "1.5");
        assert_eq!(php_float_to_string(0.1 + 0.2), "0.3");
        assert_eq!(php_float_to_string(0.333_333_333_333_333_3), "0.33333333333333");
        assert_eq!(php_float_to_string(1e-4), "0.0001");
        assert_eq!(php_float_to_string(1e-5), "1.0E-5");
        assert_eq!(php_float_to_string(1e25), "1.0E+25");
        assert_eq!(php_float_to_string(1.5e25), "1.5E+25");
        assert_eq!(php_float_to_string(-0.0), "-0");
        assert_eq!(php_float_to_string(0.0), "0");
        assert_eq!(php_float_to_string(-123_456.789), "-123456.789");
    }

    #[test]
    fn rounding_matches_php() {
        assert_eq!(number_format(1.005, 2, ".", ""), "1.01");
        assert_eq!(number_format(2.675, 2, ".", ""), "2.68");
        assert_eq!(number_format(0.125, 2, ".", ""), "0.13");
        assert_eq!(number_format(1.25, 1, ".", ""), "1.3");
        assert_eq!(number_format(2.5, 0, ".", ""), "3");
        assert_eq!(number_format(-0.004, 2, ".", ""), "0.00");
        assert_eq!(number_format(-0.0, 2, ".", ""), "0.00");
        assert_eq!(number_format(1e23, 2, ".", ""), "99999999999999991611392.00");
        assert_eq!(number_format(1234.5, 2, ",", "."), "1.234,50");
        assert_eq!(number_format(15.0, -1, ".", ""), "20");
        assert_eq!(php_round_half_up(0.125, 2), 0.13);
    }

    #[test]
    fn detected_decimals_follow_php() {
        assert_eq!(NumberFormatter::format(1.0, None, ".", "").unwrap(), "1");
        assert_eq!(NumberFormatter::format(1.5, None, ".", "").unwrap(), "1.5");
        assert_eq!(NumberFormatter::format(0.1 + 0.2, None, ".", "").unwrap(), "0.3");
        assert_eq!(NumberFormatter::format(1e-5, None, ".", "").unwrap(), "0.0000");
        assert_eq!(NumberFormatter::format(1e-4, None, ".", "").unwrap(), "0.0001");
        assert!(NumberFormatter::format(f64::NAN, Some(2), ".", "").is_err());
    }
}
