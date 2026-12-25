//! Root UBL document models: [`Invoice`], [`CreditNote`], [`DebitNote`], and [`UblDocument`].
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT).

use crate::codelists::InvoiceTypeCode;
use crate::model::{
    AccountingParty, AdditionalDocumentReference, AllowanceCharge, BillingReference, Contact,
    ContractDocumentReference, CreditNoteLine, DebitNoteLine, Delivery, DespatchDocumentReference,
    InvoiceLine, InvoicePeriod, LegalMonetaryTotal, OrderReference, OriginatorDocumentReference, PayeeParty,
    PaymentMeans, PaymentTerms, ProjectReference, ReceiptDocumentReference, TaxTotal,
};
use crate::{UblDate, UblError, UblTime};

/// OASIS UBL 2.1 Invoice document (`Invoice`).
///
/// Defaults match `NumNum\UBL\Invoice`: `ubl_version_id = "2.1"`, `customization_id = "1.0"`,
/// `invoice_type_code = 380`, `document_currency_code = "EUR"`.
///
/// PHP equivalent: `NumNum\UBL\Invoice`.
#[derive(Clone, Debug, PartialEq)]
pub struct Invoice {
    pub(crate) ubl_version_id: Option<String>,
    pub(crate) customization_id: Option<String>,
    pub(crate) profile_id: Option<String>,
    pub(crate) id: Option<String>,
    pub(crate) copy_indicator: Option<bool>,
    pub(crate) issue_date: Option<UblDate>,
    pub(crate) issue_time: Option<UblTime>,
    pub(crate) invoice_type_code: Option<i32>,
    pub(crate) note: Option<String>,
    pub(crate) tax_point_date: Option<UblDate>,
    pub(crate) due_date: Option<UblDate>,
    pub(crate) payment_terms: Option<PaymentTerms>,
    pub(crate) accounting_supplier_party: Option<AccountingParty>,
    pub(crate) accounting_customer_party: Option<AccountingParty>,
    pub(crate) accounting_customer_party_contact: Option<Contact>,
    pub(crate) payee_party: Option<PayeeParty>,
    pub(crate) payment_means: Option<Vec<PaymentMeans>>,
    pub(crate) tax_total: Option<TaxTotal>,
    pub(crate) legal_monetary_total: Option<LegalMonetaryTotal>,
    pub(crate) invoice_lines: Option<Vec<InvoiceLine>>,
    pub(crate) allowance_charges: Option<Vec<AllowanceCharge>>,
    pub(crate) additional_document_references: Vec<AdditionalDocumentReference>,
    pub(crate) project_reference: Option<ProjectReference>,
    pub(crate) document_currency_code: Option<String>,
    pub(crate) tax_currency_code: Option<String>,
    pub(crate) buyer_reference: Option<String>,
    pub(crate) accounting_cost_code: Option<String>,
    pub(crate) invoice_period: Option<InvoicePeriod>,
    pub(crate) billing_reference: Option<BillingReference>,
    pub(crate) delivery: Option<Delivery>,
    pub(crate) order_reference: Option<OrderReference>,
    pub(crate) contract_document_reference: Option<ContractDocumentReference>,
    pub(crate) despatch_document_reference: Option<DespatchDocumentReference>,
    pub(crate) receipt_document_reference: Option<ReceiptDocumentReference>,
    pub(crate) originator_document_reference: Option<OriginatorDocumentReference>,
}

impl Default for Invoice {
    fn default() -> Self {
        Self {
            ubl_version_id: Some("2.1".to_owned()),
            customization_id: Some("1.0".to_owned()),
            profile_id: None,
            id: None,
            copy_indicator: None,
            issue_date: None,
            issue_time: None,
            invoice_type_code: Some(InvoiceTypeCode::INVOICE),
            note: None,
            tax_point_date: None,
            due_date: None,
            payment_terms: None,
            accounting_supplier_party: None,
            accounting_customer_party: None,
            accounting_customer_party_contact: None,
            payee_party: None,
            payment_means: None,
            tax_total: None,
            legal_monetary_total: None,
            invoice_lines: None,
            allowance_charges: None,
            additional_document_references: Vec::new(),
            project_reference: None,
            document_currency_code: Some("EUR".to_owned()),
            tax_currency_code: None,
            buyer_reference: None,
            accounting_cost_code: None,
            invoice_period: None,
            billing_reference: None,
            delivery: None,
            order_reference: None,
            contract_document_reference: None,
            despatch_document_reference: None,
            receipt_document_reference: None,
            originator_document_reference: None,
        }
    }
}

impl Invoice {
    /// Creates an [`Invoice`] with default UBL 2.1 values.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:UBLVersionID` (defaults to `"2.1"`). PHP equivalent: `Invoice::setUBLVersionId()`.
    #[must_use]
    pub fn with_ubl_version_id(mut self, version: impl Into<String>) -> Self {
        self.ubl_version_id = Some(version.into());
        self
    }

