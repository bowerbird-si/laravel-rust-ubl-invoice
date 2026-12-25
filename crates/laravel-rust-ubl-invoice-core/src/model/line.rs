//! Invoice, credit note, and debit note line models.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT).

use crate::Decimal;
use crate::codelists::UnitCode;
use crate::model::{AllowanceCharge, InvoicePeriod, Item, OrderLineReference, Price, TaxTotal};

/// Line item of an [`crate::Invoice`] (`cac:InvoiceLine`).
///
/// Defaults `unit_code` to [`UnitCode::UNIT`] (`"C62"`).
///
/// PHP equivalent: `NumNum\UBL\InvoiceLine`.
#[derive(Clone, Debug, PartialEq)]
pub struct InvoiceLine {
    pub(crate) id: Option<String>,
    pub(crate) invoiced_quantity: Option<Decimal>,
    pub(crate) line_extension_amount: Option<Decimal>,
    pub(crate) unit_code: Option<String>,
    pub(crate) unit_code_list_id: Option<String>,
    pub(crate) tax_total: Option<TaxTotal>,
    pub(crate) invoice_period: Option<InvoicePeriod>,
    pub(crate) order_line_reference: Option<OrderLineReference>,
    pub(crate) note: Option<String>,
    pub(crate) item: Option<Item>,
    pub(crate) price: Option<Price>,
    pub(crate) accounting_cost_code: Option<String>,
    pub(crate) accounting_cost: Option<String>,
    pub(crate) allowance_charges: Vec<AllowanceCharge>,
}

impl Default for InvoiceLine {
    fn default() -> Self {
        Self {
            id: None,
            invoiced_quantity: None,
            line_extension_amount: None,
            unit_code: Some(UnitCode::UNIT.to_owned()),
            unit_code_list_id: None,
            tax_total: None,
            invoice_period: None,
            order_line_reference: None,
            note: None,
            item: None,
            price: None,
            accounting_cost_code: None,
            accounting_cost: None,
            allowance_charges: Vec::new(),
        }
    }
}

impl InvoiceLine {
    /// Creates an [`InvoiceLine`] with default `unit_code = "C62"`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:ID`. PHP equivalent: `InvoiceLine::setId()`.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets `cbc:InvoicedQuantity`. PHP equivalent: `InvoiceLine::setInvoicedQuantity()`.
    #[must_use]
    pub fn with_invoiced_quantity(mut self, quantity: impl Into<Decimal>) -> Self {
        self.invoiced_quantity = Some(quantity.into());
        self
    }

