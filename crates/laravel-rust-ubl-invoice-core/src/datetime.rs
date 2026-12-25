//! Calendar date and wall-clock time types for UBL XML elements.

use std::fmt;
use std::str::FromStr;

use crate::UblError;

const INVALID_DATE: &str = "invalid date: expected YYYY-MM-DD, optionally with a time or a UTC offset";
const INVALID_TIME: &str = "invalid time: expected HH:MM or HH:MM:SS, optionally with a UTC offset";

/// A calendar date (`YYYY-MM-DD`) used by UBL date elements such as `cbc:IssueDate` and `cbc:DueDate`.
///
/// PHP equivalent: `\DateTime` formatted with `Y-m-d`.
///
/// ```
/// use laravel_rust_ubl_invoice_core::UblDate;
///
/// let date = UblDate::from_ymd(2026, 1, 15)?;
/// assert_eq!(date.to_string(), "2026-01-15");
/// # Ok::<(), laravel_rust_ubl_invoice_core::UblError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UblDate {
    year: i32,
    month: u8,
    day: u8,
}

impl UblDate {
    /// Creates a validated calendar date.
    pub fn from_ymd(year: i32, month: u8, day: u8) -> Result<Self, UblError> {
        if !(1..=9999).contains(&year) {
            return Err(UblError::InvalidDateTime(format!("year out of range: {year}")));
        }
        if !(1..=12).contains(&month) {
            return Err(UblError::InvalidDateTime(format!("month out of range: {month}")));
        }
        let max_day = days_in_month(year, month);
        if day < 1 || day > max_day {
            return Err(UblError::InvalidDateTime(format!(
                "day {day} out of range for {year:04}-{month:02}"
            )));
        }
        Ok(Self { year, month, day })
    }

    /// Returns the four-digit calendar year.
    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Returns the month (`1..=12`).
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Returns the day of the month (`1..=31`).
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Formats the date as `YYYY-MM-DD`.
    #[must_use]
    pub fn format_ymd(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// Parses a UBL date: `YYYY-MM-DD`, optionally followed by a time (`T12:30:04`, `.5` allowed) or a
    /// UTC offset (`Z`, `+01:00`), and spaces around it.
    ///
    /// An impossible date such as `2026-02-30` is an error where PHP's parser rolls it over to March.
    pub fn parse(input: &str) -> Result<Self, UblError> {
        let trimmed = input.trim_matches(is_space);
        let bytes = trimmed.as_bytes();
        if bytes.len() < 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return Err(UblError::InvalidDateTime(INVALID_DATE.to_owned()));
        }
        let Some(year) = ascii_digits(&bytes[..4]) else {
            return Err(UblError::InvalidDateTime(INVALID_DATE.to_owned()));
        };
        let Some(month) = ascii_digits(&bytes[5..7]) else {
            return Err(UblError::InvalidDateTime(INVALID_DATE.to_owned()));
        };
        let Some(day) = ascii_digits(&bytes[8..10]) else {
            return Err(UblError::InvalidDateTime(INVALID_DATE.to_owned()));
        };
        // Byte 9 is an ASCII digit, so byte 10 is a character boundary.
        let month = u8::try_from(month).unwrap_or(u8::MAX);
        let day = u8::try_from(day).unwrap_or(u8::MAX);
        if !Self::suffix_is_valid(&trimmed[10..]) {
            return Err(UblError::InvalidDateTime(INVALID_DATE.to_owned()));
        }
        Self::from_ymd(i32::try_from(year).unwrap_or(i32::MAX), month, day)
            .map_err(|_| UblError::InvalidDateTime(INVALID_DATE.to_owned()))
    }

    /// Whether what follows `YYYY-MM-DD` is a time, a UTC offset, or nothing.
    fn suffix_is_valid(rest: &str) -> bool {
        match rest.as_bytes().first() {
            None => true,
            Some(b'T' | b't' | b' ') => parse_clock(&rest[1..]).is_some_and(zone_is_complete),
            Some(_) => parse_zone(rest) == Some(""),
        }
    }