    /// Sets `cbc:CustomizationID` (defaults to `"1.0"`). PHP equivalent: `Invoice::setCustomizationId()`.
    #[must_use]
    pub fn with_customization_id(mut self, id: impl Into<String>) -> Self {
        self.customization_id = Some(id.into());
        self
    }

    /// Sets `cbc:ProfileID`. PHP equivalent: `Invoice::setProfileId()`.
    #[must_use]
    pub fn with_profile_id(mut self, id: impl Into<String>) -> Self {
        self.profile_id = Some(id.into());
        self
    }

    /// Sets `cbc:ID`. PHP equivalent: `Invoice::setId()`.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets `cbc:CopyIndicator`. PHP equivalent: `Invoice::setCopyIndicator()`.
    #[must_use]
    pub fn with_copy_indicator(mut self, copy: bool) -> Self {
        self.copy_indicator = Some(copy);
        self
    }

    /// Sets `cbc:IssueDate`. PHP equivalent: `Invoice::setIssueDate()`.
    #[must_use]
    pub fn with_issue_date(mut self, date: UblDate) -> Self {
        self.issue_date = Some(date);
        self
    }

    /// Sets `cbc:IssueTime`. PHP equivalent: `Invoice::setIssueTime()`.
    #[must_use]
    pub fn with_issue_time(mut self, time: UblTime) -> Self {
        self.issue_time = Some(time);
        self
    }

    /// Sets `cbc:DueDate`. PHP equivalent: `Invoice::setDueDate()`.
    #[must_use]
    pub fn with_due_date(mut self, date: UblDate) -> Self {
        self.due_date = Some(date);
        self
    }

    /// Sets `cbc:DocumentCurrencyCode` (defaults to `"EUR"`).
    ///
    /// PHP equivalent: `Invoice::setDocumentCurrencyCode()`.
    #[must_use]
    pub fn with_document_currency_code(mut self, code: impl Into<String>) -> Self {
        self.document_currency_code = Some(code.into());
        self
    }

    /// Sets `cbc:TaxCurrencyCode`. PHP equivalent: `Invoice::setTaxCurrencyCode()`.
    ///
    /// The generator does not write it, in the port as in PHP: the document currency is
    /// [`document_currency_code`](Self::document_currency_code), which the generator writes. The
    /// reader keeps what a document says here, as PHP's reader does.
    #[must_use]
    pub fn with_tax_currency_code(mut self, code: impl Into<String>) -> Self {
        self.tax_currency_code = Some(code.into());
        self
    }

    /// Sets `cbc:InvoiceTypeCode` (defaults to `380`).
    ///
    /// PHP equivalent: `Invoice::setInvoiceTypeCode()`.
    #[must_use]
    pub fn with_invoice_type_code(mut self, code: i32) -> Self {
        self.invoice_type_code = Some(code);
        self
    }

    /// Clears `invoice_type_code` (primarily useful for testing validation).
    #[must_use]
    pub fn without_invoice_type_code(mut self) -> Self {
        self.invoice_type_code = None;
        self
    }

    /// Sets `cbc:Note`. PHP equivalent: `Invoice::setNote()`.
    #[must_use]
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Sets `cbc:TaxPointDate`. PHP equivalent: `Invoice::setTaxPointDate()`.
    #[must_use]
    pub fn with_tax_point_date(mut self, date: UblDate) -> Self {
        self.tax_point_date = Some(date);
        self
    }

    /// Sets `cac:PaymentTerms`. PHP equivalent: `Invoice::setPaymentTerms()`.
    #[must_use]
    pub fn with_payment_terms(mut self, terms: PaymentTerms) -> Self {
        self.payment_terms = Some(terms);
        self
    }

    /// Sets `cac:AccountingSupplierParty`. PHP equivalent: `Invoice::setAccountingSupplierParty()`.
    #[must_use]
    pub fn with_accounting_supplier_party(mut self, party: AccountingParty) -> Self {
        self.accounting_supplier_party = Some(party);
        self
    }

    /// Sets `cac:AccountingCustomerParty`. PHP equivalent: `Invoice::setAccountingCustomerParty()`.
    #[must_use]
    pub fn with_accounting_customer_party(mut self, party: AccountingParty) -> Self {
        self.accounting_customer_party = Some(party);
        self
    }

    /// Sets the legacy customer contact field.
    ///
    /// PHP equivalent: `Invoice::setAccountingCustomerPartyContact()`.
    #[must_use]
    pub fn with_accounting_customer_party_contact(mut self, contact: Contact) -> Self {
        self.accounting_customer_party_contact = Some(contact);
        self
    }

    /// Sets `cac:PayeeParty`. PHP equivalent: `Invoice::setPayeeParty()`.
    #[must_use]
    pub fn with_payee_party(mut self, payee: PayeeParty) -> Self {
        self.payee_party = Some(payee);
        self
    }

    /// Sets `cac:PaymentMeans` entries. PHP equivalent: `Invoice::setPaymentMeans()`.
    #[must_use]
    pub fn with_payment_means(mut self, payment_means: Vec<PaymentMeans>) -> Self {
        self.payment_means = Some(payment_means);
        self
    }