    /// Sets `cbc:LineExtensionAmount`. PHP equivalent: `InvoiceLine::setLineExtensionAmount()`.
    #[must_use]
    pub fn with_line_extension_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.line_extension_amount = Some(amount.into());
        self
    }

    /// Sets the `unitCode` attribute on the quantity element.
    ///
    /// PHP equivalent: `InvoiceLine::setUnitCode()`.
    #[must_use]
    pub fn with_unit_code(mut self, unit_code: impl Into<String>) -> Self {
        self.unit_code = Some(unit_code.into());
        self
    }

    /// Sets the `unitCodeListID` attribute on the quantity element.
    ///
    /// PHP equivalent: `InvoiceLine::setUnitCodeListId()`.
    #[must_use]
    pub fn with_unit_code_list_id(mut self, list_id: impl Into<String>) -> Self {
        self.unit_code_list_id = Some(list_id.into());
        self
    }

    /// Sets line-level `cac:TaxTotal`. PHP equivalent: `InvoiceLine::setTaxTotal()`.
    #[must_use]
    pub fn with_tax_total(mut self, tax_total: TaxTotal) -> Self {
        self.tax_total = Some(tax_total);
        self
    }

    /// Sets line-level `cac:InvoicePeriod`. PHP equivalent: `InvoiceLine::setInvoicePeriod()`.
    #[must_use]
    pub fn with_invoice_period(mut self, period: InvoicePeriod) -> Self {
        self.invoice_period = Some(period);
        self
    }

    /// Sets `cac:OrderLineReference`. PHP equivalent: `InvoiceLine::setOrderLineReference()`.
    #[must_use]
    pub fn with_order_line_reference(mut self, reference: OrderLineReference) -> Self {
        self.order_line_reference = Some(reference);
        self
    }

    /// Sets `cbc:Note`. PHP equivalent: `InvoiceLine::setNote()`.
    #[must_use]
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Sets `cac:Item`. PHP equivalent: `InvoiceLine::setItem()`.
    #[must_use]
    pub fn with_item(mut self, item: Item) -> Self {
        self.item = Some(item);
        self
    }

    /// Sets `cac:Price`. PHP equivalent: `InvoiceLine::setPrice()`.
    #[must_use]
    pub fn with_price(mut self, price: Price) -> Self {
        self.price = Some(price);
        self
    }

    /// Sets `cbc:AccountingCostCode`. PHP equivalent: `InvoiceLine::setAccountingCostCode()`.
    #[must_use]
    pub fn with_accounting_cost_code(mut self, code: impl Into<String>) -> Self {
        self.accounting_cost_code = Some(code.into());
        self
    }

    /// Sets `cbc:AccountingCost`. PHP equivalent: `InvoiceLine::setAccountingCost()`.
    #[must_use]
    pub fn with_accounting_cost(mut self, cost: impl Into<String>) -> Self {
        self.accounting_cost = Some(cost.into());
        self
    }

    /// Sets line-level `cac:AllowanceCharge` items.
    ///
    /// PHP equivalent: `InvoiceLine::setAllowanceCharges()`.
    #[must_use]
    pub fn with_allowance_charges(mut self, charges: Vec<AllowanceCharge>) -> Self {
        self.allowance_charges = charges;
        self
    }

    /// Appends a single line-level `cac:AllowanceCharge`.
    #[must_use]
    pub fn add_allowance_charge(mut self, charge: AllowanceCharge) -> Self {
        self.allowance_charges.push(charge);
        self
    }

    /// Returns `cbc:ID`. PHP equivalent: `InvoiceLine::getId()`.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// Returns `cbc:InvoicedQuantity`. PHP equivalent: `InvoiceLine::getInvoicedQuantity()`.
    #[must_use]
    pub fn invoiced_quantity(&self) -> Option<&Decimal> {
        self.invoiced_quantity.as_ref()
    }

    /// Returns `cbc:LineExtensionAmount`.
    ///
    /// PHP equivalent: `InvoiceLine::getLineExtensionAmount()`.
    #[must_use]
    pub fn line_extension_amount(&self) -> Option<&Decimal> {
        self.line_extension_amount.as_ref()
    }

    /// Returns `unitCode`. PHP equivalent: `InvoiceLine::getUnitCode()`.
    #[must_use]
    pub fn unit_code(&self) -> Option<&str> {
        self.unit_code.as_deref()
    }

    /// Returns `unitCodeListID`. PHP equivalent: `InvoiceLine::getUnitCodeListId()`.
    #[must_use]
    pub fn unit_code_list_id(&self) -> Option<&str> {
        self.unit_code_list_id.as_deref()
    }

    /// Returns line-level `cac:TaxTotal`. PHP equivalent: `InvoiceLine::getTaxTotal()`.
    #[must_use]
    pub fn tax_total(&self) -> Option<&TaxTotal> {
        self.tax_total.as_ref()
    }

    /// Returns line-level `cac:InvoicePeriod`. PHP equivalent: `InvoiceLine::getInvoicePeriod()`.
    #[must_use]
    pub fn invoice_period(&self) -> Option<&InvoicePeriod> {
        self.invoice_period.as_ref()
    }

    /// Returns `cac:OrderLineReference`. PHP equivalent: `InvoiceLine::getOrderLineReference()`.
    #[must_use]
    pub fn order_line_reference(&self) -> Option<&OrderLineReference> {
        self.order_line_reference.as_ref()
    }

    /// Returns `cbc:Note`. PHP equivalent: `InvoiceLine::getNote()`.
    #[must_use]
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// Returns `cac:Item`. PHP equivalent: `InvoiceLine::getItem()`.
    #[must_use]
    pub fn item(&self) -> Option<&Item> {
        self.item.as_ref()
    }

    /// Returns `cac:Price`. PHP equivalent: `InvoiceLine::getPrice()`.
    #[must_use]
    pub fn price(&self) -> Option<&Price> {
        self.price.as_ref()
    }

    /// Returns `cbc:AccountingCostCode`. PHP equivalent: `InvoiceLine::getAccountingCostCode()`.
    #[must_use]
    pub fn accounting_cost_code(&self) -> Option<&str> {
        self.accounting_cost_code.as_deref()
    }

    /// Returns `cbc:AccountingCost`. PHP equivalent: `InvoiceLine::getAccountingCost()`.
    #[must_use]
    pub fn accounting_cost(&self) -> Option<&str> {
        self.accounting_cost.as_deref()
    }

    /// Returns line-level `cac:AllowanceCharge` items.
    ///
    /// PHP equivalent: `InvoiceLine::getAllowanceCharges()`.
    #[must_use]
    pub fn allowance_charges(&self) -> &[AllowanceCharge] {
        &self.allowance_charges
    }
}

