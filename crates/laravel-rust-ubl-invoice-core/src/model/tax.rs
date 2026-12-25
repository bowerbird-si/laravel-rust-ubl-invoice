//! Tax scheme, tax category, classified tax category, tax subtotal, and tax total models.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT).

use crate::Decimal;
use crate::UblError;
use crate::codelists::UNCL5305;

/// Tax scheme (`cac:TaxScheme`).
///
/// PHP equivalent: `NumNum\UBL\TaxScheme`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TaxScheme {
    pub(crate) id: Option<String>,
    pub(crate) name: Option<String>,
    pub(crate) tax_type_code: Option<String>,
    pub(crate) currency_code: Option<String>,
}

impl TaxScheme {
    /// Creates an empty [`TaxScheme`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:ID` (for example `"VAT"`). PHP equivalent: `TaxScheme::setId()`.
    #[must_use]
    pub fn with_id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Sets `cbc:Name`. PHP equivalent: `TaxScheme::setName()`.
    #[must_use]
    pub fn with_name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Sets `cbc:TaxTypeCode`. PHP equivalent: `TaxScheme::setTaxTypeCode()`.
    #[must_use]
    pub fn with_tax_type_code(mut self, value: impl Into<String>) -> Self {
        self.tax_type_code = Some(value.into());
        self
    }

    /// Sets `cbc:CurrencyCode`. PHP equivalent: `TaxScheme::setCurrencyCode()`.
    #[must_use]
    pub fn with_currency_code(mut self, value: impl Into<String>) -> Self {
        self.currency_code = Some(value.into());
        self
    }

    /// Returns `cbc:ID`. PHP equivalent: `TaxScheme::getId()`.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// Returns `cbc:Name`. PHP equivalent: `TaxScheme::getName()`.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Returns `cbc:TaxTypeCode`. PHP equivalent: `TaxScheme::getTaxTypeCode()`.
    #[must_use]
    pub fn tax_type_code(&self) -> Option<&str> {
        self.tax_type_code.as_deref()
    }

    /// Returns `cbc:CurrencyCode`. PHP equivalent: `TaxScheme::getCurrencyCode()`.
    #[must_use]
    pub fn currency_code(&self) -> Option<&str> {
        self.currency_code.as_deref()
    }
}

/// Default `cbc:ID` attributes for [`TaxCategory`].
pub(crate) fn default_tax_category_id_attributes() -> Vec<(String, String)> {
    vec![
        ("schemeID".to_owned(), UNCL5305::UNCL5305.to_owned()),
        ("schemeName".to_owned(), "Duty or tax or fee category".to_owned()),
    ]
}

fn php_non_empty_id(id: Option<&str>) -> Option<&str> {
    match id {
        Some(s) if !s.is_empty() && s != "0" => Some(s),
        _ => None,
    }
}

/// Tax category (`cac:TaxCategory`).
///
/// Defaults `id_attributes` to `schemeID="UNCL5305"` and `schemeName="Duty or tax or fee category"`.
/// Pass an empty attribute list via [`TaxCategory::with_id_attributes`] for Peppol BIS 3.0 / EN 16931.
///
/// PHP equivalent: `NumNum\UBL\TaxCategory`.
#[derive(Clone, Debug, PartialEq)]
pub struct TaxCategory {
    pub(crate) id: Option<String>,
    pub(crate) id_attributes: Vec<(String, String)>,
    pub(crate) name: Option<String>,
    pub(crate) percent: Option<Decimal>,
    pub(crate) tax_scheme: Option<TaxScheme>,
    pub(crate) tax_exemption_reason: Option<String>,
    pub(crate) tax_exemption_reason_code: Option<String>,
}

impl Default for TaxCategory {
    fn default() -> Self {
        Self {
            id: None,
            id_attributes: default_tax_category_id_attributes(),
            name: None,
            percent: None,
            tax_scheme: None,
            tax_exemption_reason: None,
            tax_exemption_reason_code: None,
        }
    }
}

impl TaxCategory {
    /// Creates a [`TaxCategory`] with default `UNCL5305` ID attributes.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:ID`. PHP equivalent: `TaxCategory::setId($id)`.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Replaces the XML attributes emitted on `cbc:ID`. Pass `Vec::new()` to omit attributes.
    ///
    /// PHP equivalent: `TaxCategory::setId($id, $attributes)`.
    #[must_use]
    pub fn with_id_attributes(mut self, attributes: Vec<(String, String)>) -> Self {
        self.id_attributes = attributes;
        self
    }

    /// Sets `cbc:Name`. PHP equivalent: `TaxCategory::setName()`.
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets `cbc:Percent`. PHP equivalent: `TaxCategory::setPercent()`.
    #[must_use]
    pub fn with_percent(mut self, percent: impl Into<Decimal>) -> Self {
        self.percent = Some(percent.into());
        self
    }

