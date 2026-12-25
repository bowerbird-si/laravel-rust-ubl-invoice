//! Item, additional item property, commodity classification, price, and allowance/charge models.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT).

use std::fmt;

use crate::codelists::UnitCode;
use crate::model::{ClassifiedTaxCategory, Country, TaxCategory};
use crate::{Decimal, UblError};

/// Allowance or charge reason code (`cbc:AllowanceChargeReasonCode`).
///
/// PHP accepts either numeric UNCL5189/7161 codes (as `int`) or string codes (for example `"FC"`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReasonCode {
    /// Numeric reason code (for example `95` for discount).
    Numeric(i64),
    /// Alphanumeric reason code (for example `"FC"` for freight service).
    Text(String),
}

impl ReasonCode {
    /// Parses a reason code string as PHP's `AllowanceCharge::parseAllowanceChargeReasonCode` does:
    /// a whole number with PHP's whitespace around it and an optional sign is a number, and any other
    /// text stays as it is. PHP also cuts `"1.5"` to `1` and reads `"1e3"` as `1000`; those stay text.
    #[must_use]
    pub fn parse(value: &str) -> Self {
        let trimmed = value.trim_matches(is_php_space);
        let digits = trimmed.strip_prefix(['+', '-']).unwrap_or(trimmed);
        if !digits.is_empty()
            && digits.bytes().all(|b| b.is_ascii_digit())
            && let Ok(num) = trimmed.parse::<i64>()
        {
            return Self::Numeric(num);
        }
        Self::Text(value.to_owned())
    }
}

fn is_php_space(ch: char) -> bool {
    matches!(ch, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}')
}

impl fmt::Display for ReasonCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Numeric(n) => write!(f, "{n}"),
            Self::Text(s) => f.write_str(s),
        }
    }
}

impl From<i64> for ReasonCode {
    fn from(value: i64) -> Self {
        Self::Numeric(value)
    }
}

impl From<i32> for ReasonCode {
    fn from(value: i32) -> Self {
        Self::Numeric(i64::from(value))
    }
}

impl From<&str> for ReasonCode {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for ReasonCode {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

/// Allowance (discount) or charge (surcharge) (`cac:AllowanceCharge`).
///
/// PHP equivalent: `NumNum\UBL\AllowanceCharge`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AllowanceCharge {
    pub(crate) charge_indicator: bool,
    pub(crate) allowance_charge_reason_code: Option<ReasonCode>,
    pub(crate) allowance_charge_reason: Option<String>,
    pub(crate) multiplier_factor_numeric: Option<Decimal>,
    pub(crate) base_amount: Option<Decimal>,
    pub(crate) amount: Option<Decimal>,
    pub(crate) tax_category: Option<TaxCategory>,
}

impl AllowanceCharge {
    /// Creates an empty [`AllowanceCharge`] with `charge_indicator = false` (allowance).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:ChargeIndicator` (`true` for charge, `false` for allowance).
    ///
    /// PHP equivalent: `AllowanceCharge::setChargeIndicator()`.
    #[must_use]
    pub fn with_charge_indicator(mut self, is_charge: bool) -> Self {
        self.charge_indicator = is_charge;
        self
    }

    /// Sets `cbc:AllowanceChargeReasonCode`.
    ///
    /// PHP equivalent: `AllowanceCharge::setAllowanceChargeReasonCode()`.
    #[must_use]
    pub fn with_allowance_charge_reason_code(mut self, code: impl Into<ReasonCode>) -> Self {
        self.allowance_charge_reason_code = Some(code.into());
        self
    }

    /// Sets `cbc:AllowanceChargeReason`.
    ///
    /// PHP equivalent: `AllowanceCharge::setAllowanceChargeReason()`.
    #[must_use]
    pub fn with_allowance_charge_reason(mut self, reason: impl Into<String>) -> Self {
        self.allowance_charge_reason = Some(reason.into());
        self
    }