    /// The number of days between two calendar dates, whichever of them is later.
    ///
    /// PHP's `SettlementPeriod::xmlSerialize` writes `$endDate->diff($startDate)->format("%d")`, the
    /// days left after whole months: from `2026-01-10` to `2026-02-15` it writes `5`, where 36 days
    /// lie between the two dates.
    #[must_use]
    pub fn days_until(self, other: Self) -> u32 {
        u32::try_from(self.to_epoch_day().abs_diff(other.to_epoch_day())).unwrap_or(u32::MAX)
    }

    /// The days from 1970-01-01 in the proleptic Gregorian calendar, negative before it.
    fn to_epoch_day(self) -> i64 {
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let month = i64::from(self.month);
        let era = if year >= 0 { year } else { year - 399 } / 400;
        let year_of_era = year - era * 400;
        let day_of_year =
            (153 * if month > 2 { month - 3 } else { month + 9 } + 2) / 5 + i64::from(self.day) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146097 + day_of_era - 719468
    }
}

impl fmt::Display for UblDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for UblDate {
    type Err = UblError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

/// A wall-clock time (`HH:MM:SS`) used by `cbc:IssueTime`.
///
/// PHP equivalent: `\DateTime` formatted with `H:i:s`.
///
/// ```
/// use laravel_rust_ubl_invoice_core::UblTime;
///
/// let time = UblTime::from_hms(14, 25, 0)?;
/// assert_eq!(time.to_string(), "14:25:00");
/// # Ok::<(), laravel_rust_ubl_invoice_core::UblError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UblTime {
    hour: u8,
    minute: u8,
    second: u8,
}

impl UblTime {
    /// Creates a validated wall-clock time.
    pub fn from_hms(hour: u8, minute: u8, second: u8) -> Result<Self, UblError> {
        if hour > 23 {
            return Err(UblError::InvalidDateTime(format!("hour out of range: {hour}")));
        }
        if minute > 59 {
            return Err(UblError::InvalidDateTime(format!(
                "minute out of range: {minute}"
            )));
        }
        if second > 59 {
            return Err(UblError::InvalidDateTime(format!(
                "second out of range: {second}"
            )));
        }
        Ok(Self { hour, minute, second })
    }

    /// Returns the hour (`0..=23`).
    #[must_use]
    pub const fn hour(self) -> u8 {
        self.hour
    }

    /// Returns the minute (`0..=59`).
    #[must_use]
    pub const fn minute(self) -> u8 {
        self.minute
    }

    /// Returns the second (`0..=59`).
    #[must_use]
    pub const fn second(self) -> u8 {
        self.second
    }

    /// Formats the time as `HH:MM:SS`.
    #[must_use]
    pub fn format_hms(self) -> String {
        format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
    }

    /// Parses a UBL time: `HH:MM` or `HH:MM:SS`, optionally with fractional seconds or a UTC offset
    /// (`Z`, `+01:00`), and spaces around it. Seconds past 59 are an error where PHP rolls them over.
    pub fn parse(input: &str) -> Result<Self, UblError> {
        let trimmed = input.trim_matches(is_space);
        let parsed = parse_clock(trimmed).filter(|clock| zone_is_complete(*clock));
        match parsed {
            Some((hour, minute, second, _)) => Self::from_hms(hour, minute, second)
                .map_err(|_| UblError::InvalidDateTime(INVALID_TIME.to_owned())),
            None => Err(UblError::InvalidDateTime(INVALID_TIME.to_owned())),
        }
    }
}

impl fmt::Display for UblTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
    }
}

