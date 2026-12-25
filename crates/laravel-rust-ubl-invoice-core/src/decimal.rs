//! An exact decimal number: the digits of an amount, with no binary floating point.
//!
//! PHP holds every amount as a float and reads it with `floatval()`. The port keeps the digits, so
//! `0.1` is `0.1`, a half rounds away from zero exactly, and an amount keeps all the digits it was
//! given. Where PHP's floats give another result, the README names it.

use std::{borrow::Cow, cmp::Ordering, fmt, str::FromStr};

use crate::UblError;

/// An exact decimal number, such as `12.50`, `-0.005` or `1000`.
///
/// It holds digits only: no binary float, no exponent and no limit on the number of digits. The form
/// is canonical: no `+`, no leading zeros before the point, no trailing zeros after it and no sign on
/// zero, so `1.50` and `1.5` are equal. [`Decimal::parse`] accepts the
/// [xsd:decimal](https://www.w3.org/TR/xmlschema-2/#decimal) lexicon (an optional `+` or `-`, digits,
/// and an optional point with digits before it, after it or both) once XML whitespace is trimmed from
/// both ends. A float is never taken without [`Decimal::from_f64`]. It does no arithmetic: the
/// caller adds, multiplies and divides.
///
/// `Debug` prints `Decimal` and no digit, so a log never repeats an amount from a document.
///
/// ```
/// use laravel_rust_ubl_invoice_core::Decimal;
///
/// let from_text = Decimal::parse("19.99")?;
/// let from_integer = Decimal::from(21);
/// // For a float you already have. `NaN` and the infinities are an error.
/// let from_float = Decimal::from_f64(19.99)?;
/// assert_eq!(from_float.to_string(), "19.99");
/// assert_eq!(from_integer.to_string(), "21");
/// # Ok::<(), laravel_rust_ubl_invoice_core::UblError>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Decimal {
    /// Digits before the point, without leading zeros; `"0"` for zero.
    integer: Cow<'static, str>,
    /// Digits after the point, without trailing zeros; empty for a whole number.
    fraction: Cow<'static, str>,
    /// Set below zero; never set for zero.
    negative: bool,
}

impl Decimal {
    /// The number zero.
    pub const ZERO: Self = Self {
        integer: Cow::Borrowed("0"),
        fraction: Cow::Borrowed(""),
        negative: false,
    };

    /// Parses the xsd:decimal lexicon, after XML whitespace (space, tab, line feed, carriage return)
    /// is trimmed from both ends.
    ///
    /// Other text is an error where PHP's `floatval()` reads the start of it (`12abc` is `12`) or
    /// zero. An exponent notation (`1e5`), a comma, a second point and whitespace between digits are
    /// refused.
    ///
    /// # Errors
    ///
    /// Returns [`UblError::InvalidDecimal`] for any other text. The error does not repeat the text.
    ///
    /// ```
    /// use laravel_rust_ubl_invoice_core::Decimal;
    ///
    /// assert_eq!(Decimal::parse(" 12.50 ")?.to_string(), "12.5");
    /// assert_eq!(Decimal::parse("1.005")?.to_string(), "1.005");
    /// assert!(Decimal::parse("1e5").is_err());
    /// assert!(Decimal::parse("").is_err());
    /// # Ok::<(), laravel_rust_ubl_invoice_core::UblError>(())
    /// ```
    pub fn parse(text: &str) -> Result<Self, UblError> {
        let text = text.trim_matches(is_xml_space);
        let (negative, unsigned) = match text.as_bytes().first() {
            Some(b'-') => (true, &text[1..]),
            Some(b'+') => (false, &text[1..]),
            _ => (false, text),
        };
        let (integer, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
        if (integer.is_empty() && fraction.is_empty())
            || !integer.bytes().all(|b| b.is_ascii_digit())
            || !fraction.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(UblError::InvalidDecimal);
        }
        Ok(Self::from_digits(negative, integer, fraction))
    }