/// Line item of a [`crate::CreditNote`] (`cac:CreditNoteLine` with `cbc:CreditedQuantity`).
///
/// PHP equivalent: `NumNum\UBL\CreditNoteLine`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreditNoteLine {
    pub(crate) inner: InvoiceLine,
}

impl CreditNoteLine {
    /// Creates a [`CreditNoteLine`] with default `unit_code = "C62"`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Wraps an [`InvoiceLine`] as a [`CreditNoteLine`].
    #[must_use]
    pub fn from_invoice_line(line: InvoiceLine) -> Self {
        Self { inner: line }
    }

    /// Returns the underlying line fields.
    #[must_use]
    pub fn as_invoice_line(&self) -> &InvoiceLine {
        &self.inner
    }

    /// Sets `cbc:ID`. PHP equivalent: `CreditNoteLine::setId()`.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.inner = self.inner.with_id(id);
        self
    }

    /// Sets `cbc:CreditedQuantity`. PHP equivalent: `CreditNoteLine::setCreditedQuantity()`.
    #[must_use]
    pub fn with_credited_quantity(mut self, quantity: impl Into<Decimal>) -> Self {
        self.inner = self.inner.with_invoiced_quantity(quantity);
        self
    }

    /// Sets `cbc:LineExtensionAmount`. PHP equivalent: `CreditNoteLine::setLineExtensionAmount()`.
    #[must_use]
    pub fn with_line_extension_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.inner = self.inner.with_line_extension_amount(amount);
        self
    }

    /// Sets `unitCode`. PHP equivalent: `CreditNoteLine::setUnitCode()`.
    #[must_use]
    pub fn with_unit_code(mut self, unit_code: impl Into<String>) -> Self {
        self.inner = self.inner.with_unit_code(unit_code);
        self
    }

    /// Sets `unitCodeListID`. PHP equivalent: `CreditNoteLine::setUnitCodeListId()`.
    #[must_use]
    pub fn with_unit_code_list_id(mut self, list_id: impl Into<String>) -> Self {
        self.inner = self.inner.with_unit_code_list_id(list_id);
        self
    }

    /// Sets `cac:TaxTotal`. PHP equivalent: `CreditNoteLine::setTaxTotal()`.
    #[must_use]
    pub fn with_tax_total(mut self, tax_total: TaxTotal) -> Self {
        self.inner = self.inner.with_tax_total(tax_total);
        self
    }

    /// Sets `cac:InvoicePeriod`. PHP equivalent: `CreditNoteLine::setInvoicePeriod()`.
    #[must_use]
    pub fn with_invoice_period(mut self, period: InvoicePeriod) -> Self {
        self.inner = self.inner.with_invoice_period(period);
        self
    }

    /// Sets `cac:OrderLineReference`. PHP equivalent: `CreditNoteLine::setOrderLineReference()`.
    #[must_use]
    pub fn with_order_line_reference(mut self, reference: OrderLineReference) -> Self {
        self.inner = self.inner.with_order_line_reference(reference);
        self
    }

    /// Sets `cbc:Note`. PHP equivalent: `CreditNoteLine::setNote()`.
    #[must_use]
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.inner = self.inner.with_note(note);
        self
    }

    /// Sets `cac:Item`. PHP equivalent: `CreditNoteLine::setItem()`.
    #[must_use]
    pub fn with_item(mut self, item: Item) -> Self {
        self.inner = self.inner.with_item(item);
        self
    }

    /// Sets `cac:Price`. PHP equivalent: `CreditNoteLine::setPrice()`.
    #[must_use]
    pub fn with_price(mut self, price: Price) -> Self {
        self.inner = self.inner.with_price(price);
        self
    }

    /// Sets `cbc:AccountingCostCode`. PHP equivalent: `CreditNoteLine::setAccountingCostCode()`.
    #[must_use]
    pub fn with_accounting_cost_code(mut self, code: impl Into<String>) -> Self {
        self.inner = self.inner.with_accounting_cost_code(code);
        self
    }

    /// Sets `cbc:AccountingCost`. PHP equivalent: `CreditNoteLine::setAccountingCost()`.
    #[must_use]
    pub fn with_accounting_cost(mut self, cost: impl Into<String>) -> Self {
        self.inner = self.inner.with_accounting_cost(cost);
        self
    }

    /// Sets `cac:AllowanceCharge` items. PHP equivalent: `CreditNoteLine::setAllowanceCharges()`.
    #[must_use]
    pub fn with_allowance_charges(mut self, charges: Vec<AllowanceCharge>) -> Self {
        self.inner = self.inner.with_allowance_charges(charges);
        self
    }

    /// Returns `cbc:CreditedQuantity`. PHP equivalent: `CreditNoteLine::getCreditedQuantity()`.
    #[must_use]
    pub fn credited_quantity(&self) -> Option<&Decimal> {
        self.inner.invoiced_quantity()
    }

    /// Returns `cbc:ID`. PHP equivalent: `CreditNoteLine::getId()`.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.inner.id()
    }

    /// Returns `cbc:LineExtensionAmount`.
    #[must_use]
    pub fn line_extension_amount(&self) -> Option<&Decimal> {
        self.inner.line_extension_amount()
    }

    /// Returns `unitCode`.
    #[must_use]
    pub fn unit_code(&self) -> Option<&str> {
        self.inner.unit_code()
    }

    /// Returns `unitCodeListID`.
    #[must_use]
    pub fn unit_code_list_id(&self) -> Option<&str> {
        self.inner.unit_code_list_id()
    }

    /// Returns `cac:Item`.
    #[must_use]
    pub fn item(&self) -> Option<&Item> {
        self.inner.item()
    }

    /// Returns `cac:Price`.
    #[must_use]
    pub fn price(&self) -> Option<&Price> {
        self.inner.price()
    }
}