    /// Sets `cac:TaxTotal`. PHP equivalent: `Invoice::setTaxTotal()`.
    #[must_use]
    pub fn with_tax_total(mut self, tax_total: TaxTotal) -> Self {
        self.tax_total = Some(tax_total);
        self
    }

    /// Sets `cac:LegalMonetaryTotal`. PHP equivalent: `Invoice::setLegalMonetaryTotal()`.
    #[must_use]
    pub fn with_legal_monetary_total(mut self, total: LegalMonetaryTotal) -> Self {
        self.legal_monetary_total = Some(total);
        self
    }

    /// Sets `cac:InvoiceLine` entries. PHP equivalent: `Invoice::setInvoiceLines()`.
    #[must_use]
    pub fn with_invoice_lines(mut self, lines: Vec<InvoiceLine>) -> Self {
        self.invoice_lines = Some(lines);
        self
    }

    /// Sets document-level `cac:AllowanceCharge` entries.
    ///
    /// PHP equivalent: `Invoice::setAllowanceCharges()`.
    #[must_use]
    pub fn with_allowance_charges(mut self, charges: Vec<AllowanceCharge>) -> Self {
        self.allowance_charges = Some(charges);
        self
    }

    /// Sets a single `cac:AdditionalDocumentReference`.
    ///
    /// PHP equivalent: `Invoice::setAdditionalDocumentReference()`.
    #[must_use]
    pub fn with_additional_document_reference(mut self, reference: AdditionalDocumentReference) -> Self {
        self.additional_document_references = vec![reference];
        self
    }

    /// Replaces `cac:AdditionalDocumentReference` entries.
    ///
    /// PHP equivalent: `Invoice::setAdditionalDocumentReferences()`.
    #[must_use]
    pub fn with_additional_document_references(
        mut self,
        references: Vec<AdditionalDocumentReference>,
    ) -> Self {
        self.additional_document_references = references;
        self
    }

    /// Appends a single `cac:AdditionalDocumentReference`.
    ///
    /// PHP equivalent: `Invoice::addAdditionalDocumentReference()`.
    #[must_use]
    pub fn add_additional_document_reference(mut self, reference: AdditionalDocumentReference) -> Self {
        self.additional_document_references.push(reference);
        self
    }

    /// Sets `cac:ProjectReference`. PHP equivalent: `Invoice::setProjectReference()`.
    #[must_use]
    pub fn with_project_reference(mut self, reference: ProjectReference) -> Self {
        self.project_reference = Some(reference);
        self
    }

    /// Sets `cbc:BuyerReference`. PHP equivalent: `Invoice::setBuyerReference()`.
    #[must_use]
    pub fn with_buyer_reference(mut self, reference: impl Into<String>) -> Self {
        self.buyer_reference = Some(reference.into());
        self
    }

    /// Sets `cbc:AccountingCostCode`. PHP equivalent: `Invoice::setAccountingCostCode()`.
    #[must_use]
    pub fn with_accounting_cost_code(mut self, code: impl Into<String>) -> Self {
        self.accounting_cost_code = Some(code.into());
        self
    }

    /// Sets `cac:InvoicePeriod`. PHP equivalent: `Invoice::setInvoicePeriod()`.
    #[must_use]
    pub fn with_invoice_period(mut self, period: InvoicePeriod) -> Self {
        self.invoice_period = Some(period);
        self
    }

    /// Sets `cac:BillingReference`. PHP equivalent: `Invoice::setBillingReference()`.
    #[must_use]
    pub fn with_billing_reference(mut self, reference: BillingReference) -> Self {
        self.billing_reference = Some(reference);
        self
    }

    /// Sets `cac:Delivery`. PHP equivalent: `Invoice::setDelivery()`.
    #[must_use]
    pub fn with_delivery(mut self, delivery: Delivery) -> Self {
        self.delivery = Some(delivery);
        self
    }

    /// Sets `cac:OrderReference`. PHP equivalent: `Invoice::setOrderReference()`.
    #[must_use]
    pub fn with_order_reference(mut self, reference: OrderReference) -> Self {
        self.order_reference = Some(reference);
        self
    }

    /// Sets `cac:ContractDocumentReference`.
    ///
    /// PHP equivalent: `Invoice::setContractDocumentReference()`.
    #[must_use]
    pub fn with_contract_document_reference(mut self, reference: ContractDocumentReference) -> Self {
        self.contract_document_reference = Some(reference);
        self
    }

    /// Sets `cac:DespatchDocumentReference`.
    ///
    /// PHP equivalent: `Invoice::setDespatchDocumentReference()`.
    #[must_use]
    pub fn with_despatch_document_reference(mut self, reference: DespatchDocumentReference) -> Self {
        self.despatch_document_reference = Some(reference);
        self
    }