    /// Sets `cbc:MultiplierFactorNumeric`.
    ///
    /// PHP equivalent: `AllowanceCharge::setMultiplierFactorNumeric()`.
    #[must_use]
    pub fn with_multiplier_factor_numeric(mut self, factor: impl Into<Decimal>) -> Self {
        self.multiplier_factor_numeric = Some(factor.into());
        self
    }

    /// Sets `cbc:BaseAmount`. PHP equivalent: `AllowanceCharge::setBaseAmount()`.
    #[must_use]
    pub fn with_base_amount(mut self, base_amount: impl Into<Decimal>) -> Self {
        self.base_amount = Some(base_amount.into());
        self
    }

    /// Sets `cbc:Amount`. PHP equivalent: `AllowanceCharge::setAmount()`.
    #[must_use]
    pub fn with_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.amount = Some(amount.into());
        self
    }

    /// Sets `cac:TaxCategory`. PHP equivalent: `AllowanceCharge::setTaxCategory()`.
    #[must_use]
    pub fn with_tax_category(mut self, tax_category: TaxCategory) -> Self {
        self.tax_category = Some(tax_category);
        self
    }

    /// Returns `cbc:ChargeIndicator`. PHP equivalent: `AllowanceCharge::isChargeIndicator()`.
    #[must_use]
    pub fn is_charge_indicator(&self) -> bool {
        self.charge_indicator
    }

    /// Returns `cbc:AllowanceChargeReasonCode`.
    ///
    /// PHP equivalent: `AllowanceCharge::getAllowanceChargeReasonCode()`.
    #[must_use]
    pub fn allowance_charge_reason_code(&self) -> Option<&ReasonCode> {
        self.allowance_charge_reason_code.as_ref()
    }

    /// Returns `cbc:AllowanceChargeReason`.
    ///
    /// PHP equivalent: `AllowanceCharge::getAllowanceChargeReason()`.
    #[must_use]
    pub fn allowance_charge_reason(&self) -> Option<&str> {
        self.allowance_charge_reason.as_deref()
    }

    /// Returns `cbc:MultiplierFactorNumeric`.
    ///
    /// PHP equivalent: `AllowanceCharge::getMultiplierFactorNumeric()`.
    #[must_use]
    pub fn multiplier_factor_numeric(&self) -> Option<&Decimal> {
        self.multiplier_factor_numeric.as_ref()
    }

    /// Returns `cbc:BaseAmount`. PHP equivalent: `AllowanceCharge::getBaseAmount()`.
    #[must_use]
    pub fn base_amount(&self) -> Option<&Decimal> {
        self.base_amount.as_ref()
    }

    /// Returns `cbc:Amount`. PHP equivalent: `AllowanceCharge::getAmount()`.
    #[must_use]
    pub fn amount(&self) -> Option<&Decimal> {
        self.amount.as_ref()
    }

    /// Returns `cac:TaxCategory`. PHP equivalent: `AllowanceCharge::getTaxCategory()`.
    #[must_use]
    pub fn tax_category(&self) -> Option<&TaxCategory> {
        self.tax_category.as_ref()
    }
}

/// Custom name/value property attached to an [`Item`] (`cac:AdditionalItemProperty`).
///
/// PHP equivalent: `NumNum\UBL\AdditionalItemProperty`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AdditionalItemProperty {
    pub(crate) name: Option<String>,
    pub(crate) value: Option<String>,
}

impl AdditionalItemProperty {
    /// Creates an empty [`AdditionalItemProperty`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:Name`. PHP equivalent: `AdditionalItemProperty::setName()`.
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets `cbc:Value`. PHP equivalent: `AdditionalItemProperty::setValue()`.
    #[must_use]
    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Returns `cbc:Name`. PHP equivalent: `AdditionalItemProperty::getName()`.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Returns `cbc:Value`. PHP equivalent: `AdditionalItemProperty::getValue()`.
    #[must_use]
    pub fn value(&self) -> Option<&str> {
        self.value.as_deref()
    }