    /// Sets `cac:TaxScheme`. PHP equivalent: `TaxCategory::setTaxScheme()`.
    #[must_use]
    pub fn with_tax_scheme(mut self, scheme: TaxScheme) -> Self {
        self.tax_scheme = Some(scheme);
        self
    }

    /// Sets `cbc:TaxExemptionReason`. PHP equivalent: `TaxCategory::setTaxExemptionReason()`.
    #[must_use]
    pub fn with_tax_exemption_reason(mut self, reason: impl Into<String>) -> Self {
        self.tax_exemption_reason = Some(reason.into());
        self
    }

    /// Sets `cbc:TaxExemptionReasonCode`. PHP equivalent: `TaxCategory::setTaxExemptionReasonCode()`.
    #[must_use]
    pub fn with_tax_exemption_reason_code(mut self, code: impl Into<String>) -> Self {
        self.tax_exemption_reason_code = Some(code.into());
        self
    }

    /// Returns the effective tax category ID, falling back to `"S"` when `percent > 0` or `"Z"`
    /// when `percent <= 0` if `id` is unset or empty.
    ///
    /// PHP equivalent: `TaxCategory::getId()`.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        if let Some(id) = php_non_empty_id(self.id.as_deref()) {
            return Some(id);
        }
        self.percent.as_ref().map(|p| {
            if p.is_negative() || p.is_zero() {
                UNCL5305::ZERO_RATED_GOODS
            } else {
                UNCL5305::STANDARD_RATE
            }
        })
    }

    /// Returns the XML attributes on `cbc:ID`.
    #[must_use]
    pub fn id_attributes(&self) -> &[(String, String)] {
        &self.id_attributes
    }

    /// Returns `cbc:Name`. PHP equivalent: `TaxCategory::getName()`.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Returns `cbc:Percent`. PHP equivalent: `TaxCategory::getPercent()`.
    #[must_use]
    pub fn percent(&self) -> Option<&Decimal> {
        self.percent.as_ref()
    }

    /// Returns `cac:TaxScheme`. PHP equivalent: `TaxCategory::getTaxScheme()`.
    #[must_use]
    pub fn tax_scheme(&self) -> Option<&TaxScheme> {
        self.tax_scheme.as_ref()
    }

    /// Returns `cbc:TaxExemptionReason`. PHP equivalent: `TaxCategory::getTaxExemptionReason()`.
    #[must_use]
    pub fn tax_exemption_reason(&self) -> Option<&str> {
        self.tax_exemption_reason.as_deref()
    }

    /// Returns `cbc:TaxExemptionReasonCode`.
    ///
    /// PHP equivalent: `TaxCategory::getTaxExemptionReasonCode()`.
    #[must_use]
    pub fn tax_exemption_reason_code(&self) -> Option<&str> {
        self.tax_exemption_reason_code.as_deref()
    }

    /// Validates that an effective category ID can be resolved.
    ///
    /// PHP equivalent: `TaxCategory::validate()`.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.id().is_none() {
            return Err(UblError::Validation("Missing taxcategory id".to_owned()));
        }
        // The schema requires the scheme, which PHP's check leaves out.
        if self.tax_scheme.is_none() {
            return Err(UblError::Validation("Missing taxcategory taxscheme".to_owned()));
        }
        Ok(())
    }
}

/// Line-item classified tax category (`cac:ClassifiedTaxCategory`).
///
/// PHP equivalent: `NumNum\UBL\ClassifiedTaxCategory`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClassifiedTaxCategory {
    pub(crate) id: Option<String>,
    pub(crate) name: Option<String>,
    pub(crate) percent: Option<Decimal>,
    pub(crate) tax_scheme: Option<TaxScheme>,
    pub(crate) tax_exemption_reason: Option<String>,
    pub(crate) tax_exemption_reason_code: Option<String>,
    pub(crate) scheme_id: Option<String>,
    pub(crate) scheme_name: Option<String>,
}

impl ClassifiedTaxCategory {
    /// Creates an empty [`ClassifiedTaxCategory`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:ID`. PHP equivalent: `ClassifiedTaxCategory::setId()`.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets `cbc:Name`. PHP equivalent: `ClassifiedTaxCategory::setName()`.
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets `cbc:Percent`. PHP equivalent: `ClassifiedTaxCategory::setPercent()`.
    #[must_use]
    pub fn with_percent(mut self, percent: impl Into<Decimal>) -> Self {
        self.percent = Some(percent.into());
        self
    }