    /// Sets `cac:ReceiptDocumentReference`.
    ///
    /// PHP equivalent: `Invoice::setReceiptDocumentReference()`.
    #[must_use]
    pub fn with_receipt_document_reference(mut self, reference: ReceiptDocumentReference) -> Self {
        self.receipt_document_reference = Some(reference);
        self
    }

    /// Sets `cac:OriginatorDocumentReference`.
    ///
    /// PHP equivalent: `Invoice::setOriginatorDocumentReference()`.
    #[must_use]
    pub fn with_originator_document_reference(mut self, reference: OriginatorDocumentReference) -> Self {
        self.originator_document_reference = Some(reference);
        self
    }

    /// Returns `cbc:UBLVersionID`. PHP equivalent: `Invoice::getUBLVersionId()`.
    #[must_use]
    pub fn ubl_version_id(&self) -> Option<&str> {
        self.ubl_version_id.as_deref()
    }

    /// Returns `cbc:CustomizationID`. PHP equivalent: `Invoice::getCustomizationId()`.
    #[must_use]
    pub fn customization_id(&self) -> Option<&str> {
        self.customization_id.as_deref()
    }

    /// Returns `cbc:ProfileID`. PHP equivalent: `Invoice::getProfileId()`.
    #[must_use]
    pub fn profile_id(&self) -> Option<&str> {
        self.profile_id.as_deref()
    }

    /// Returns `cbc:ID`. PHP equivalent: `Invoice::getId()`.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// Returns `cbc:CopyIndicator`. PHP equivalent: `Invoice::isCopyIndicator()`.
    #[must_use]
    pub fn copy_indicator(&self) -> Option<bool> {
        self.copy_indicator
    }

    /// Returns `cbc:IssueDate`. PHP equivalent: `Invoice::getIssueDate()`.
    #[must_use]
    pub fn issue_date(&self) -> Option<UblDate> {
        self.issue_date
    }

    /// Returns `cbc:IssueTime`. PHP equivalent: `Invoice::getIssueTime()`.
    #[must_use]
    pub fn issue_time(&self) -> Option<UblTime> {
        self.issue_time
    }

    /// Returns `cbc:DueDate`. PHP equivalent: `Invoice::getDueDate()`.
    #[must_use]
    pub fn due_date(&self) -> Option<UblDate> {
        self.due_date
    }

    /// Returns `cbc:DocumentCurrencyCode`. PHP equivalent: `Invoice::getDocumentCurrencyCode()`.
    #[must_use]
    pub fn document_currency_code(&self) -> Option<&str> {
        self.document_currency_code.as_deref()
    }

    /// Returns `cbc:TaxCurrencyCode`. PHP equivalent: `Invoice::getTaxCurrencyCode()`.
    #[must_use]
    pub fn tax_currency_code(&self) -> Option<&str> {
        self.tax_currency_code.as_deref()
    }

    /// Returns `cbc:InvoiceTypeCode`. PHP equivalent: `Invoice::getInvoiceTypeCode()`.
    #[must_use]
    pub fn invoice_type_code(&self) -> Option<i32> {
        self.invoice_type_code
    }

    /// Returns `cbc:Note`. PHP equivalent: `Invoice::getNote()`.
    #[must_use]
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// Returns `cbc:TaxPointDate`. PHP equivalent: `Invoice::getTaxPointDate()`.
    #[must_use]
    pub fn tax_point_date(&self) -> Option<UblDate> {
        self.tax_point_date
    }

    /// Returns `cac:PaymentTerms`. PHP equivalent: `Invoice::getPaymentTerms()`.
    #[must_use]
    pub fn payment_terms(&self) -> Option<&PaymentTerms> {
        self.payment_terms.as_ref()
    }

    /// Returns `cac:AccountingSupplierParty`. PHP equivalent: `Invoice::getAccountingSupplierParty()`.
    #[must_use]
    pub fn accounting_supplier_party(&self) -> Option<&AccountingParty> {
        self.accounting_supplier_party.as_ref()
    }

    /// Returns `cac:AccountingCustomerParty`. PHP equivalent: `Invoice::getAccountingCustomerParty()`.
    #[must_use]
    pub fn accounting_customer_party(&self) -> Option<&AccountingParty> {
        self.accounting_customer_party.as_ref()
    }

    /// Returns the legacy customer contact field.
    ///
    /// PHP equivalent: `Invoice::getAccountingCustomerPartyContact()`.
    #[must_use]
    pub fn accounting_customer_party_contact(&self) -> Option<&Contact> {
        self.accounting_customer_party_contact.as_ref()
    }

    /// Returns `cac:PayeeParty`. PHP equivalent: `Invoice::getPayeeParty()`.
    #[must_use]
    pub fn payee_party(&self) -> Option<&PayeeParty> {
        self.payee_party.as_ref()
    }

    /// Returns `cac:PaymentMeans` entries. PHP equivalent: `Invoice::getPaymentMeans()`.
    #[must_use]
    pub fn payment_means(&self) -> Option<&[PaymentMeans]> {
        self.payment_means.as_deref()
    }