    /// Builds the canonical form of digits that are already known to be ASCII digits.
    fn from_digits(negative: bool, integer: &str, fraction: &str) -> Self {
        let integer = integer.trim_start_matches('0');
        let fraction = fraction.trim_end_matches('0');
        if integer.is_empty() && fraction.is_empty() {
            return Self::ZERO;
        }
        Self {
            negative,
            integer: if integer.is_empty() {
                Cow::Borrowed("0")
            } else {
                Cow::Owned(integer.to_owned())
            },
            fraction: if fraction.is_empty() {
                Cow::Borrowed("")
            } else {
                Cow::Owned(fraction.to_owned())
            },
        }
    }

    /// Takes the shortest decimal that reads back as the same float: the digits it was written with,
    /// so `19.99` is `19.99` and `0.1 + 0.2` is `0.30000000000000004`. A caller whose numbers are
    /// floats uses this; text is better, because a float cannot hold `1.005` as `1.005` in a sum.
    ///
    /// # Errors
    ///
    /// Returns [`UblError::InvalidNumber`] for `NaN` and the infinities, where PHP writes `NAN`
    /// and `INF`.
    pub fn from_f64(value: f64) -> Result<Self, UblError> {
        if !value.is_finite() {
            return Err(UblError::InvalidNumber);
        }
        // Rust prints a finite float as plain digits, never with an exponent.
        Self::parse(&value.to_string()).map_err(|_| UblError::InvalidNumber)
    }

    /// Returns `true` when the value is zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.integer == "0" && self.fraction.is_empty()
    }

    /// Returns `true` when the value is below zero.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.negative
    }

    /// The number of digits after the point.
    #[must_use]
    pub fn scale(&self) -> usize {
        self.fraction.len()
    }

    /// The digits before the point, without leading zeros.
    pub(crate) fn integer_digits(&self) -> &str {
        &self.integer
    }

    /// The digits after the point, without trailing zeros.
    pub(crate) fn fraction_digits(&self) -> &str {
        &self.fraction
    }
}

impl FromStr for Decimal {
    type Err = UblError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}

impl Default for Decimal {
    fn default() -> Self {
        Self::ZERO
    }
}

macro_rules! from_signed_integer {
    ($($ty:ty),* $(,)?) => {
        $(
            impl From<$ty> for Decimal {
                fn from(value: $ty) -> Self {
                    let negative = value < 0;
                    Self {
                        negative,
                        integer: Cow::Owned(value.unsigned_abs().to_string()),
                        fraction: Cow::Borrowed(""),
                    }
                }
            }
        )*
    };
}

macro_rules! from_unsigned_integer {
    ($($ty:ty),* $(,)?) => {
        $(
            impl From<$ty> for Decimal {
                fn from(value: $ty) -> Self {
                    Self {
                        negative: false,
                        integer: Cow::Owned(value.to_string()),
                        fraction: Cow::Borrowed(""),
                    }
                }
            }
        )*
    };
}

from_signed_integer!(i32, i64, i128, isize);
from_unsigned_integer!(u8, u16, u32, u64, u128, usize);

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.negative {
            f.write_str("-")?;
        }
        f.write_str(&self.integer)?;
        if !self.fraction.is_empty() {
            f.write_str(".")?;
            f.write_str(&self.fraction)?;
        }
        Ok(())
    }
}

impl fmt::Debug for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Decimal")
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.negative, other.negative) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            _ => {
                let order = self
                    .integer
                    .len()
                    .cmp(&other.integer.len())
                    .then_with(|| self.integer.cmp(&other.integer))
                    .then_with(|| {
                        self.fraction
                            .bytes()
                            .zip(other.fraction.bytes().chain(std::iter::repeat(b'0')))
                            .map(|(a, b)| a.cmp(&b))
                            .find(|order| order.is_ne())
                            .unwrap_or_else(|| self.fraction.len().cmp(&other.fraction.len()))
                    });
                if self.negative { order.reverse() } else { order }
            }
        }
    }
}

pub(crate) fn is_xml_space(ch: char) -> bool {
    matches!(ch, ' ' | '\t' | '\n' | '\r')
}

