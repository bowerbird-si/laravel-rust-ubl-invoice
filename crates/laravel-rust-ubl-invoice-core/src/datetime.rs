//! Calendar date and wall-clock time types for UBL XML elements.

use std::fmt;
use std::str::FromStr;

use crate::UblError;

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

    /// Parses a UBL date string (`YYYY-MM-DD`, optionally followed by a timezone or time component).
    pub fn parse(input: &str) -> Result<Self, UblError> {
        let s = input.trim();
        let bytes = s.as_bytes();
        if bytes.len() < 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return Err(UblError::InvalidDateTime(format!("invalid date: {s}")));
        }
        let year: i32 = s[0..4]
            .parse()
            .map_err(|_| UblError::InvalidDateTime(format!("invalid year in date: {s}")))?;
        let month: u8 = s[5..7]
            .parse()
            .map_err(|_| UblError::InvalidDateTime(format!("invalid month in date: {s}")))?;
        let day: u8 = s[8..10]
            .parse()
            .map_err(|_| UblError::InvalidDateTime(format!("invalid day in date: {s}")))?;
        // Allow optional trailing timezone (e.g. `Z`, `+01:00`) or ISO-8601 time (`T...` / ` ...`)
        if bytes.len() > 10 {
            let next = bytes[10];
            if !matches!(next, b'T' | b't' | b' ' | b'Z' | b'z' | b'+' | b'-') {
                return Err(UblError::InvalidDateTime(format!("invalid date suffix: {s}")));
            }
        }
        Self::from_ymd(year, month, day)
    }

    /// Computes the calendar day component of the difference between two dates, matching PHP's
    /// `$endDate->diff($startDate)->format("%d")` used in `SettlementPeriod::xmlSerialize`.
    #[must_use]
    pub fn calendar_diff_day_component(self, other: Self) -> u8 {
        let (early, late) = if self <= other {
            (self, other)
        } else {
            (other, self)
        };
        if late.day >= early.day {
            late.day - early.day
        } else {
            let (prev_year, prev_month) = if late.month == 1 {
                (late.year - 1, 12)
            } else {
                (late.year, late.month - 1)
            };
            let prev_days = days_in_month(prev_year, prev_month);
            let adjusted = prev_days.saturating_sub(early.day);
            adjusted.saturating_add(late.day)
        }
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

    /// Parses a UBL time string (`HH:MM:SS`, optionally with fractional seconds or timezone suffix).
    pub fn parse(input: &str) -> Result<Self, UblError> {
        let s = input.trim();
        let bytes = s.as_bytes();
        if bytes.len() < 8 || bytes[2] != b':' || bytes[5] != b':' {
            return Err(UblError::InvalidDateTime(format!("invalid time: {s}")));
        }
        let hour: u8 = s[0..2]
            .parse()
            .map_err(|_| UblError::InvalidDateTime(format!("invalid hour in time: {s}")))?;
        let minute: u8 = s[3..5]
            .parse()
            .map_err(|_| UblError::InvalidDateTime(format!("invalid minute in time: {s}")))?;
        let second: u8 = s[6..8]
            .parse()
            .map_err(|_| UblError::InvalidDateTime(format!("invalid second in time: {s}")))?;
        if bytes.len() > 8 {
            let next = bytes[8];
            if !matches!(next, b'.' | b'Z' | b'z' | b'+' | b'-') {
                return Err(UblError::InvalidDateTime(format!("invalid time suffix: {s}")));
            }
        }
        Self::from_hms(hour, minute, second)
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