    /// Returns `cac:TaxTotal`. PHP equivalent: `Invoice::getTaxTotal()`.
    #[must_use]
    pub fn tax_total(&self) -> Option<&TaxTotal> {
        self.tax_total.as_ref()
    }

    /// Returns `cac:LegalMonetaryTotal`. PHP equivalent: `Invoice::getLegalMonetaryTotal()`.
    #[must_use]
    pub fn legal_monetary_total(&self) -> Option<&LegalMonetaryTotal> {
        self.legal_monetary_total.as_ref()
    }

    /// Returns `cac:InvoiceLine` entries. PHP equivalent: `Invoice::getInvoiceLines()`.
    #[must_use]
    pub fn invoice_lines(&self) -> Option<&[InvoiceLine]> {
        self.invoice_lines.as_deref()
    }

    /// Returns document-level `cac:AllowanceCharge` entries.
    ///
    /// PHP equivalent: `Invoice::getAllowanceCharges()`.
    #[must_use]
    pub fn allowance_charges(&self) -> Option<&[AllowanceCharge]> {
        self.allowance_charges.as_deref()
    }

    /// Returns `cac:AdditionalDocumentReference` entries.
    ///
    /// PHP equivalent: `Invoice::getAdditionalDocumentReferences()`.
    #[must_use]
    pub fn additional_document_references(&self) -> &[AdditionalDocumentReference] {
        &self.additional_document_references
    }

    /// Returns `cac:ProjectReference`. PHP equivalent: `Invoice::getProjectReference()`.
    #[must_use]
    pub fn project_reference(&self) -> Option<&ProjectReference> {
        self.project_reference.as_ref()
    }

    /// Returns `cbc:BuyerReference`. PHP equivalent: `Invoice::getBuyerReference()`.
    #[must_use]
    pub fn buyer_reference(&self) -> Option<&str> {
        self.buyer_reference.as_deref()
    }

    /// Returns `cbc:AccountingCostCode`. PHP equivalent: `Invoice::getAccountingCostCode()`.
    #[must_use]
    pub fn accounting_cost_code(&self) -> Option<&str> {
        self.accounting_cost_code.as_deref()
    }

    /// Returns `cac:InvoicePeriod`. PHP equivalent: `Invoice::getInvoicePeriod()`.
    #[must_use]
    pub fn invoice_period(&self) -> Option<&InvoicePeriod> {
        self.invoice_period.as_ref()
    }

    /// Returns `cac:BillingReference`. PHP equivalent: `Invoice::getBillingReference()`.
    #[must_use]
    pub fn billing_reference(&self) -> Option<&BillingReference> {
        self.billing_reference.as_ref()
    }

    /// Returns `cac:Delivery`. PHP equivalent: `Invoice::getDelivery()`.
    #[must_use]
    pub fn delivery(&self) -> Option<&Delivery> {
        self.delivery.as_ref()
    }

    /// Returns `cac:OrderReference`. PHP equivalent: `Invoice::getOrderReference()`.
    #[must_use]
    pub fn order_reference(&self) -> Option<&OrderReference> {
        self.order_reference.as_ref()
    }

    /// Returns `cac:ContractDocumentReference`.
    ///
    /// PHP equivalent: `Invoice::getContractDocumentReference()`.
    #[must_use]
    pub fn contract_document_reference(&self) -> Option<&ContractDocumentReference> {
        self.contract_document_reference.as_ref()
    }

    /// Returns `cac:DespatchDocumentReference`.
    ///
    /// PHP equivalent: `Invoice::getDespatchDocumentReference()`.
    #[must_use]
    pub fn despatch_document_reference(&self) -> Option<&DespatchDocumentReference> {
        self.despatch_document_reference.as_ref()
    }

    /// Returns `cac:ReceiptDocumentReference`.
    ///
    /// PHP equivalent: `Invoice::getReceiptDocumentReference()`.
    #[must_use]
    pub fn receipt_document_reference(&self) -> Option<&ReceiptDocumentReference> {
        self.receipt_document_reference.as_ref()
    }

    /// Returns `cac:OriginatorDocumentReference`.
    ///
    /// PHP equivalent: `Invoice::getOriginatorDocumentReference()`.
    #[must_use]
    pub fn originator_document_reference(&self) -> Option<&OriginatorDocumentReference> {
        self.originator_document_reference.as_ref()
    }

    /// Validates all required invoice fields before XML serialization.
    ///
    /// PHP equivalent: `Invoice::validate()`.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.id.is_none() {
            return Err(UblError::Validation("Missing invoice id".to_owned()));
        }
        if self.issue_date.is_none() {
            return Err(UblError::Validation("Invalid invoice issueDate".to_owned()));
        }
        if self.invoice_type_code.is_none() {
            return Err(UblError::Validation("Missing invoice invoiceTypeCode".to_owned()));
        }
        if self.accounting_supplier_party.is_none() {
            return Err(UblError::Validation(
                "Missing invoice accountingSupplierParty".to_owned(),
            ));
        }
        if self.accounting_customer_party.is_none() {
            return Err(UblError::Validation(
                "Missing invoice accountingCustomerParty".to_owned(),
            ));
        }
        if self.invoice_lines.is_none() {
            return Err(UblError::Validation("Missing invoice lines".to_owned()));
        }
        if self.legal_monetary_total.is_none() {
            return Err(UblError::Validation(
                "Missing invoice LegalMonetaryTotal".to_owned(),
            ));
        }
        Ok(())
    }
}