/// Line item of a [`crate::DebitNote`] (`cac:DebitNoteLine` with `cbc:DebitedQuantity`).
///
/// PHP equivalent: `NumNum\UBL\DebitNoteLine`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DebitNoteLine {
    pub(crate) inner: InvoiceLine,
}

impl DebitNoteLine {
    /// Creates a [`DebitNoteLine`] with default `unit_code = "C62"`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Wraps an [`InvoiceLine`] as a [`DebitNoteLine`].
    #[must_use]
    pub fn from_invoice_line(line: InvoiceLine) -> Self {
        Self { inner: line }
    }

    /// Returns the underlying line fields.
    #[must_use]
    pub fn as_invoice_line(&self) -> &InvoiceLine {
        &self.inner
    }

    /// Sets `cbc:ID`. PHP equivalent: `DebitNoteLine::setId()`.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.inner = self.inner.with_id(id);
        self
    }

    /// Sets `cbc:DebitedQuantity`. PHP equivalent: `DebitNoteLine::setDebitedQuantity()`.
    #[must_use]
    pub fn with_debited_quantity(mut self, quantity: impl Into<Decimal>) -> Self {
        self.inner = self.inner.with_invoiced_quantity(quantity);
        self
    }

    /// Sets `cbc:LineExtensionAmount`. PHP equivalent: `DebitNoteLine::setLineExtensionAmount()`.
    #[must_use]
    pub fn with_line_extension_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.inner = self.inner.with_line_extension_amount(amount);
        self
    }

    /// Sets `unitCode`. PHP equivalent: `DebitNoteLine::setUnitCode()`.
    #[must_use]
    pub fn with_unit_code(mut self, unit_code: impl Into<String>) -> Self {
        self.inner = self.inner.with_unit_code(unit_code);
        self
    }

    /// Sets `unitCodeListID`. PHP equivalent: `DebitNoteLine::setUnitCodeListId()`.
    #[must_use]
    pub fn with_unit_code_list_id(mut self, list_id: impl Into<String>) -> Self {
        self.inner = self.inner.with_unit_code_list_id(list_id);
        self
    }

    /// Sets `cac:TaxTotal`. PHP equivalent: `DebitNoteLine::setTaxTotal()`.
    #[must_use]
    pub fn with_tax_total(mut self, tax_total: TaxTotal) -> Self {
        self.inner = self.inner.with_tax_total(tax_total);
        self
    }

    /// Sets `cac:InvoicePeriod`. PHP equivalent: `DebitNoteLine::setInvoicePeriod()`.
    #[must_use]
    pub fn with_invoice_period(mut self, period: InvoicePeriod) -> Self {
        self.inner = self.inner.with_invoice_period(period);
        self
    }

    /// Sets `cac:OrderLineReference`. PHP equivalent: `DebitNoteLine::setOrderLineReference()`.
    #[must_use]
    pub fn with_order_line_reference(mut self, reference: OrderLineReference) -> Self {
        self.inner = self.inner.with_order_line_reference(reference);
        self
    }

    /// Sets `cbc:Note`. PHP equivalent: `DebitNoteLine::setNote()`.
    #[must_use]
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.inner = self.inner.with_note(note);
        self
    }

    /// Sets `cac:Item`. PHP equivalent: `DebitNoteLine::setItem()`.
    #[must_use]
    pub fn with_item(mut self, item: Item) -> Self {
        self.inner = self.inner.with_item(item);
        self
    }

    /// Sets `cac:Price`. PHP equivalent: `DebitNoteLine::setPrice()`.
    #[must_use]
    pub fn with_price(mut self, price: Price) -> Self {
        self.inner = self.inner.with_price(price);
        self
    }

    /// Sets `cbc:AccountingCostCode`. PHP equivalent: `DebitNoteLine::setAccountingCostCode()`.
    #[must_use]
    pub fn with_accounting_cost_code(mut self, code: impl Into<String>) -> Self {
        self.inner = self.inner.with_accounting_cost_code(code);
        self
    }

    /// Sets `cbc:AccountingCost`. PHP equivalent: `DebitNoteLine::setAccountingCost()`.
    #[must_use]
    pub fn with_accounting_cost(mut self, cost: impl Into<String>) -> Self {
        self.inner = self.inner.with_accounting_cost(cost);
        self
    }

    /// Sets `cac:AllowanceCharge` items. PHP equivalent: `DebitNoteLine::setAllowanceCharges()`.
    #[must_use]
    pub fn with_allowance_charges(mut self, charges: Vec<AllowanceCharge>) -> Self {
        self.inner = self.inner.with_allowance_charges(charges);
        self
    }

    /// Returns `cbc:DebitedQuantity`. PHP equivalent: `DebitNoteLine::getDebitedQuantity()`.
    #[must_use]
    pub fn debited_quantity(&self) -> Option<&Decimal> {
        self.inner.invoiced_quantity()
    }

    /// Returns `cbc:ID`. PHP equivalent: `DebitNoteLine::getId()`.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.inner.id()
    }

    /// Returns `cbc:LineExtensionAmount`.
    #[must_use]
    pub fn line_extension_amount(&self) -> Option<&Decimal> {
        self.inner.line_extension_amount()
    }

    /// Returns `unitCode`.
    #[must_use]
    pub fn unit_code(&self) -> Option<&str> {
        self.inner.unit_code()
    }

    /// Returns `unitCodeListID`.
    #[must_use]
    pub fn unit_code_list_id(&self) -> Option<&str> {
        self.inner.unit_code_list_id()
    }

    /// Returns `cac:Item`.
    #[must_use]
    pub fn item(&self) -> Option<&Item> {
        self.inner.item()
    }

    /// Returns `cac:Price`.
    #[must_use]
    pub fn price(&self) -> Option<&Price> {
        self.inner.price()
    }
}