    /// Sets `cac:TaxScheme`. PHP equivalent: `ClassifiedTaxCategory::setTaxScheme()`.
    #[must_use]
    pub fn with_tax_scheme(mut self, scheme: TaxScheme) -> Self {
        self.tax_scheme = Some(scheme);
        self
    }

    /// Sets `cbc:TaxExemptionReason`.
    ///
    /// PHP equivalent: `ClassifiedTaxCategory::setTaxExemptionReason()`.
    #[must_use]
    pub fn with_tax_exemption_reason(mut self, reason: impl Into<String>) -> Self {
        self.tax_exemption_reason = Some(reason.into());
        self
    }

    /// Sets `cbc:TaxExemptionReasonCode`.
    ///
    /// PHP equivalent: `ClassifiedTaxCategory::setTaxExemptionReasonCode()`.
    #[must_use]
    pub fn with_tax_exemption_reason_code(mut self, code: impl Into<String>) -> Self {
        self.tax_exemption_reason_code = Some(code.into());
        self
    }

    /// Sets the `schemeID` attribute on `cbc:ID`.
    ///
    /// PHP equivalent: `ClassifiedTaxCategory::setSchemeId()`.
    #[must_use]
    pub fn with_scheme_id(mut self, scheme_id: impl Into<String>) -> Self {
        self.scheme_id = Some(scheme_id.into());
        self
    }

    /// Sets the `schemeName` attribute on `cbc:ID`.
    ///
    /// PHP equivalent: `ClassifiedTaxCategory::setSchemeName()`.
    #[must_use]
    pub fn with_scheme_name(mut self, scheme_name: impl Into<String>) -> Self {
        self.scheme_name = Some(scheme_name.into());
        self
    }

    /// Returns the effective category ID, falling back to `"S"` or `"Z"` from `percent`.
    ///
    /// PHP equivalent: `ClassifiedTaxCategory::getId()`.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        if let Some(id) = php_non_empty_id(self.id.as_deref()) {
            return Some(id);
        }
        self.percent.as_ref().map(|p| {
            if p.is_negative() || p.is_zero() {
                UNCL5305::ZERO_RATED_GOODS
            } else {
                UNCL5305::STANDARD_RATE
            }
        })
    }

    /// Returns `cbc:Name`. PHP equivalent: `ClassifiedTaxCategory::getName()`.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Returns `cbc:Percent`. PHP equivalent: `ClassifiedTaxCategory::getPercent()`.
    #[must_use]
    pub fn percent(&self) -> Option<&Decimal> {
        self.percent.as_ref()
    }

    /// Returns `cac:TaxScheme`. PHP equivalent: `ClassifiedTaxCategory::getTaxScheme()`.
    #[must_use]
    pub fn tax_scheme(&self) -> Option<&TaxScheme> {
        self.tax_scheme.as_ref()
    }

    /// Returns `cbc:TaxExemptionReason`.
    ///
    /// PHP equivalent: `ClassifiedTaxCategory::getTaxExemptionReason()`.
    #[must_use]
    pub fn tax_exemption_reason(&self) -> Option<&str> {
        self.tax_exemption_reason.as_deref()
    }

    /// Returns `cbc:TaxExemptionReasonCode`.
    ///
    /// PHP equivalent: `ClassifiedTaxCategory::getTaxExemptionReasonCode()`.
    #[must_use]
    pub fn tax_exemption_reason_code(&self) -> Option<&str> {
        self.tax_exemption_reason_code.as_deref()
    }

    /// Returns `schemeID`. PHP equivalent: `ClassifiedTaxCategory::getSchemeId()`.
    #[must_use]
    pub fn scheme_id(&self) -> Option<&str> {
        self.scheme_id.as_deref()
    }

    /// Returns `schemeName`. PHP equivalent: `ClassifiedTaxCategory::getSchemeName()`.
    #[must_use]
    pub fn scheme_name(&self) -> Option<&str> {
        self.scheme_name.as_deref()
    }

    /// Validates that an effective category ID can be resolved.
    ///
    /// PHP equivalent: `ClassifiedTaxCategory::validate()`.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.id().is_none() {
            return Err(UblError::Validation("Missing taxcategory id".to_owned()));
        }
        // The schema requires the scheme, which PHP's check leaves out.
        if self.tax_scheme.is_none() {
            return Err(UblError::Validation("Missing taxcategory taxscheme".to_owned()));
        }
        Ok(())
    }
}

/// Tax subtotal breakdown (`cac:TaxSubtotal`).
///
/// PHP equivalent: `NumNum\UBL\TaxSubTotal`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TaxSubTotal {
    pub(crate) taxable_amount: Option<Decimal>,
    pub(crate) tax_amount: Option<Decimal>,
    pub(crate) tax_category: Option<TaxCategory>,
    pub(crate) percent: Option<Decimal>,
}