/// OASIS UBL 2.1 Credit Note document (`CreditNote`).
///
/// Defaults `invoice_type_code` to [`InvoiceTypeCode::CREDIT_NOTE`] (`381`), emits
/// `cbc:CreditNoteTypeCode` and `cac:CreditNoteLine` (`cbc:CreditedQuantity`), and omits
/// `cbc:DueDate`.
///
/// PHP equivalent: `NumNum\UBL\CreditNote`.
#[derive(Clone, Debug, PartialEq)]
pub struct CreditNote {
    pub(crate) inner: Invoice,
    pub(crate) credit_note_lines: Option<Vec<CreditNoteLine>>,
}

impl Default for CreditNote {
    fn default() -> Self {
        Self {
            inner: Invoice::new().with_invoice_type_code(InvoiceTypeCode::CREDIT_NOTE),
            credit_note_lines: None,
        }
    }
}

impl CreditNote {
    /// Creates a [`CreditNote`] with default type code `381`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a [`CreditNote`] from an [`Invoice`] header plus credit note lines.
    #[must_use]
    pub fn from_invoice(mut invoice: Invoice, lines: Vec<CreditNoteLine>) -> Self {
        if invoice.invoice_type_code == Some(InvoiceTypeCode::INVOICE) {
            invoice.invoice_type_code = Some(InvoiceTypeCode::CREDIT_NOTE);
        }
        Self {
            inner: invoice,
            credit_note_lines: Some(lines),
        }
    }

    /// Returns a reference to the shared invoice header fields.
    #[must_use]
    pub fn header(&self) -> &Invoice {
        &self.inner
    }

    /// Returns a mutable reference to the shared invoice header fields.
    pub fn header_mut(&mut self) -> &mut Invoice {
        &mut self.inner
    }

    /// Sets `cac:CreditNoteLine` entries. PHP equivalent: `CreditNote::setCreditNoteLines()`.
    #[must_use]
    pub fn with_credit_note_lines(mut self, lines: Vec<CreditNoteLine>) -> Self {
        self.credit_note_lines = Some(lines);
        self
    }

    /// Returns `cac:CreditNoteLine` entries. PHP equivalent: `CreditNote::getCreditNoteLines()`.
    #[must_use]
    pub fn credit_note_lines(&self) -> Option<&[CreditNoteLine]> {
        self.credit_note_lines.as_deref()
    }

    /// Sets `cbc:UBLVersionID`.
    #[must_use]
    pub fn with_ubl_version_id(mut self, version: impl Into<String>) -> Self {
        self.inner = self.inner.with_ubl_version_id(version);
        self
    }

    /// Sets `cbc:CustomizationID`.
    #[must_use]
    pub fn with_customization_id(mut self, id: impl Into<String>) -> Self {
        self.inner = self.inner.with_customization_id(id);
        self
    }

    /// Sets `cbc:ProfileID`.
    #[must_use]
    pub fn with_profile_id(mut self, id: impl Into<String>) -> Self {
        self.inner = self.inner.with_profile_id(id);
        self
    }

