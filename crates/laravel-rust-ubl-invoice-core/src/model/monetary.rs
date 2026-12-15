//! Document monetary totals (`cac:LegalMonetaryTotal` / `cac:RequestedMonetaryTotal`).
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT).

/// Legal or requested monetary totals (`cac:LegalMonetaryTotal` / `cac:RequestedMonetaryTotal`).
///
/// Defaults `line_extension_amount`, `tax_exclusive_amount`, `tax_inclusive_amount`, and
/// `payable_amount` to `Some(0.0)`, matching PHP.
///
/// PHP equivalent: `NumNum\UBL\LegalMonetaryTotal`.
#[derive(Clone, Debug, PartialEq)]
pub struct LegalMonetaryTotal {
    pub(crate) line_extension_amount: Option<f64>,
    pub(crate) tax_exclusive_amount: Option<f64>,
    pub(crate) tax_inclusive_amount: Option<f64>,
    pub(crate) allowance_total_amount: Option<f64>,
    pub(crate) charge_total_amount: Option<f64>,
    pub(crate) prepaid_amount: Option<f64>,
    pub(crate) payable_rounding_amount: Option<f64>,
    pub(crate) payable_amount: Option<f64>,
}

impl Default for LegalMonetaryTotal {
    fn default() -> Self {
        Self {
            line_extension_amount: Some(0.0),
            tax_exclusive_amount: Some(0.0),
            tax_inclusive_amount: Some(0.0),
            allowance_total_amount: None,
            charge_total_amount: None,
            prepaid_amount: None,
            payable_rounding_amount: None,
            payable_amount: Some(0.0),
        }
    }
}

impl LegalMonetaryTotal {
    /// Creates a [`LegalMonetaryTotal`] with the four mandatory amounts initialized to `0.0`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:LineExtensionAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::setLineExtensionAmount()`.
    #[must_use]
    pub fn with_line_extension_amount(mut self, amount: f64) -> Self {
        self.line_extension_amount = Some(amount);
        self
    }

    /// Sets `cbc:TaxExclusiveAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::setTaxExclusiveAmount()`.
    #[must_use]
    pub fn with_tax_exclusive_amount(mut self, amount: f64) -> Self {
        self.tax_exclusive_amount = Some(amount);
        self
    }

    /// Sets `cbc:TaxInclusiveAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::setTaxInclusiveAmount()`.
    #[must_use]
    pub fn with_tax_inclusive_amount(mut self, amount: f64) -> Self {
        self.tax_inclusive_amount = Some(amount);
        self
    }

    /// Sets `cbc:AllowanceTotalAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::setAllowanceTotalAmount()`.
    #[must_use]
    pub fn with_allowance_total_amount(mut self, amount: f64) -> Self {
        self.allowance_total_amount = Some(amount);
        self
    }

    /// Sets `cbc:ChargeTotalAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::setChargeTotalAmount()`.
    #[must_use]
    pub fn with_charge_total_amount(mut self, amount: f64) -> Self {
        self.charge_total_amount = Some(amount);
        self
    }

    /// Sets `cbc:PrepaidAmount`. PHP equivalent: `LegalMonetaryTotal::setPrepaidAmount()`.
    #[must_use]
    pub fn with_prepaid_amount(mut self, amount: f64) -> Self {
        self.prepaid_amount = Some(amount);
        self
    }

    /// Sets `cbc:PayableRoundingAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::setPayableRoundingAmount()`.
    #[must_use]
    pub fn with_payable_rounding_amount(mut self, amount: f64) -> Self {
        self.payable_rounding_amount = Some(amount);
        self
    }

    /// Sets `cbc:PayableAmount`. PHP equivalent: `LegalMonetaryTotal::setPayableAmount()`.
    #[must_use]
    pub fn with_payable_amount(mut self, amount: f64) -> Self {
        self.payable_amount = Some(amount);
        self
    }

    /// Returns `cbc:LineExtensionAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::getLineExtensionAmount()`.
    #[must_use]
    pub fn line_extension_amount(&self) -> Option<f64> {
        self.line_extension_amount
    }

    /// Returns `cbc:TaxExclusiveAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::getTaxExclusiveAmount()`.
    #[must_use]
    pub fn tax_exclusive_amount(&self) -> Option<f64> {
        self.tax_exclusive_amount
    }

    /// Returns `cbc:TaxInclusiveAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::getTaxInclusiveAmount()`.
    #[must_use]
    pub fn tax_inclusive_amount(&self) -> Option<f64> {
        self.tax_inclusive_amount
    }

    /// Returns `cbc:AllowanceTotalAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::getAllowanceTotalAmount()`.
    #[must_use]
    pub fn allowance_total_amount(&self) -> Option<f64> {
        self.allowance_total_amount
    }

    /// Returns `cbc:ChargeTotalAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::getChargeTotalAmount()`.
    #[must_use]
    pub fn charge_total_amount(&self) -> Option<f64> {
        self.charge_total_amount
    }

    /// Returns `cbc:PrepaidAmount`. PHP equivalent: `LegalMonetaryTotal::getPrepaidAmount()`.
    #[must_use]
    pub fn prepaid_amount(&self) -> Option<f64> {
        self.prepaid_amount
    }

    /// Returns `cbc:PayableRoundingAmount`.
    ///
    /// PHP equivalent: `LegalMonetaryTotal::getPayableRoundingAmount()`.
    #[must_use]
    pub fn payable_rounding_amount(&self) -> Option<f64> {
        self.payable_rounding_amount
    }

    /// Returns `cbc:PayableAmount`. PHP equivalent: `LegalMonetaryTotal::getPayableAmount()`.
    #[must_use]
    pub fn payable_amount(&self) -> Option<f64> {
        self.payable_amount
    }
}