    /// Checks that `cbc:Name` is set, as the schema requires. PHP has no such check.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.name.is_none() {
            return Err(UblError::Validation(
                "Missing AdditionalItemProperty Name".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Commodity classification (`cac:CommodityClassification`).
///
/// PHP equivalent: `NumNum\UBL\CommodityClassification`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommodityClassification {
    pub(crate) item_classification_code: Option<String>,
    pub(crate) item_classification_list_id: Option<String>,
    pub(crate) item_classification_list_version_id: Option<String>,
}

impl CommodityClassification {
    /// Creates an empty [`CommodityClassification`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:ItemClassificationCode`.
    ///
    /// PHP equivalent: `CommodityClassification::setItemClassificationCode()`.
    #[must_use]
    pub fn with_item_classification_code(mut self, code: impl Into<String>) -> Self {
        self.item_classification_code = Some(code.into());
        self
    }

    /// Sets the `listID` attribute on `cbc:ItemClassificationCode`.
    ///
    /// PHP equivalent: `CommodityClassification::setItemClassificationListId()`.
    #[must_use]
    pub fn with_item_classification_list_id(mut self, list_id: impl Into<String>) -> Self {
        self.item_classification_list_id = Some(list_id.into());
        self
    }

    /// Sets the `listVersionID` attribute on `cbc:ItemClassificationCode`.
    ///
    /// PHP equivalent: `CommodityClassification::setItemClassificationListVersionId()`.
    #[must_use]
    pub fn with_item_classification_list_version_id(mut self, version_id: impl Into<String>) -> Self {
        self.item_classification_list_version_id = Some(version_id.into());
        self
    }

    /// Returns `cbc:ItemClassificationCode`.
    ///
    /// PHP equivalent: `CommodityClassification::getItemClassificationCode()`.
    #[must_use]
    pub fn item_classification_code(&self) -> Option<&str> {
        self.item_classification_code.as_deref()
    }

    /// Returns `listID`.
    ///
    /// PHP equivalent: `CommodityClassification::getItemClassificationListId()`.
    #[must_use]
    pub fn item_classification_list_id(&self) -> Option<&str> {
        self.item_classification_list_id.as_deref()
    }

    /// Returns `listVersionID`.
    ///
    /// PHP equivalent: `CommodityClassification::getItemClassificationListVersionId()`.
    #[must_use]
    pub fn item_classification_list_version_id(&self) -> Option<&str> {
        self.item_classification_list_version_id.as_deref()
    }
}

/// Line-item product or service details (`cac:Item`).
///
/// PHP equivalent: `NumNum\UBL\Item`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub(crate) description: Option<String>,
    pub(crate) name: Option<String>,
    pub(crate) buyers_item_identification: Option<String>,
    pub(crate) sellers_item_identification: Option<String>,
    pub(crate) standard_item_identification: Option<String>,
    pub(crate) standard_item_identification_attributes: Vec<(String, String)>,
    pub(crate) commodity_classification: Option<CommodityClassification>,
    pub(crate) classified_tax_category: Option<ClassifiedTaxCategory>,
    pub(crate) origin_country: Option<Country>,
    pub(crate) additional_item_properties: Vec<AdditionalItemProperty>,
}

impl Item {
    /// Creates an empty [`Item`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:Description`. PHP equivalent: `Item::setDescription()`.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets `cbc:Name`. PHP equivalent: `Item::setName()`.
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets `cac:BuyersItemIdentification/cbc:ID`.
    ///
    /// PHP equivalent: `Item::setBuyersItemIdentification()`.
    #[must_use]
    pub fn with_buyers_item_identification(mut self, id: impl Into<String>) -> Self {
        self.buyers_item_identification = Some(id.into());
        self
    }

    /// Sets `cac:SellersItemIdentification/cbc:ID`.
    ///
    /// PHP equivalent: `Item::setSellersItemIdentification()`.
    #[must_use]
    pub fn with_sellers_item_identification(mut self, id: impl Into<String>) -> Self {
        self.sellers_item_identification = Some(id.into());
        self
    }