    /// Sets `cbc:ID`.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.inner = self.inner.with_id(id);
        self
    }

    /// Sets `cbc:CopyIndicator`.
    #[must_use]
    pub fn with_copy_indicator(mut self, copy: bool) -> Self {
        self.inner = self.inner.with_copy_indicator(copy);
        self
    }

    /// Sets `cbc:IssueDate`.
    #[must_use]
    pub fn with_issue_date(mut self, date: UblDate) -> Self {
        self.inner = self.inner.with_issue_date(date);
        self
    }

    /// Sets `cbc:IssueTime`.
    #[must_use]
    pub fn with_issue_time(mut self, time: UblTime) -> Self {
        self.inner = self.inner.with_issue_time(time);
        self
    }

    /// Sets `cbc:DueDate` (stored on the model, omitted during CreditNote XML serialization).
    #[must_use]
    pub fn with_due_date(mut self, date: UblDate) -> Self {
        self.inner = self.inner.with_due_date(date);
        self
    }

    /// Sets `cbc:CreditNoteTypeCode` (defaults to `381`; use `261` for self-billing credit notes).
    #[must_use]
    pub fn with_credit_note_type_code(mut self, code: i32) -> Self {
        self.inner = self.inner.with_invoice_type_code(code);
        self
    }

    /// Sets `cbc:Note`.
    #[must_use]
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.inner = self.inner.with_note(note);
        self
    }

    /// Sets `cbc:DocumentCurrencyCode`.
    #[must_use]
    pub fn with_document_currency_code(mut self, code: impl Into<String>) -> Self {
        self.inner = self.inner.with_document_currency_code(code);
        self
    }

    /// Sets `cbc:BuyerReference`.
    #[must_use]
    pub fn with_buyer_reference(mut self, reference: impl Into<String>) -> Self {
        self.inner = self.inner.with_buyer_reference(reference);
        self
    }

    /// Sets `cac:BillingReference`.
    #[must_use]
    pub fn with_billing_reference(mut self, reference: BillingReference) -> Self {
        self.inner = self.inner.with_billing_reference(reference);
        self
    }

    /// Sets `cac:AccountingSupplierParty`.
    #[must_use]
    pub fn with_accounting_supplier_party(mut self, party: AccountingParty) -> Self {
        self.inner = self.inner.with_accounting_supplier_party(party);
        self
    }

    /// Sets `cac:AccountingCustomerParty`.
    #[must_use]
    pub fn with_accounting_customer_party(mut self, party: AccountingParty) -> Self {
        self.inner = self.inner.with_accounting_customer_party(party);
        self
    }

    /// Sets `cac:TaxTotal`.
    #[must_use]
    pub fn with_tax_total(mut self, tax_total: TaxTotal) -> Self {
        self.inner = self.inner.with_tax_total(tax_total);
        self
    }

    /// Sets `cac:LegalMonetaryTotal`.
    #[must_use]
    pub fn with_legal_monetary_total(mut self, total: LegalMonetaryTotal) -> Self {
        self.inner = self.inner.with_legal_monetary_total(total);
        self
    }

    /// Validates all required credit note fields.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.inner.id.is_none() {
            return Err(UblError::Validation("Missing invoice id".to_owned()));
        }
        if self.inner.issue_date.is_none() {
            return Err(UblError::Validation("Invalid invoice issueDate".to_owned()));
        }
        if self.inner.invoice_type_code.is_none() {
            return Err(UblError::Validation("Missing invoice invoiceTypeCode".to_owned()));
        }
        if self.inner.accounting_supplier_party.is_none() {
            return Err(UblError::Validation(
                "Missing invoice accountingSupplierParty".to_owned(),
            ));
        }
        if self.inner.accounting_customer_party.is_none() {
            return Err(UblError::Validation(
                "Missing invoice accountingCustomerParty".to_owned(),
            ));
        }
        if self.credit_note_lines.is_none() {
            return Err(UblError::Validation("Missing invoice lines".to_owned()));
        }
        if self.inner.legal_monetary_total.is_none() {
            return Err(UblError::Validation(
                "Missing invoice LegalMonetaryTotal".to_owned(),
            ));
        }
        Ok(())
    }
}

/// OASIS UBL 2.1 Debit Note document (`DebitNote`).
///
/// Emits `cac:RequestedMonetaryTotal` and `cac:DebitNoteLine` (`cbc:DebitedQuantity`), and
/// omits `cbc:DueDate`, `cbc:InvoiceTypeCode` and `cbc:BuyerReference`, for which the UBL 2.1
/// schema has no place on a DebitNote. PHP writes the buyer reference.
///
/// PHP equivalent: `NumNum\UBL\DebitNote`.
#[derive(Clone, Debug, PartialEq)]
pub struct DebitNote {
    pub(crate) inner: Invoice,
    pub(crate) debit_note_lines: Option<Vec<DebitNoteLine>>,
}

impl Default for DebitNote {
    fn default() -> Self {
        Self {
            inner: Invoice::new().with_invoice_type_code(InvoiceTypeCode::DEBIT_NOTE),
            debit_note_lines: None,
        }
    }
}

impl DebitNote {
    /// Creates a [`DebitNote`] with default type code `383`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a [`DebitNote`] from an [`Invoice`] header plus debit note lines.
    #[must_use]
    pub fn from_invoice(mut invoice: Invoice, lines: Vec<DebitNoteLine>) -> Self {
        if invoice.invoice_type_code == Some(InvoiceTypeCode::INVOICE) {
            invoice.invoice_type_code = Some(InvoiceTypeCode::DEBIT_NOTE);
        }
        Self {
            inner: invoice,
            debit_note_lines: Some(lines),
        }
    }

    /// Returns a reference to the shared invoice header fields.
    #[must_use]
    pub fn header(&self) -> &Invoice {
        &self.inner
    }

    /// Returns a mutable reference to the shared invoice header fields.
    pub fn header_mut(&mut self) -> &mut Invoice {
        &mut self.inner
    }

    /// Sets `cac:DebitNoteLine` entries. PHP equivalent: `DebitNote::setDebitNoteLines()`.
    #[must_use]
    pub fn with_debit_note_lines(mut self, lines: Vec<DebitNoteLine>) -> Self {
        self.debit_note_lines = Some(lines);
        self
    }

