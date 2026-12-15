//! UNCL5305 duty, tax, or fee category codes.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT): `NumNum\UBL\UNCL5305`.

/// UNCL5305 duty, tax, or fee category codes.
///
/// PHP equivalent: `NumNum\UBL\UNCL5305`.
#[derive(Clone, Copy, Debug)]
pub struct UNCL5305;

impl UNCL5305 {
    /// Code `L`. PHP equivalent: `NumNum\UBL\UNCL5305::CANARY_ISLANDS_INDIRECT_TAX`.
    pub const CANARY_ISLANDS_INDIRECT_TAX: &'static str = "L";
    /// Code `M`. PHP equivalent: `NumNum\UBL\UNCL5305::CEUTA_AND_MELILLA`.
    pub const CEUTA_AND_MELILLA: &'static str = "M";
    /// Code `K`. PHP equivalent: `NumNum\UBL\UNCL5305::EEA_GOODS_AND_SERVICES`.
    pub const EEA_GOODS_AND_SERVICES: &'static str = "K";
    /// Code `E`. PHP equivalent: `NumNum\UBL\UNCL5305::EXEMPT_FROM_TAX`.
    pub const EXEMPT_FROM_TAX: &'static str = "E";
    /// Code `G`. PHP equivalent: `NumNum\UBL\UNCL5305::FREE_EXPORT_ITEM`.
    pub const FREE_EXPORT_ITEM: &'static str = "G";
    /// Code `O`. PHP equivalent: `NumNum\UBL\UNCL5305::OUTSIDE_TAX_SCOPE`.
    pub const OUTSIDE_TAX_SCOPE: &'static str = "O";
    /// Code `S`. PHP equivalent: `NumNum\UBL\UNCL5305::STANDARD_RATE`.
    pub const STANDARD_RATE: &'static str = "S";
    /// Code `B`. PHP equivalent: `NumNum\UBL\UNCL5305::TRANSFERRED_VAT_ITALY`.
    pub const TRANSFERRED_VAT_ITALY: &'static str = "B";
    /// Code `UNCL5305`. PHP equivalent: `NumNum\UBL\UNCL5305::UNCL5305`.
    pub const UNCL5305: &'static str = "UNCL5305";
    /// Code `AE`. PHP equivalent: `NumNum\UBL\UNCL5305::VAT_REVERSE_CHARGE`.
    pub const VAT_REVERSE_CHARGE: &'static str = "AE";
    /// Code `Z`. PHP equivalent: `NumNum\UBL\UNCL5305::ZERO_RATED_GOODS`.
    pub const ZERO_RATED_GOODS: &'static str = "Z";

    /// All constants defined on [`UNCL5305`] as `(php_name, value)` pairs.
    pub const ALL: &'static [(&'static str, &'static str)] = &[
        ("CANARY_ISLANDS_INDIRECT_TAX", Self::CANARY_ISLANDS_INDIRECT_TAX),
        ("CEUTA_AND_MELILLA", Self::CEUTA_AND_MELILLA),
        ("EEA_GOODS_AND_SERVICES", Self::EEA_GOODS_AND_SERVICES),
        ("EXEMPT_FROM_TAX", Self::EXEMPT_FROM_TAX),
        ("FREE_EXPORT_ITEM", Self::FREE_EXPORT_ITEM),
        ("OUTSIDE_TAX_SCOPE", Self::OUTSIDE_TAX_SCOPE),
        ("STANDARD_RATE", Self::STANDARD_RATE),
        ("TRANSFERRED_VAT_ITALY", Self::TRANSFERRED_VAT_ITALY),
        ("UNCL5305", Self::UNCL5305),
        ("VAT_REVERSE_CHARGE", Self::VAT_REVERSE_CHARGE),
        ("ZERO_RATED_GOODS", Self::ZERO_RATED_GOODS),
    ];
}
