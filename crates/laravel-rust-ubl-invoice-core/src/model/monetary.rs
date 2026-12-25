//! Document monetary totals (`cac:LegalMonetaryTotal` / `cac:RequestedMonetaryTotal`).
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT).

use crate::Decimal;

/// Legal or requested monetary totals (`cac:LegalMonetaryTotal` / `cac:RequestedMonetaryTotal`).
///
/// Defaults `line_extension_amount`, `tax_exclusive_amount`, `tax_inclusive_amount`, and
/// `payable_amount` to `Some(Decimal::ZERO)`, matching PHP.
///
/// PHP equivalent: `NumNum\UBL\LegalMonetaryTotal`.
#[derive(Clone, Debug, PartialEq)]
pub struct LegalMonetaryTotal {
    pub(crate) line_extension_amount: Option<Decimal>,
    pub(crate) tax_exclusive_amount: Option<Decimal>,
    pub(crate) tax_inclusive_amount: Option<Decimal>,
    pub(crate) allowance_total_amount: Option<Decimal>,
    pub(crate) charge_total_amount: Option<Decimal>,
    pub(crate) prepaid_amount: Option<Decimal>,
    pub(crate) payable_rounding_amount: Option<Decimal>,
    pub(crate) payable_amount: Option<Decimal>,
}

impl Default for LegalMonetaryTotal {
    fn default() -> Self {
        Self {
            line_extension_amount: Some(Decimal::ZERO),
            tax_exclusive_amount: Some(Decimal::ZERO),
            tax_inclusive_amount: Some(Decimal::ZERO),
            allowance_total_amount: None,
            charge_total_amount: None,
            prepaid_amount: None,
            payable_rounding_amount: None,
            payable_amount: Some(Decimal::ZERO),
        }
    }
}

impl LegalMonetaryTotal {
    /// Creates a [`LegalMonetaryTotal`] with the four mandatory amounts initialized to zero.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:LineExtensionAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::setLineExtensionAmount()`.
    #[must_use]
    pub fn with_line_extension_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.line_extension_amount = Some(amount.into());
        self
    }

    /// Sets `cbc:TaxExclusiveAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::setTaxExclusiveAmount()`.
    #[must_use]
    pub fn with_tax_exclusive_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.tax_exclusive_amount = Some(amount.into());
        self
    }

    /// Sets `cbc:TaxInclusiveAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::setTaxInclusiveAmount()`.
    #[must_use]
    pub fn with_tax_inclusive_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.tax_inclusive_amount = Some(amount.into());
        self
    }

    /// Sets `cbc:AllowanceTotalAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::setAllowanceTotalAmount()`.
    #[must_use]
    pub fn with_allowance_total_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.allowance_total_amount = Some(amount.into());
        self
    }

    /// Sets `cbc:ChargeTotalAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::setChargeTotalAmount()`.
    #[must_use]
    pub fn with_charge_total_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.charge_total_amount = Some(amount.into());
        self
    }

    /// Sets `cbc:PrepaidAmount`. PHP equivalent: `LegalMonetaryTotal::setPrepaidAmount()`.
    #[must_use]
    pub fn with_prepaid_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.prepaid_amount = Some(amount.into());
        self
    }

    /// Sets `cbc:PayableRoundingAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::setPayableRoundingAmount()`.
    #[must_use]
    pub fn with_payable_rounding_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.payable_rounding_amount = Some(amount.into());
        self
    }

    /// Sets `cbc:PayableAmount`. PHP equivalent: `LegalMonetaryTotal::setPayableAmount()`.
    #[must_use]
    pub fn with_payable_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.payable_amount = Some(amount.into());
        self
    }

    /// Returns `cbc:LineExtensionAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::getLineExtensionAmount()`.
    #[must_use]
    pub fn line_extension_amount(&self) -> Option<&Decimal> {
        self.line_extension_amount.as_ref()
    }

    /// Returns `cbc:TaxExclusiveAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::getTaxExclusiveAmount()`.
    #[must_use]
    pub fn tax_exclusive_amount(&self) -> Option<&Decimal> {
        self.tax_exclusive_amount.as_ref()
    }

    /// Returns `cbc:TaxInclusiveAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::getTaxInclusiveAmount()`.
    #[must_use]
    pub fn tax_inclusive_amount(&self) -> Option<&Decimal> {
        self.tax_inclusive_amount.as_ref()
    }

    /// Returns `cbc:AllowanceTotalAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::getAllowanceTotalAmount()`.
    #[must_use]
    pub fn allowance_total_amount(&self) -> Option<&Decimal> {
        self.allowance_total_amount.as_ref()
    }

    /// Returns `cbc:ChargeTotalAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::getChargeTotalAmount()`.
    #[must_use]
    pub fn charge_total_amount(&self) -> Option<&Decimal> {
        self.charge_total_amount.as_ref()
    }

    /// Returns `cbc:PrepaidAmount`. PHP equivalent: `LegalMonetaryTotal::getPrepaidAmount()`.
    #[must_use]
    pub fn prepaid_amount(&self) -> Option<&Decimal> {
        self.prepaid_amount.as_ref()
    }

    /// Returns `cbc:PayableRoundingAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::getPayableRoundingAmount()`.
    #[must_use]
    pub fn payable_rounding_amount(&self) -> Option<&Decimal> {
        self.payable_rounding_amount.as_ref()
    }

    /// Returns `cbc:PayableAmount`. PHP equivalent: `LegalMonetaryTotal::getPayableAmount()`.
    #[must_use]
    pub fn payable_amount(&self) -> Option<&Decimal> {
        self.payable_amount.as_ref()
    }
}