    /// Returns `cac:DebitNoteLine` entries. PHP equivalent: `DebitNote::getDebitNoteLines()`.
    #[must_use]
    pub fn debit_note_lines(&self) -> Option<&[DebitNoteLine]> {
        self.debit_note_lines.as_deref()
    }

    /// Sets `cbc:UBLVersionID`.
    #[must_use]
    pub fn with_ubl_version_id(mut self, version: impl Into<String>) -> Self {
        self.inner = self.inner.with_ubl_version_id(version);
        self
    }

    /// Sets `cbc:CustomizationID`.
    #[must_use]
    pub fn with_customization_id(mut self, id: impl Into<String>) -> Self {
        self.inner = self.inner.with_customization_id(id);
        self
    }

    /// Sets `cbc:ProfileID`.
    #[must_use]
    pub fn with_profile_id(mut self, id: impl Into<String>) -> Self {
        self.inner = self.inner.with_profile_id(id);
        self
    }

    /// Sets `cbc:ID`.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.inner = self.inner.with_id(id);
        self
    }

    /// Sets `cbc:CopyIndicator`.
    #[must_use]
    pub fn with_copy_indicator(mut self, copy: bool) -> Self {
        self.inner = self.inner.with_copy_indicator(copy);
        self
    }

    /// Sets `cbc:IssueDate`.
    #[must_use]
    pub fn with_issue_date(mut self, date: UblDate) -> Self {
        self.inner = self.inner.with_issue_date(date);
        self
    }

    /// Sets `cbc:IssueTime`.
    #[must_use]
    pub fn with_issue_time(mut self, time: UblTime) -> Self {
        self.inner = self.inner.with_issue_time(time);
        self
    }

    /// Sets `cbc:DueDate` (stored on the model, omitted during DebitNote XML serialization).
    #[must_use]
    pub fn with_due_date(mut self, date: UblDate) -> Self {
        self.inner = self.inner.with_due_date(date);
        self
    }

    /// Sets `cbc:Note`.
    #[must_use]
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.inner = self.inner.with_note(note);
        self
    }

    /// Sets `cbc:DocumentCurrencyCode`.
    #[must_use]
    pub fn with_document_currency_code(mut self, code: impl Into<String>) -> Self {
        self.inner = self.inner.with_document_currency_code(code);
        self
    }

    /// Sets `cac:AccountingSupplierParty`.
    #[must_use]
    pub fn with_accounting_supplier_party(mut self, party: AccountingParty) -> Self {
        self.inner = self.inner.with_accounting_supplier_party(party);
        self
    }

    /// Sets `cac:AccountingCustomerParty`.
    #[must_use]
    pub fn with_accounting_customer_party(mut self, party: AccountingParty) -> Self {
        self.inner = self.inner.with_accounting_customer_party(party);
        self
    }

    /// Sets `cac:TaxTotal`.
    #[must_use]
    pub fn with_tax_total(mut self, tax_total: TaxTotal) -> Self {
        self.inner = self.inner.with_tax_total(tax_total);
        self
    }

    /// Sets `cac:RequestedMonetaryTotal`.
    #[must_use]
    pub fn with_legal_monetary_total(mut self, total: LegalMonetaryTotal) -> Self {
        self.inner = self.inner.with_legal_monetary_total(total);
        self
    }

    /// Validates all required debit note fields.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.inner.id.is_none() {
            return Err(UblError::Validation("Missing invoice id".to_owned()));
        }
        if self.inner.issue_date.is_none() {
            return Err(UblError::Validation("Invalid invoice issueDate".to_owned()));
        }
        if self.inner.invoice_type_code.is_none() {
            return Err(UblError::Validation("Missing invoice invoiceTypeCode".to_owned()));
        }
        if self.inner.accounting_supplier_party.is_none() {
            return Err(UblError::Validation(
                "Missing invoice accountingSupplierParty".to_owned(),
            ));
        }
        if self.inner.accounting_customer_party.is_none() {
            return Err(UblError::Validation(
                "Missing invoice accountingCustomerParty".to_owned(),
            ));
        }
        if self.debit_note_lines.is_none() {
            return Err(UblError::Validation("Missing invoice lines".to_owned()));
        }
        if self.inner.legal_monetary_total.is_none() {
            return Err(UblError::Validation(
                "Missing invoice LegalMonetaryTotal".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Any parsed OASIS UBL 2.1 document returned by [`crate::Reader::parse`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum UblDocument {
    /// A UBL `Invoice` document.
    Invoice(Box<Invoice>),
    /// A UBL `CreditNote` document.
    CreditNote(Box<CreditNote>),
    /// A UBL `DebitNote` document.
    DebitNote(Box<DebitNote>),
}

impl UblDocument {
    /// Returns the document kind name (`"Invoice"`, `"CreditNote"`, or `"DebitNote"`).
    #[must_use]
    pub const fn kind_name(&self) -> &'static str {
        match self {
            Self::Invoice(_) => "Invoice",
            Self::CreditNote(_) => "CreditNote",
            Self::DebitNote(_) => "DebitNote",
        }
    }
}