    /// Sets `cac:StandardItemIdentification/cbc:ID`.
    ///
    /// PHP equivalent: `Item::setStandardItemIdentification($id)`.
    #[must_use]
    pub fn with_standard_item_identification(mut self, id: impl Into<String>) -> Self {
        self.standard_item_identification = Some(id.into());
        self
    }

    /// Sets `cac:StandardItemIdentification/cbc:ID` together with XML attributes (e.g. `schemeID`).
    ///
    /// PHP equivalent: `Item::setStandardItemIdentification($id, $attributes)`.
    #[must_use]
    pub fn with_standard_item_identification_and_attributes(
        mut self,
        id: impl Into<String>,
        attributes: Vec<(String, String)>,
    ) -> Self {
        self.standard_item_identification = Some(id.into());
        self.standard_item_identification_attributes = attributes;
        self
    }

    /// Sets `cac:OriginCountry`. PHP equivalent: `Item::setOriginCountry()`.
    #[must_use]
    pub fn with_origin_country(mut self, country: Country) -> Self {
        self.origin_country = Some(country);
        self
    }

    /// Sets `cac:CommodityClassification`. PHP equivalent: `Item::setCommodityClassification()`.
    #[must_use]
    pub fn with_commodity_classification(mut self, classification: CommodityClassification) -> Self {
        self.commodity_classification = Some(classification);
        self
    }

    /// Sets `cac:ClassifiedTaxCategory`. PHP equivalent: `Item::setClassifiedTaxCategory()`.
    #[must_use]
    pub fn with_classified_tax_category(mut self, category: ClassifiedTaxCategory) -> Self {
        self.classified_tax_category = Some(category);
        self
    }

    /// Sets `cac:AdditionalItemProperty` entries.
    ///
    /// PHP equivalent: `Item::setAdditionalItemProperties()`.
    #[must_use]
    pub fn with_additional_item_properties(mut self, properties: Vec<AdditionalItemProperty>) -> Self {
        self.additional_item_properties = properties;
        self
    }

    /// Appends a single [`AdditionalItemProperty`].
    #[must_use]
    pub fn add_additional_item_property(mut self, property: AdditionalItemProperty) -> Self {
        self.additional_item_properties.push(property);
        self
    }

    /// Returns `cbc:Description`. PHP equivalent: `Item::getDescription()`.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Returns `cbc:Name`. PHP equivalent: `Item::getName()`.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Returns `cac:BuyersItemIdentification/cbc:ID`.
    ///
    /// PHP equivalent: `Item::getBuyersItemIdentification()`.
    #[must_use]
    pub fn buyers_item_identification(&self) -> Option<&str> {
        self.buyers_item_identification.as_deref()
    }

    /// Returns `cac:SellersItemIdentification/cbc:ID`.
    ///
    /// PHP equivalent: `Item::getSellersItemIdentification()`.
    #[must_use]
    pub fn sellers_item_identification(&self) -> Option<&str> {
        self.sellers_item_identification.as_deref()
    }

    /// Returns `cac:StandardItemIdentification/cbc:ID`.
    ///
    /// PHP equivalent: `Item::getStandardItemIdentification()`.
    #[must_use]
    pub fn standard_item_identification(&self) -> Option<&str> {
        self.standard_item_identification.as_deref()
    }

    /// Returns the XML attributes on `cac:StandardItemIdentification/cbc:ID`.
    #[must_use]
    pub fn standard_item_identification_attributes(&self) -> &[(String, String)] {
        &self.standard_item_identification_attributes
    }

    /// Returns `cac:OriginCountry`. PHP equivalent: `Item::getOriginCountry()`.
    #[must_use]
    pub fn origin_country(&self) -> Option<&Country> {
        self.origin_country.as_ref()
    }

    /// Returns `cac:CommodityClassification`.
    ///
    /// PHP equivalent: `Item::getCommodityClassification()`.
    #[must_use]
    pub fn commodity_classification(&self) -> Option<&CommodityClassification> {
        self.commodity_classification.as_ref()
    }

