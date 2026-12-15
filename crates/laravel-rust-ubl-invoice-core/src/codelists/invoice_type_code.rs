//! UNCL1001 invoice and credit/debit note type codes.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT): `NumNum\UBL\InvoiceTypeCode`.

/// UNCL1001 invoice and credit/debit note type codes.
///
/// PHP equivalent: `NumNum\UBL\InvoiceTypeCode`.
#[derive(Clone, Copy, Debug)]
pub struct InvoiceTypeCode;

impl InvoiceTypeCode {
    /// Code `386`. PHP equivalent: `NumNum\UBL\InvoiceTypeCode::ADVANCE_INVOICE`.
    pub const ADVANCE_INVOICE: i32 = 386;
    /// Code `384`. PHP equivalent: `NumNum\UBL\InvoiceTypeCode::CORRECTED_INVOICE`.
    pub const CORRECTED_INVOICE: i32 = 384;
    /// Code `381`. PHP equivalent: `NumNum\UBL\InvoiceTypeCode::CREDIT_NOTE`.
    pub const CREDIT_NOTE: i32 = 381;
    /// Code `383`. PHP equivalent: `NumNum\UBL\InvoiceTypeCode::DEBIT_NOTE`.
    pub const DEBIT_NOTE: i32 = 383;
    /// Code `380`. PHP equivalent: `NumNum\UBL\InvoiceTypeCode::INVOICE`.
    pub const INVOICE: i32 = 380;
    /// Code `261`. PHP equivalent: `NumNum\UBL\InvoiceTypeCode::SELF_BILLING_CREDIT_NOTE`.
    pub const SELF_BILLING_CREDIT_NOTE: i32 = 261;
    /// Code `389`. PHP equivalent: `NumNum\UBL\InvoiceTypeCode::SELF_BILLING_INVOICE`.
    pub const SELF_BILLING_INVOICE: i32 = 389;

    /// All constants defined on [`InvoiceTypeCode`] as `(php_name, value)` pairs.
    pub const ALL: &'static [(&'static str, i32)] = &[
        ("ADVANCE_INVOICE", Self::ADVANCE_INVOICE),
        ("CORRECTED_INVOICE", Self::CORRECTED_INVOICE),
        ("CREDIT_NOTE", Self::CREDIT_NOTE),
        ("DEBIT_NOTE", Self::DEBIT_NOTE),
        ("INVOICE", Self::INVOICE),
        ("SELF_BILLING_CREDIT_NOTE", Self::SELF_BILLING_CREDIT_NOTE),
        ("SELF_BILLING_INVOICE", Self::SELF_BILLING_INVOICE),
    ];
}
