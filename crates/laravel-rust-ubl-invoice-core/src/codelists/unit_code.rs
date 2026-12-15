//! UNECE Recommendation 20 unit of measure codes.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT): `NumNum\UBL\UnitCode`.

/// UNECE Recommendation 20 unit of measure codes.
///
/// PHP equivalent: `NumNum\UBL\UnitCode`.
#[derive(Clone, Copy, Debug)]
pub struct UnitCode;

impl UnitCode {
    /// Code `ARE`. PHP equivalent: `NumNum\UBL\UnitCode::ARE`.
    pub const ARE: &'static str = "ARE";
    /// Code `DAY`. PHP equivalent: `NumNum\UBL\UnitCode::DAY`.
    pub const DAY: &'static str = "DAY";
    /// Code `HAR`. PHP equivalent: `NumNum\UBL\UnitCode::HECTARE`.
    pub const HECTARE: &'static str = "HAR";
    /// Code `HUR`. PHP equivalent: `NumNum\UBL\UnitCode::HOUR`.
    pub const HOUR: &'static str = "HUR";
    /// Code `LTR`. PHP equivalent: `NumNum\UBL\UnitCode::LITRE`.
    pub const LITRE: &'static str = "LTR";
    /// Code `MIN`. PHP equivalent: `NumNum\UBL\UnitCode::MINUTE`.
    pub const MINUTE: &'static str = "MIN";
    /// Code `MON`. PHP equivalent: `NumNum\UBL\UnitCode::MONTH`.
    pub const MONTH: &'static str = "MON";
    /// Code `H87`. PHP equivalent: `NumNum\UBL\UnitCode::PIECE`.
    pub const PIECE: &'static str = "H87";
    /// Code `SEC`. PHP equivalent: `NumNum\UBL\UnitCode::SECOND`.
    pub const SECOND: &'static str = "SEC";
    /// Code `FTK`. PHP equivalent: `NumNum\UBL\UnitCode::SQUARE_FOOT`.
    pub const SQUARE_FOOT: &'static str = "FTK";
    /// Code `KMK`. PHP equivalent: `NumNum\UBL\UnitCode::SQUARE_KILOMETRE`.
    pub const SQUARE_KILOMETRE: &'static str = "KMK";
    /// Code `MTK`. PHP equivalent: `NumNum\UBL\UnitCode::SQUARE_METRE`.
    pub const SQUARE_METRE: &'static str = "MTK";
    /// Code `MIK`. PHP equivalent: `NumNum\UBL\UnitCode::SQUARE_MILE`.
    pub const SQUARE_MILE: &'static str = "MIK";
    /// Code `YDK`. PHP equivalent: `NumNum\UBL\UnitCode::SQUARE_YARD`.
    pub const SQUARE_YARD: &'static str = "YDK";
    /// Code `C62`. PHP equivalent: `NumNum\UBL\UnitCode::UNIT`.
    pub const UNIT: &'static str = "C62";
    /// Code `ANN`. PHP equivalent: `NumNum\UBL\UnitCode::YEAR`.
    pub const YEAR: &'static str = "ANN";

    /// All constants defined on [`UnitCode`] as `(php_name, value)` pairs.
    pub const ALL: &'static [(&'static str, &'static str)] = &[
        ("ARE", Self::ARE),
        ("DAY", Self::DAY),
        ("HECTARE", Self::HECTARE),
        ("HOUR", Self::HOUR),
        ("LITRE", Self::LITRE),
        ("MINUTE", Self::MINUTE),
        ("MONTH", Self::MONTH),
        ("PIECE", Self::PIECE),
        ("SECOND", Self::SECOND),
        ("SQUARE_FOOT", Self::SQUARE_FOOT),
        ("SQUARE_KILOMETRE", Self::SQUARE_KILOMETRE),
        ("SQUARE_METRE", Self::SQUARE_METRE),
        ("SQUARE_MILE", Self::SQUARE_MILE),
        ("SQUARE_YARD", Self::SQUARE_YARD),
        ("UNIT", Self::UNIT),
        ("YEAR", Self::YEAR),
    ];
}