    /// Returns `cac:ClassifiedTaxCategory`.
    ///
    /// PHP equivalent: `Item::getClassifiedTaxCategory()`.
    #[must_use]
    pub fn classified_tax_category(&self) -> Option<&ClassifiedTaxCategory> {
        self.classified_tax_category.as_ref()
    }

    /// Returns `cac:AdditionalItemProperty` entries.
    ///
    /// PHP equivalent: `Item::getAdditionalItemProperties()`.
    #[must_use]
    pub fn additional_item_properties(&self) -> &[AdditionalItemProperty] {
        &self.additional_item_properties
    }
}

/// Line-item price details (`cac:Price`).
///
/// Defaults `unit_code` to [`UnitCode::UNIT`] (`"C62"`).
///
/// PHP equivalent: `NumNum\UBL\Price`.
#[derive(Clone, Debug, PartialEq)]
pub struct Price {
    pub(crate) price_amount: Option<Decimal>,
    pub(crate) base_quantity: Option<Decimal>,
    pub(crate) unit_code: Option<String>,
    pub(crate) unit_code_list_id: Option<String>,
    pub(crate) allowance_charge: Option<AllowanceCharge>,
}

impl Default for Price {
    fn default() -> Self {
        Self {
            price_amount: None,
            base_quantity: None,
            unit_code: Some(UnitCode::UNIT.to_owned()),
            unit_code_list_id: None,
            allowance_charge: None,
        }
    }
}

impl Price {
    /// Creates a [`Price`] with default `unit_code = "C62"`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:PriceAmount`. PHP equivalent: `Price::setPriceAmount()`.
    #[must_use]
    pub fn with_price_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.price_amount = Some(amount.into());
        self
    }

    /// Sets `cbc:BaseQuantity`. PHP equivalent: `Price::setBaseQuantity()`.
    #[must_use]
    pub fn with_base_quantity(mut self, quantity: impl Into<Decimal>) -> Self {
        self.base_quantity = Some(quantity.into());
        self
    }

    /// Sets the `unitCode` attribute on `cbc:BaseQuantity`. PHP equivalent: `Price::setUnitCode()`.
    #[must_use]
    pub fn with_unit_code(mut self, unit_code: impl Into<String>) -> Self {
        self.unit_code = Some(unit_code.into());
        self
    }

    /// Sets the `unitCodeListID` attribute on `cbc:BaseQuantity`.
    ///
    /// PHP equivalent: `Price::setUnitCodeListId()`.
    #[must_use]
    pub fn with_unit_code_list_id(mut self, list_id: impl Into<String>) -> Self {
        self.unit_code_list_id = Some(list_id.into());
        self
    }

    /// Sets `cac:AllowanceCharge` on the price. PHP equivalent: `Price::setAllowanceCharge()`.
    #[must_use]
    pub fn with_allowance_charge(mut self, allowance_charge: AllowanceCharge) -> Self {
        self.allowance_charge = Some(allowance_charge);
        self
    }

    /// Returns `cbc:PriceAmount`. PHP equivalent: `Price::getPriceAmount()`.
    #[must_use]
    pub fn price_amount(&self) -> Option<&Decimal> {
        self.price_amount.as_ref()
    }

    /// Returns `cbc:BaseQuantity`. PHP equivalent: `Price::getBaseQuantity()`.
    #[must_use]
    pub fn base_quantity(&self) -> Option<&Decimal> {
        self.base_quantity.as_ref()
    }

    /// Returns `unitCode`. PHP equivalent: `Price::getUnitCode()`.
    #[must_use]
    pub fn unit_code(&self) -> Option<&str> {
        self.unit_code.as_deref()
    }

    /// Returns `unitCodeListID`. PHP equivalent: `Price::getUnitCodeListId()`.
    #[must_use]
    pub fn unit_code_list_id(&self) -> Option<&str> {
        self.unit_code_list_id.as_deref()
    }

    /// Returns `cac:AllowanceCharge`. PHP equivalent: `Price::getAllowanceCharge()`.
    #[must_use]
    pub fn allowance_charge(&self) -> Option<&AllowanceCharge> {
        self.allowance_charge.as_ref()
    }
}
