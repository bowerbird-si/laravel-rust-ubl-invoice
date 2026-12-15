//! Decimal number formatting compatible with `NumNum\UBL\NumberFormatter`.

use crate::UblError;

/// Formats numeric values for UBL XML elements, preserving decimals or rounding to a fixed scale.
///
/// PHP equivalent: `NumNum\UBL\NumberFormatter`.
#[derive(Clone, Copy, Debug)]
pub struct NumberFormatter;

impl NumberFormatter {
    /// Formats `number` using optional fixed `decimals` and custom separators.
    ///
    /// - When `decimals` is `None` (or `Some(0)`, matching PHP's loose `$decimals == null` check),
    ///   fractional digits from the shortest decimal representation are preserved with trailing
    ///   zeros removed.
    /// - When `decimals` is `Some(d)` with `d > 0`, the value is rounded half away from zero to
    ///   `d` decimal places.
    /// - Non-finite values (`NaN`, `INFINITY`, `NEG_INFINITY`) return [`UblError::InvalidNumber`].
    ///
    /// PHP equivalent: `NumNum\UBL\NumberFormatter::format($number, $decimals, $decimalSeparator, $thousandsSeparator)`.
    ///
    /// ```
    /// use laravel_rust_ubl_invoice_core::NumberFormatter;
    ///
    /// assert_eq!(NumberFormatter::format(1.236789, Some(2), ".", "")?, "1.24");
    /// assert_eq!(NumberFormatter::format(0.1200500, None, ".", "")?, "0.12005");
    /// assert_eq!(NumberFormatter::format(1.0, None, ".", "")?, "1");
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

        let target_decimals = match decimals {
            None | Some(0) => detect_decimals(number),
            Some(d) => d.min(20),
        };

        let factor = 10_f64.powi(target_decimals as i32);
        let rounded = if target_decimals == 0 {
            number.round()
        } else {
            let scaled = number * factor;
            if scaled.is_finite() {
                scaled.round() / factor
            } else {
                number
            }
        };

        let normalized = if rounded == 0.0 { 0.0 } else { rounded };
        let raw = format!("{normalized:.target_decimals$}");

        let (neg, unsigned) = match raw.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, raw.as_str()),
        };

        let (int_part, frac_part) = match unsigned.split_once('.') {
            Some((i, f)) => (i, Some(f)),
            None => (unsigned, None),
        };

        let mut out = String::with_capacity(raw.len() + 8);
        if neg {
            out.push('-');
        }

        if thousands_separator.is_empty() {
            out.push_str(int_part);
        } else {
            let len = int_part.len();
            for (idx, ch) in int_part.chars().enumerate() {
                if idx > 0 && (len - idx).is_multiple_of(3) {
                    out.push_str(thousands_separator);
                }
                out.push(ch);
            }
        }

        if let Some(frac) = frac_part {
            out.push_str(decimal_separator);
            out.push_str(frac);
        }

        Ok(out)
    }

    /// Formats `number` with standard UBL separators (`"."` decimal, no thousands separator).
    ///
    /// PHP equivalent: `NumNum\UBL\NumberFormatter::format($number, $decimals)`.
    pub fn format_default(number: f64, decimals: Option<usize>) -> Result<String, UblError> {
        Self::format(number, decimals, ".", "")
    }
}

fn detect_decimals(number: f64) -> usize {
    let normalized = if number == 0.0 { 0.0 } else { number };
    let s = format!("{normalized}");
    match s.split_once('.') {
        Some((_, frac)) => frac.trim_end_matches('0').len(),
        None => 0,
    }
}