#[cfg(test)]
mod tests {
    use super::Decimal;

    #[test]
    fn parse_takes_the_xsd_decimal_lexicon() {
        let cases = [
            ("12.50", "12.5"),
            ("+0012.500\n", "12.5"),
            ("1.", "1"),
            (".5", "0.5"),
            ("-.5", "-0.5"),
            ("-0.005", "-0.005"),
            ("-0.000", "0"),
            (
                "123456789012345678901234567890.1234567890123456789",
                "123456789012345678901234567890.1234567890123456789",
            ),
        ];
        for (text, canonical) in cases {
            assert_eq!(Decimal::parse(text).unwrap().to_string(), canonical, "{text:?}");
        }
        for bad in [
            "", " ", "-", "+", ".", "-.", "1..5", "1,5", "1e5", "1E5", "0x1A", "1 2", "1\n2", "abc",
            "\u{a0}1", "1\u{a0}", "INF", "12abc", "1.2.3", "٣", "１",
        ] {
            assert!(
                matches!(Decimal::parse(bad), Err(crate::UblError::InvalidDecimal)),
                "{bad:?} is not a decimal"
            );
        }
    }

    #[test]
    fn from_f64_takes_the_shortest_digits() {
        let cases = [
            (19.99, "19.99"),
            (1.005, "1.005"),
            (0.30000000000000004, "0.30000000000000004"),
            (1e23, "100000000000000000000000"),
            (-0.0, "0"),
            (100.0, "100"),
        ];
        for (value, canonical) in cases {
            assert_eq!(
                Decimal::from_f64(value).unwrap().to_string(),
                canonical,
                "{value}"
            );
        }
        // The largest and the smallest float: 309 and 324 places, written in full.
        let largest = Decimal::from_f64(f64::MAX).unwrap();
        assert_eq!(largest.to_string().len(), 309);
        assert!(largest.to_string().starts_with("17976931348623157"));
        let smallest = Decimal::from_f64(5e-324).unwrap();
        assert_eq!(smallest.scale(), 324);
        assert!(smallest.to_string().ends_with('5'));
        assert!(matches!(
            Decimal::from_f64(f64::NAN),
            Err(crate::UblError::InvalidNumber)
        ));
        assert!(matches!(
            Decimal::from_f64(f64::INFINITY),
            Err(crate::UblError::InvalidNumber)
        ));
        assert!(matches!(
            Decimal::from_f64(f64::NEG_INFINITY),
            Err(crate::UblError::InvalidNumber)
        ));
    }

    #[test]
    fn integers_convert() {
        assert_eq!(Decimal::from(-1500i64).to_string(), "-1500");
        assert_eq!(Decimal::from(0).to_string(), "0");
        assert_eq!(
            Decimal::from(i128::MIN).to_string(),
            "-170141183460469231731687303715884105728"
        );
        assert_eq!(
            Decimal::from(u128::MAX).to_string(),
            "340282366920938463463374607431768211455"
        );
        assert_eq!(Decimal::default(), Decimal::ZERO);
        assert_eq!(format!("{:?}", Decimal::parse("-12.50").unwrap()), "Decimal");
        assert_eq!(format!("{:#?}", Decimal::parse("-12.50").unwrap()), "Decimal");
    }

    #[test]
    fn order_is_by_value() {
        let value = |text: &str| Decimal::parse(text).unwrap();
        assert_eq!(value("1.50"), value("1.5"));
        assert_eq!(value("-0.0"), Decimal::ZERO);
        assert!(value("-1") < Decimal::ZERO);
        assert!(value("-2.5") < value("-1.99"));
        assert!(value("-1.99") < value("-1.989"));
        assert!(value("9.99") < value("1000.1"));
        assert!(value("999.9999") < value("1000"));
        assert!(value("0.1") < value("0.10000000000000000001"));
        assert!(value("0.1") > value("0.09999999999999999999"));
        assert_eq!(value("0.10"), value("0.1"));
    }
}