impl TaxSubTotal {
    /// Creates an empty [`TaxSubTotal`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:TaxableAmount`. PHP equivalent: `TaxSubTotal::setTaxableAmount()`.
    #[must_use]
    pub fn with_taxable_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.taxable_amount = Some(amount.into());
        self
    }

    /// Sets `cbc:TaxAmount`. PHP equivalent: `TaxSubTotal::setTaxAmount()`.
    #[must_use]
    pub fn with_tax_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.tax_amount = Some(amount.into());
        self
    }

    /// Sets `cac:TaxCategory`. PHP equivalent: `TaxSubTotal::setTaxCategory()`.
    #[must_use]
    pub fn with_tax_category(mut self, category: TaxCategory) -> Self {
        self.tax_category = Some(category);
        self
    }

    /// Sets optional `cbc:Percent`. PHP equivalent: `TaxSubTotal::setPercent()`.
    #[must_use]
    pub fn with_percent(mut self, percent: impl Into<Decimal>) -> Self {
        self.percent = Some(percent.into());
        self
    }

    /// Returns `cbc:TaxableAmount`. PHP equivalent: `TaxSubTotal::getTaxableAmount()`.
    #[must_use]
    pub fn taxable_amount(&self) -> Option<&Decimal> {
        self.taxable_amount.as_ref()
    }

    /// Returns `cbc:TaxAmount`. PHP equivalent: `TaxSubTotal::getTaxAmount()`.
    #[must_use]
    pub fn tax_amount(&self) -> Option<&Decimal> {
        self.tax_amount.as_ref()
    }

    /// Returns `cac:TaxCategory`. PHP equivalent: `TaxSubTotal::getTaxCategory()`.
    #[must_use]
    pub fn tax_category(&self) -> Option<&TaxCategory> {
        self.tax_category.as_ref()
    }

    /// Returns `cbc:Percent`. PHP equivalent: `TaxSubTotal::getPercent()`.
    #[must_use]
    pub fn percent(&self) -> Option<&Decimal> {
        self.percent.as_ref()
    }

    /// Validates required fields (`taxable_amount`, `tax_amount`, `tax_category`).
    ///
    /// PHP equivalent: `TaxSubTotal::validate()`.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.taxable_amount.is_none() {
            return Err(UblError::Validation(
                "Missing taxsubtotal taxableAmount".to_owned(),
            ));
        }
        if self.tax_amount.is_none() {
            return Err(UblError::Validation("Missing taxsubtotal taxamount".to_owned()));
        }
        if self.tax_category.is_none() {
            return Err(UblError::Validation("Missing taxsubtotal taxcategory".to_owned()));
        }
        Ok(())
    }
}

/// Tax total (`cac:TaxTotal`).
///
/// PHP equivalent: `NumNum\UBL\TaxTotal`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TaxTotal {
    pub(crate) tax_amount: Option<Decimal>,
    pub(crate) tax_sub_totals: Vec<TaxSubTotal>,
}

impl TaxTotal {
    /// Creates an empty [`TaxTotal`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:TaxAmount`. PHP equivalent: `TaxTotal::setTaxAmount()`.
    #[must_use]
    pub fn with_tax_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.tax_amount = Some(amount.into());
        self
    }

    /// Replaces `cac:TaxSubtotal` entries. PHP equivalent: `TaxTotal::setTaxSubTotals()`.
    #[must_use]
    pub fn with_tax_sub_totals(mut self, subtotals: Vec<TaxSubTotal>) -> Self {
        self.tax_sub_totals = subtotals;
        self
    }

    /// Appends a `cac:TaxSubtotal`. PHP equivalent: `TaxTotal::addTaxSubTotal()`.
    #[must_use]
    pub fn add_tax_sub_total(mut self, subtotal: TaxSubTotal) -> Self {
        self.tax_sub_totals.push(subtotal);
        self
    }

    /// Returns `cbc:TaxAmount`. PHP equivalent: `TaxTotal::getTaxAmount()`.
    #[must_use]
    pub fn tax_amount(&self) -> Option<&Decimal> {
        self.tax_amount.as_ref()
    }

    /// Returns `cac:TaxSubtotal` entries. PHP equivalent: `TaxTotal::getTaxSubTotals()`.
    #[must_use]
    pub fn tax_sub_totals(&self) -> &[TaxSubTotal] {
        &self.tax_sub_totals
    }

    /// Validates that `tax_amount` is present.
    ///
    /// PHP equivalent: `TaxTotal::validate()`.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.tax_amount.is_none() {
            return Err(UblError::Validation("Missing taxtotal taxamount".to_owned()));
        }
        Ok(())
    }
}