impl FromStr for UblTime {
    type Err = UblError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

/// The whitespace PHP's parsers skip around a date or a time.
fn is_space(ch: char) -> bool {
    matches!(ch, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}')
}

/// The value of an even number of ASCII digits.
fn ascii_digits(bytes: &[u8]) -> Option<u32> {
    if bytes.is_empty() {
        return None;
    }
    let mut value = 0u32;
    for &byte in bytes {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value * 10 + u32::from(byte - b'0');
    }
    Some(value)
}

/// Whether a parsed clock is followed by nothing or by a complete UTC offset.
fn zone_is_complete((_, _, _, rest): (u8, u8, u8, &str)) -> bool {
    rest.is_empty() || parse_zone(rest) == Some("")
}

/// Reads `HH:MM`, `:SS` and `.digits` where they are present, and returns what is left (a UTC offset).
fn parse_clock(input: &str) -> Option<(u8, u8, u8, &str)> {
    let bytes = input.as_bytes();
    if bytes.len() < 5 || bytes[2] != b':' {
        return None;
    }
    let hour = u8::try_from(ascii_digits(&bytes[..2])?).ok()?;
    let minute = u8::try_from(ascii_digits(&bytes[3..5])?).ok()?;
    if hour > 23 || minute > 59 {
        return None;
    }
    let mut second = 0u8;
    let mut rest = &input[5..];
    if let Some(after_seconds) = rest.strip_prefix(':') {
        let after = after_seconds.as_bytes();
        if after.len() < 2 {
            return None;
        }
        second = u8::try_from(ascii_digits(&after[..2])?).ok()?;
        if second > 59 {
            return None;
        }
        rest = &after_seconds[2..];
        if let Some(after_dot) = rest.strip_prefix('.') {
            let digits = after_dot.bytes().take_while(u8::is_ascii_digit).count();
            if digits == 0 {
                return None;
            }
            rest = &after_dot[digits..];
        }
    }
    Some((hour, minute, second, rest))
}

/// Reads a UTC offset (`Z`, `+01:00`, or `-0100`) and returns what is left.
fn parse_zone(input: &str) -> Option<&str> {
    let rest = match input.as_bytes().first() {
        Some(b'Z' | b'z') => &input[1..],
        Some(b'+' | b'-') => {
            let digits = &input[1..];
            let bytes = digits.as_bytes();
            let hours = ascii_digits(bytes.get(..2)?)?;
            let minutes = match bytes.get(2) {
                Some(b':') => ascii_digits(bytes.get(3..5)?)?,
                Some(_) => ascii_digits(bytes.get(2..4)?)?,
                None => return None,
            };
            if hours > 23 || minutes > 59 {
                return None;
            }
            if bytes.get(2) == Some(&b':') {
                &digits[5..]
            } else {
                &digits[4..]
            }
        }
        _ => return None,
    };
    Some(rest)
}

const fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::{UblDate, UblTime};

    #[test]
    fn date_forms() {
        assert_eq!(UblDate::parse("2026-01-15").unwrap().to_string(), "2026-01-15");
        assert_eq!(UblDate::parse(" 2026-01-15 ").unwrap().to_string(), "2026-01-15");
        assert_eq!(
            UblDate::parse("2026-01-15T10:30:04.5+02:00").unwrap().to_string(),
            "2026-01-15"
        );
        assert_eq!(UblDate::parse("2026-01-15Z").unwrap().to_string(), "2026-01-15");
        assert_eq!(
            UblDate::parse("2026-01-15+0100").unwrap().to_string(),
            "2026-01-15"
        );
        assert!(UblDate::parse("2026-02-30").is_err());
        assert!(UblDate::parse("2026-1-15").is_err());
        assert!(UblDate::parse("2026-01-15T25:00:00").is_err());
        assert!(UblDate::parse("2026-01-1é").is_err());
        assert!(UblDate::parse("2026-01-15garbage").is_err());
    }

    #[test]
    fn time_forms() {
        assert_eq!(UblTime::parse("14:25:00").unwrap().to_string(), "14:25:00");
        assert_eq!(UblTime::parse("14:25").unwrap().to_string(), "14:25:00");
        assert_eq!(
            UblTime::parse(" 10:30:00.25+02:00 ").unwrap().to_string(),
            "10:30:00"
        );
        assert!(UblTime::parse("24:00:00").is_err());
        assert!(UblTime::parse("10:30:60").is_err());
        assert!(UblTime::parse("12:34:5é").is_err());
        assert!(UblTime::parse("garbage").is_err());
    }
}
