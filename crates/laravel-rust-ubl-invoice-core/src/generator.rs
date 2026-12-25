//! OASIS UBL 2.1 XML generator matching `NumNum\UBL\Generator` byte-for-byte.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT).

use std::fs::File;
use std::io::Read;

use crate::base64;
use crate::model::{
    AccountingParty, AdditionalDocumentReference, AdditionalItemProperty, Address, AddressLine,
    AllowanceCharge, Attachment, BillingReference, ClassifiedTaxCategory, CommodityClassification, Contact,
    Country, CreditNote, DebitNote, Delivery, FinancialInstitutionBranch, Invoice, InvoiceDocumentReference,
    InvoiceLine, InvoicePeriod, Item, LegalEntity, LegalMonetaryTotal, OrderLineReference, OrderReference,
    Party, PartyTaxScheme, PayeeFinancialAccount, PayeeParty, PaymentMandate, PaymentMeans, PaymentTerms,
    Price, SettlementPeriod, TaxCategory, TaxScheme, TaxSubTotal, TaxTotal,
};
use crate::xml_writer::XmlWriter;
use crate::{Decimal, LimitKind, NumberFormatter, Schema, UblError};

/// Default maximum size of a local file read by [`Attachment::with_file_path`] (10 MiB).
pub const DEFAULT_MAX_ATTACHMENT_BYTES: usize = 10 * 1024 * 1024;

/// Configuration options for [`Generator`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeneratorConfig {
    /// Whether `Attachment::with_file_path` is allowed to read files from the local filesystem.
    ///
    /// Defaults to `true` in core for direct parity with `num-num/ubl-invoice`. Set to `false`
    /// when serializing models populated from untrusted sources.
    pub allow_file_attachments: bool,
    /// Maximum byte size of a local file read for `Attachment::with_file_path` (default 10 MiB).
    pub max_attachment_bytes: usize,
}

impl Default for GeneratorConfig {
    fn default() -> Self {
        Self {
            allow_file_attachments: true,
            max_attachment_bytes: DEFAULT_MAX_ATTACHMENT_BYTES,
        }
    }
}

impl GeneratorConfig {
    /// Creates a [`GeneratorConfig`] with default settings.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            allow_file_attachments: true,
            max_attachment_bytes: DEFAULT_MAX_ATTACHMENT_BYTES,
        }
    }

    /// Controls whether local file-path attachments are allowed.
    #[must_use]
    pub const fn with_allow_file_attachments(mut self, allow: bool) -> Self {
        self.allow_file_attachments = allow;
        self
    }

    /// Sets the maximum byte size for file-path attachments.
    #[must_use]
    pub const fn with_max_attachment_bytes(mut self, max_bytes: usize) -> Self {
        self.max_attachment_bytes = max_bytes;
        self
    }
}

/// Generates OASIS UBL 2.1 XML for [`Invoice`], [`CreditNote`], and [`DebitNote`] documents.
///
/// Unlike PHP's static `Generator::$currencyID`, this generator carries no global mutable state
/// and is safe to use concurrently across threads.
///
/// PHP equivalent: `NumNum\UBL\Generator`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Generator {
    config: GeneratorConfig,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DocKind {
    Invoice,
    CreditNote,
    DebitNote,
}

impl DocKind {
    const fn tag_name(self) -> &'static str {
        match self {
            Self::Invoice => "Invoice",
            Self::CreditNote => "CreditNote",
            Self::DebitNote => "DebitNote",
        }
    }

    const fn namespace(self) -> &'static str {
        match self {
            Self::Invoice => Schema::INVOICE_NS,
            Self::CreditNote => Schema::CREDITNOTE_NS,
            Self::DebitNote => Schema::DEBITNOTE_NS,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LineKind {
    Invoice,
    CreditNote,
    DebitNote,
}

impl Generator {
    /// Creates a [`Generator`] with default settings.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            config: GeneratorConfig::new(),
        }
    }

    /// Creates a [`Generator`] with custom [`GeneratorConfig`].
    #[must_use]
    pub const fn with_config(config: GeneratorConfig) -> Self {
        Self { config }
    }

    /// Returns the active [`GeneratorConfig`].
    #[must_use]
    pub const fn config(&self) -> GeneratorConfig {
        self.config
    }

    /// Serializes an [`Invoice`] to UBL 2.1 XML using the given currency ID (for example `"EUR"`).
    ///
    /// PHP equivalent: `Generator::invoice($invoice, $currencyId = 'EUR')`.
    pub fn invoice(invoice: &Invoice, currency_id: &str) -> Result<String, UblError> {
        Self::new().generate_invoice(invoice, currency_id)
    }

    /// Serializes a [`CreditNote`] to UBL 2.1 XML using the given currency ID.
    ///
    /// PHP equivalent: `Generator::creditNote($creditNote, $currencyId = 'EUR')`.
    pub fn credit_note(credit_note: &CreditNote, currency_id: &str) -> Result<String, UblError> {
        Self::new().generate_credit_note(credit_note, currency_id)
    }

    /// Serializes a [`DebitNote`] to UBL 2.1 XML using the given currency ID.
    ///
    /// PHP equivalent: `Generator::debitNote($debitNote, $currencyId = 'EUR')`.
    pub fn debit_note(debit_note: &DebitNote, currency_id: &str) -> Result<String, UblError> {
        Self::new().generate_debit_note(debit_note, currency_id)
    }

    /// Serializes an [`Invoice`] with this generator's [`GeneratorConfig`].
    pub fn generate_invoice(&self, invoice: &Invoice, currency_id: &str) -> Result<String, UblError> {
        invoice.validate()?;
        let lines = invoice.invoice_lines.as_deref().unwrap_or(&[]);
        self.write_document(DocKind::Invoice, invoice, lines, LineKind::Invoice, currency_id)
    }

    /// Serializes a [`CreditNote`] with this generator's [`GeneratorConfig`].
    pub fn generate_credit_note(
        &self,
        credit_note: &CreditNote,
        currency_id: &str,
    ) -> Result<String, UblError> {
        credit_note.validate()?;
        let lines: Vec<InvoiceLine> = credit_note
            .credit_note_lines
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(|l| l.inner.clone())
            .collect();
        self.write_document(
            DocKind::CreditNote,
            &credit_note.inner,
            &lines,
            LineKind::CreditNote,
            currency_id,
        )
    }

    /// Serializes a [`DebitNote`] with this generator's [`GeneratorConfig`].
    pub fn generate_debit_note(&self, debit_note: &DebitNote, currency_id: &str) -> Result<String, UblError> {
        debit_note.validate()?;
        let lines: Vec<InvoiceLine> = debit_note
            .debit_note_lines
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(|l| l.inner.clone())
            .collect();
        self.write_document(
            DocKind::DebitNote,
            &debit_note.inner,
            &lines,
            LineKind::DebitNote,
            currency_id,
        )
    }

    fn write_document(
        &self,
        kind: DocKind,
        doc: &Invoice,
        lines: &[InvoiceLine],
        line_kind: LineKind,
        currency_id: &str,
    ) -> Result<String, UblError> {
        check_schema(doc, lines, kind)?;
        let mut w = XmlWriter::new();
        let root_tag = kind.tag_name();
        w.open_root(root_tag, kind.namespace());

        w.optional_text_element("cbc:UBLVersionID", &[], doc.ubl_version_id.as_deref());
        w.optional_text_element("cbc:CustomizationID", &[], doc.customization_id.as_deref());

        if let Some(profile_id) = &doc.profile_id {
            w.text_element("cbc:ProfileID", &[], profile_id);
        }

        w.optional_text_element("cbc:ID", &[], doc.id.as_deref());

        if let Some(copy) = doc.copy_indicator {
            w.text_element("cbc:CopyIndicator", &[], if copy { "true" } else { "false" });
        }

        if let Some(issue_date) = doc.issue_date {
            w.text_element("cbc:IssueDate", &[], &issue_date.format_ymd());
        }

        if let Some(issue_time) = doc.issue_time {
            w.text_element("cbc:IssueTime", &[], &issue_time.format_hms());
        }

        if kind == DocKind::Invoice
            && let Some(due_date) = doc.due_date
        {
            w.text_element("cbc:DueDate", &[], &due_date.format_ymd());
        }

        // From here on each kind follows its own sequence in the UBL 2.1 schema. PHP writes the three
        // in one order, which the schema refuses for some elements.
        //
        // A CreditNote has its tax point date before its type code and its notes, a DebitNote after
        // its notes, and a DebitNote has no buyer reference.
        if kind == DocKind::CreditNote
            && let Some(tax_point_date) = doc.tax_point_date
        {
            w.text_element("cbc:TaxPointDate", &[], &tax_point_date.format_ymd());
        }

        if kind != DocKind::DebitNote
            && let Some(type_code) = doc.invoice_type_code
        {
            let tag = if kind == DocKind::Invoice {
                "cbc:InvoiceTypeCode"
            } else {
                "cbc:CreditNoteTypeCode"
            };
            w.text_element(tag, &[], &type_code.to_string());
        }

        if let Some(note) = &doc.note {
            w.text_element("cbc:Note", &[], note);
        }

        if kind != DocKind::CreditNote
            && let Some(tax_point_date) = doc.tax_point_date
        {
            w.text_element("cbc:TaxPointDate", &[], &tax_point_date.format_ymd());
        }

        w.optional_text_element(
            "cbc:DocumentCurrencyCode",
            &[],
            doc.document_currency_code.as_deref(),
        );

        if let Some(cost_code) = &doc.accounting_cost_code {
            w.text_element("cbc:AccountingCostCode", &[], cost_code);
        }

        // PHP compares with `!= null`, which an empty string passes as equal: it leaves that one out.
        if kind != DocKind::DebitNote
            && let Some(buyer_ref) = &doc.buyer_reference
            && !buyer_ref.is_empty()
        {
            w.text_element("cbc:BuyerReference", &[], buyer_ref);
        }

        if let Some(period) = &doc.invoice_period {
            write_invoice_period(&mut w, period)?;
        }

        if let Some(order_ref) = &doc.order_reference {
            write_order_reference(&mut w, order_ref);
        }

        if let Some(billing_ref) = &doc.billing_reference {
            write_billing_reference(&mut w, billing_ref)?;
        }

        // The document references: despatch, receipt, then the originator on an Invoice, the contract,
        // the additional documents, then the originator on a CreditNote, and the project on an Invoice.
        if let Some(despatch_ref) = &doc.despatch_document_reference
            && let Some(id) = despatch_ref.id()
        {
            write_simple_id_ref(&mut w, "cac:DespatchDocumentReference", id);
        }

        if let Some(receipt_ref) = &doc.receipt_document_reference
            && let Some(id) = receipt_ref.id()
        {
            write_simple_id_ref(&mut w, "cac:ReceiptDocumentReference", id);
        }

        if kind == DocKind::Invoice
            && let Some(orig_ref) = &doc.originator_document_reference
            && let Some(id) = orig_ref.id()
        {
            write_simple_id_ref(&mut w, "cac:OriginatorDocumentReference", id);
        }

        if let Some(contract_ref) = &doc.contract_document_reference
            && let Some(id) = contract_ref.id()
        {
            write_simple_id_ref(&mut w, "cac:ContractDocumentReference", id);
        }

        for adr in &doc.additional_document_references {
            self.write_additional_document_reference(&mut w, adr)?;
        }

        if kind == DocKind::CreditNote
            && let Some(orig_ref) = &doc.originator_document_reference
            && let Some(id) = orig_ref.id()
        {
            write_simple_id_ref(&mut w, "cac:OriginatorDocumentReference", id);
        }

        if kind == DocKind::Invoice
            && let Some(proj_ref) = &doc.project_reference
            && let Some(id) = proj_ref.id()
        {
            write_simple_id_ref(&mut w, "cac:ProjectReference", id);
        }

        if let Some(supplier) = &doc.accounting_supplier_party {
            write_accounting_party(&mut w, "cac:AccountingSupplierParty", supplier);
        }

        if let Some(customer) = &doc.accounting_customer_party {
            write_accounting_party(&mut w, "cac:AccountingCustomerParty", customer);
        }

        if let Some(payee) = &doc.payee_party {
            write_payee_party(&mut w, payee);
        }

        // On a DebitNote the allowances and charges come before the delivery and the payment means.
        let allowance_charges = doc.allowance_charges.as_deref().unwrap_or(&[]);
        if kind == DocKind::DebitNote {
            for ac in allowance_charges {
                write_allowance_charge(&mut w, ac, currency_id)?;
            }
        }

        if let Some(delivery) = &doc.delivery {
            write_delivery(&mut w, delivery);
        }

        if let Some(payment_means_list) = &doc.payment_means {
            for pm in payment_means_list {
                write_payment_means(&mut w, pm);
            }
        }

        if let Some(payment_terms) = &doc.payment_terms {
            write_payment_terms(&mut w, payment_terms, currency_id)?;
        }

        if kind != DocKind::DebitNote {
            for ac in allowance_charges {
                write_allowance_charge(&mut w, ac, currency_id)?;
            }
        }

        if let Some(tax_total) = &doc.tax_total {
            write_tax_total(&mut w, tax_total, currency_id)?;
        }

        let monetary_tag = if kind == DocKind::DebitNote {
            "cac:RequestedMonetaryTotal"
        } else {
            "cac:LegalMonetaryTotal"
        };
        if let Some(total) = &doc.legal_monetary_total {
            write_legal_monetary_total(&mut w, monetary_tag, total, currency_id)?;
        }

        for line in lines {
            write_line(&mut w, line, line_kind, currency_id)?;
        }

        w.close_element(root_tag);
        w.finish()
    }

    fn write_additional_document_reference(
        &self,
        w: &mut XmlWriter,
        adr: &AdditionalDocumentReference,
    ) -> Result<(), UblError> {
        w.open_element("cac:AdditionalDocumentReference", &[]);
        w.optional_text_element("cbc:ID", &[], adr.id.as_deref());
        if let Some(code) = &adr.document_type_code {
            w.text_element("cbc:DocumentTypeCode", &[], code);
        }
        if let Some(doc_type) = &adr.document_type {
            w.text_element("cbc:DocumentType", &[], doc_type);
        }
        if let Some(desc) = &adr.document_description {
            w.text_element("cbc:DocumentDescription", &[], desc);
        }
        if let Some(att) = &adr.attachment {
            self.write_attachment(w, att)?;
        }
        w.close_element("cac:AdditionalDocumentReference");
        Ok(())
    }

    fn write_attachment(&self, w: &mut XmlWriter, att: &Attachment) -> Result<(), UblError> {
        att.validate()?;

        let has_file = att.file_path.as_ref().is_some_and(|p| !p.as_os_str().is_empty());
        let has_b64 = att.base64_content.as_deref().is_some_and(|s| !php_empty_str(s));
        let has_ext = att
            .external_reference
            .as_deref()
            .is_some_and(|s| !php_empty_str(s));

        if !has_file && !has_b64 && !has_ext {
            w.empty_element("cac:Attachment", &[]);
            return Ok(());
        }

        w.open_element("cac:Attachment", &[]);

        if has_file || has_b64 {
            let (content, file_name, mime_type) = if let Some(path) = &att.file_path
                && !path.as_os_str().is_empty()
            {
                if !self.config.allow_file_attachments {
                    return Err(UblError::FileAttachmentsDisabled);
                }
                let file = File::open(path)
                    .map_err(|e| UblError::AttachmentIo(format!("failed to open {}: {e}", path.display())))?;
                let limit = self.config.max_attachment_bytes;
                let mut bytes = Vec::new();
                file.take((limit as u64).saturating_add(1))
                    .read_to_end(&mut bytes)
                    .map_err(|e| UblError::AttachmentIo(format!("failed to read {}: {e}", path.display())))?;
                if bytes.len() > limit {
                    return Err(UblError::LimitExceeded {
                        kind: LimitKind::MaxAttachmentBytes,
                        limit,
                    });
                }
                let mime = Attachment::detect_mime_type(path, &bytes).to_owned();
                let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_owned();
                (base64::encode(&bytes), Some(fname), Some(mime))
            } else {
                (
                    att.base64_content.clone().unwrap_or_default(),
                    att.file_name.clone(),
                    att.mime_type.clone(),
                )
            };

            // The schema takes base64 only. PHP writes any text; a port caller gets an error.
            base64::decode(&content)?;
            let mut attrs: Vec<(&str, &str)> = Vec::new();
            if let Some(mime) = mime_type.as_deref() {
                attrs.push(("mimeCode", mime));
            }
            if let Some(fname) = file_name.as_deref() {
                attrs.push(("filename", fname));
            }
            w.text_element("cbc:EmbeddedDocumentBinaryObject", &attrs, &content);
        }

        if let Some(ext) = att.external_reference.as_deref()
            && !php_empty_str(ext)
        {
            w.open_element("cac:ExternalReference", &[]);
            w.text_element("cbc:URI", &[], ext);
            w.close_element("cac:ExternalReference");
        }

        w.close_element("cac:Attachment");
        Ok(())
    }
}

fn php_empty_str(s: &str) -> bool {
    s.is_empty() || s == "0"
}

/// Checks what the UBL 2.1 schema requires and PHP writes without: the ID of each document
/// reference and of the order reference, the line of an address line, the scheme of a party's tax
/// scheme and of a tax category, the name of an additional item property, and the item of an invoice
/// line, the first line of every kind of document, and an invoice period or an order
/// line reference on a debit note line. The schema also has no place for a supplier account ID on the
/// supplier party; the customer party has it.
fn check_schema(doc: &Invoice, lines: &[InvoiceLine], kind: DocKind) -> Result<(), UblError> {
    if lines.is_empty() {
        return Err(UblError::Validation(format!(
            "{} has no line; the UBL 2.1 schema requires at least one cac:{}Line",
            kind.tag_name(),
            kind.tag_name()
        )));
    }
    if doc.accounting_supplier_party.as_ref().is_some_and(|party| {
        party
            .supplier_assigned_account_id
            .as_deref()
            .is_some_and(|id| !php_empty_str(id))
    }) {
        return Err(UblError::Validation(
            "AccountingSupplierParty has no SupplierAssignedAccountID in UBL 2.1; the customer party has"
                .to_owned(),
        ));
    }
    if let Some(reference) = &doc.order_reference {
        reference.validate()?;
    }
    if let Some(reference) = &doc.contract_document_reference {
        reference.validate()?;
    }
    if let Some(reference) = &doc.despatch_document_reference {
        reference.validate()?;
    }
    if let Some(reference) = &doc.receipt_document_reference {
        reference.validate()?;
    }
    if let Some(reference) = &doc.originator_document_reference {
        reference.validate()?;
    }
    if let Some(reference) = &doc.project_reference {
        reference.validate()?;
    }
    let parties = [
        doc.accounting_supplier_party
            .as_ref()
            .and_then(|party| party.party.as_ref()),
        doc.accounting_customer_party
            .as_ref()
            .and_then(|party| party.party.as_ref()),
        doc.delivery
            .as_ref()
            .and_then(|delivery| delivery.delivery_party.as_ref()),
    ];
    for party in parties.into_iter().flatten() {
        if let Some(scheme) = party.party_tax_scheme() {
            scheme.validate()?;
        }
    }
    // Every address of the document: under a party, and where the delivery goes.
    let addresses = parties
        .into_iter()
        .flatten()
        .flat_map(|party| {
            [party.postal_address(), party.physical_location()]
                .into_iter()
                .flatten()
        })
        .chain(
            doc.delivery
                .as_ref()
                .and_then(|delivery| delivery.delivery_location.as_ref()),
        );
    for address in addresses {
        for line in address.address_lines() {
            line.validate()?;
        }
    }
    for line in lines {
        // Only cac:InvoiceLine requires its item in the schema.
        if kind == DocKind::Invoice && line.item.is_none() {
            return Err(UblError::Validation("Missing InvoiceLine Item".to_owned()));
        }
        if kind == DocKind::DebitNote {
            // PHP's DebitNoteLine is its InvoiceLine, so it writes both.
            for (written, element) in [
                (line.invoice_period.is_some(), "InvoicePeriod"),
                (line.order_line_reference.is_some(), "OrderLineReference"),
            ] {
                if written {
                    return Err(UblError::Validation(format!(
                        "DebitNoteLine has no {element} in UBL 2.1; an invoice line and a credit note line have"
                    )));
                }
            }
        }
        if let Some(item) = line.item() {
            for property in item.additional_item_properties() {
                property.validate()?;
            }
            if let Some(category) = item.classified_tax_category() {
                category.validate()?;
            }
        }
    }
    Ok(())
}

/// Formats the scheme of `cbc:EndpointID` as PHP does: a numeric string becomes a four-digit number
/// (`7` gives `0007`, `1.5` gives `0001`); any other string is written as it is. A number outside the
/// range of a 64-bit integer is written as it is, where PHP's `sprintf('%04d', ...)` wraps it.
fn format_endpoint_scheme_id(scheme_id: &str) -> String {
    let trimmed = scheme_id.trim_matches(|ch| matches!(ch, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}'));
    if trimmed.is_empty() {
        return scheme_id.to_owned();
    }
    // Rust parses the same numeric strings PHP's `is_numeric` accepts, and nothing else but `inf`
    // and `nan`, which are refused here.
    let Ok(number) = trimmed.parse::<f64>() else {
        return scheme_id.to_owned();
    };
    if let Ok(int) = trimmed.parse::<i64>() {
        return format!("{int:04}");
    }
    if !number.is_finite() {
        return scheme_id.to_owned();
    }
    let truncated = number.trunc();
    if (-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&truncated) {
        format!("{:04}", truncated as i64)
    } else {
        scheme_id.to_owned()
    }
}

/// Writes a document reference with its ID, which `check_schema` made sure is there.
fn write_simple_id_ref(w: &mut XmlWriter, tag: &str, id: &str) {
    w.open_element(tag, &[]);
    w.text_element("cbc:ID", &[], id);
    w.close_element(tag);
}

fn write_invoice_period(w: &mut XmlWriter, period: &InvoicePeriod) -> Result<(), UblError> {
    period.validate()?;
    w.open_element("cac:InvoicePeriod", &[]);
    if let Some(start) = period.start_date {
        w.text_element("cbc:StartDate", &[], &start.format_ymd());
    }
    if let Some(end) = period.end_date {
        w.text_element("cbc:EndDate", &[], &end.format_ymd());
    }
    if let Some(code) = period.description_code {
        w.text_element("cbc:DescriptionCode", &[], &code.to_string());
    }
    w.close_element("cac:InvoicePeriod");
    Ok(())
}

fn write_order_reference(w: &mut XmlWriter, order: &OrderReference) {
    w.open_element("cac:OrderReference", &[]);
    if let Some(id) = order.id() {
        w.text_element("cbc:ID", &[], id);
    }
    if let Some(sales_id) = &order.sales_order_id {
        w.text_element("cbc:SalesOrderID", &[], sales_id);
    }
    if let Some(date) = order.issue_date {
        w.text_element("cbc:IssueDate", &[], &date.format_ymd());
    }
    w.close_element("cac:OrderReference");
}

fn write_billing_reference(w: &mut XmlWriter, br: &BillingReference) -> Result<(), UblError> {
    br.validate()?;
    w.open_element("cac:BillingReference", &[]);
    if let Some(idr) = &br.invoice_document_reference {
        write_invoice_document_reference(w, idr)?;
    }
    w.close_element("cac:BillingReference");
    Ok(())
}

fn write_invoice_document_reference(
    w: &mut XmlWriter,
    idr: &InvoiceDocumentReference,
) -> Result<(), UblError> {
    idr.validate()?;
    w.open_element("cac:InvoiceDocumentReference", &[]);
    w.optional_text_element("cbc:ID", &[], idr.original_invoice_id.as_deref());
    if let Some(date) = idr.issue_date {
        w.text_element("cbc:IssueDate", &[], &date.format_ymd());
    }
    w.close_element("cac:InvoiceDocumentReference");
    Ok(())
}

fn write_order_line_reference(w: &mut XmlWriter, olr: &OrderLineReference) -> Result<(), UblError> {
    olr.validate()?;
    w.open_element("cac:OrderLineReference", &[]);
    w.optional_text_element("cbc:LineID", &[], olr.line_id.as_deref());
    w.close_element("cac:OrderLineReference");
    Ok(())
}

fn write_accounting_party(w: &mut XmlWriter, tag: &str, ap: &AccountingParty) {
    let has_supplier_id = ap
        .supplier_assigned_account_id
        .as_deref()
        .is_some_and(|s| !php_empty_str(s));
    if !has_supplier_id && ap.party.is_none() && ap.accounting_contact.is_none() {
        w.empty_element(tag, &[]);
        return;
    }
    w.open_element(tag, &[]);
    if let Some(id) = ap.supplier_assigned_account_id.as_deref()
        && !php_empty_str(id)
    {
        w.text_element("cbc:SupplierAssignedAccountID", &[], id);
    }
    if let Some(party) = &ap.party {
        write_party(w, "cac:Party", party);
    }
    if let Some(contact) = &ap.accounting_contact {
        write_contact(w, "cac:AccountingContact", contact);
    }
    w.close_element(tag);
}

fn write_party(w: &mut XmlWriter, tag: &str, p: &Party) {
    let has_endpoint = p.endpoint_id.is_some() && p.endpoint_id_scheme_id.is_some();
    let has_any = has_endpoint
        || p.party_identification_id.is_some()
        || p.name.is_some()
        || p.postal_address.is_some()
        || p.physical_location.is_some()
        || p.party_tax_scheme.is_some()
        || p.legal_entity.is_some()
        || p.contact.is_some();
    if !has_any {
        w.empty_element(tag, &[]);
        return;
    }

    w.open_element(tag, &[]);

    if let (Some(ep_id), Some(scheme)) = (&p.endpoint_id, &p.endpoint_id_scheme_id) {
        let formatted_scheme = format_endpoint_scheme_id(scheme);
        w.text_element("cbc:EndpointID", &[("schemeID", &formatted_scheme)], ep_id);
    }

    if let Some(pid) = &p.party_identification_id {
        let mut attrs: Vec<(&str, &str)> = Vec::new();
        if let Some(sid) = p.party_identification_scheme_id.as_deref()
            && !php_empty_str(sid)
        {
            attrs.push(("schemeID", sid));
        }
        if let Some(sname) = p.party_identification_scheme_name.as_deref()
            && !php_empty_str(sname)
        {
            attrs.push(("schemeName", sname));
        }
        w.open_element("cac:PartyIdentification", &[]);
        w.text_element("cbc:ID", &attrs, pid);
        w.close_element("cac:PartyIdentification");
    }

    if let Some(name) = &p.name {
        w.open_element("cac:PartyName", &[]);
        w.text_element("cbc:Name", &[], name);
        w.close_element("cac:PartyName");
    }

    if let Some(addr) = &p.postal_address {
        write_address(w, "cac:PostalAddress", addr);
    }

    if let Some(loc) = &p.physical_location {
        w.open_element("cac:PhysicalLocation", &[]);
        write_address(w, "cac:Address", loc);
        w.close_element("cac:PhysicalLocation");
    }

    if let Some(pts) = &p.party_tax_scheme {
        write_party_tax_scheme(w, pts);
    }

    if let Some(le) = &p.legal_entity {
        write_legal_entity(w, le);
    }

    if let Some(contact) = &p.contact {
        write_contact(w, "cac:Contact", contact);
    }

    w.close_element(tag);
}

fn write_address(w: &mut XmlWriter, tag: &str, a: &Address) {
    let has_any = a.street_name.is_some()
        || a.additional_street_name.is_some()
        || a.building_number.is_some()
        || a.city_name.is_some()
        || a.postal_zone.is_some()
        || a.country_subentity.is_some()
        || !a.address_lines.is_empty()
        || a.country.is_some();
    if !has_any {
        w.empty_element(tag, &[]);
        return;
    }

    w.open_element(tag, &[]);
    if let Some(v) = &a.street_name {
        w.text_element("cbc:StreetName", &[], v);
    }
    if let Some(v) = &a.additional_street_name {
        w.text_element("cbc:AdditionalStreetName", &[], v);
    }
    if let Some(v) = &a.building_number {
        w.text_element("cbc:BuildingNumber", &[], v);
    }
    if let Some(v) = &a.city_name {
        w.text_element("cbc:CityName", &[], v);
    }
    if let Some(v) = &a.postal_zone {
        w.text_element("cbc:PostalZone", &[], v);
    }
    if let Some(v) = &a.country_subentity {
        w.text_element("cbc:CountrySubentity", &[], v);
    }
    for line in &a.address_lines {
        write_address_line(w, line);
    }
    if let Some(country) = &a.country {
        write_country(w, "cac:Country", country);
    }
    w.close_element(tag);
}

fn write_address_line(w: &mut XmlWriter, line: &AddressLine) {
    w.open_element("cac:AddressLine", &[]);
    w.text_element("cbc:Line", &[], line.line().unwrap_or(""));
    w.close_element("cac:AddressLine");
}

fn write_country(w: &mut XmlWriter, tag: &str, c: &Country) {
    w.open_element(tag, &[]);
    let mut attrs: Vec<(&str, &str)> = Vec::new();
    if let Some(list_id) = c.list_id.as_deref()
        && !php_empty_str(list_id)
    {
        attrs.push(("listID", "ISO3166-1:Alpha2"));
    }
    w.optional_text_element("cbc:IdentificationCode", &attrs, c.identification_code.as_deref());
    w.close_element(tag);
}

fn write_contact(w: &mut XmlWriter, tag: &str, c: &Contact) {
    if c.id.is_none()
        && c.name.is_none()
        && c.telephone.is_none()
        && c.telefax.is_none()
        && c.electronic_mail.is_none()
    {
        w.empty_element(tag, &[]);
        return;
    }
    w.open_element(tag, &[]);
    if let Some(v) = &c.id {
        w.text_element("cbc:ID", &[], v);
    }
    if let Some(v) = &c.name {
        w.text_element("cbc:Name", &[], v);
    }
    if let Some(v) = &c.telephone {
        w.text_element("cbc:Telephone", &[], v);
    }
    if let Some(v) = &c.telefax {
        w.text_element("cbc:Telefax", &[], v);
    }
    if let Some(v) = &c.electronic_mail {
        w.text_element("cbc:ElectronicMail", &[], v);
    }
    w.close_element(tag);
}

fn write_legal_entity(w: &mut XmlWriter, le: &LegalEntity) {
    if le.registration_name.is_none() && le.company_id.is_none() && le.company_legal_form.is_none() {
        w.empty_element("cac:PartyLegalEntity", &[]);
        return;
    }
    w.open_element("cac:PartyLegalEntity", &[]);
    if let Some(v) = &le.registration_name {
        w.text_element("cbc:RegistrationName", &[], v);
    }
    if let Some(v) = &le.company_id {
        let attrs: Vec<(&str, &str)> = le
            .company_id_attributes
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(|(k, val)| (k.as_str(), val.as_str()))
            .collect();
        w.text_element("cbc:CompanyID", &attrs, v);
    }
    if let Some(v) = &le.company_legal_form {
        let attrs: Vec<(&str, &str)> = le
            .company_legal_form_attributes
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(|(k, val)| (k.as_str(), val.as_str()))
            .collect();
        w.text_element("cbc:CompanyLegalForm", &attrs, v);
    }
    w.close_element("cac:PartyLegalEntity");
}

fn write_party_tax_scheme(w: &mut XmlWriter, pts: &PartyTaxScheme) {
    w.open_element("cac:PartyTaxScheme", &[]);
    if let Some(v) = &pts.registration_name {
        w.text_element("cbc:RegistrationName", &[], v);
    }
    if let Some(v) = &pts.company_id {
        w.text_element("cbc:CompanyID", &[], v);
    }
    if let Some(ts) = &pts.tax_scheme {
        write_tax_scheme(w, ts);
    }
    w.close_element("cac:PartyTaxScheme");
}

fn write_tax_scheme(w: &mut XmlWriter, ts: &TaxScheme) {
    if ts.id.is_none() && ts.name.is_none() && ts.tax_type_code.is_none() && ts.currency_code.is_none() {
        w.empty_element("cac:TaxScheme", &[]);
        return;
    }
    w.open_element("cac:TaxScheme", &[]);
    if let Some(v) = &ts.id {
        w.text_element("cbc:ID", &[], v);
    }
    if let Some(v) = &ts.name {
        w.text_element("cbc:Name", &[], v);
    }
    if let Some(v) = &ts.tax_type_code {
        w.text_element("cbc:TaxTypeCode", &[], v);
    }
    if let Some(v) = &ts.currency_code {
        w.text_element("cbc:CurrencyCode", &[], v);
    }
    w.close_element("cac:TaxScheme");
}

fn write_payee_party(w: &mut XmlWriter, pp: &PayeeParty) {
    if pp.party_identification_id.is_none()
        && pp.party_name.is_none()
        && pp.party_legal_entity_company_id.is_none()
    {
        w.empty_element("cac:PayeeParty", &[]);
        return;
    }
    w.open_element("cac:PayeeParty", &[]);
    if let Some(pid) = &pp.party_identification_id {
        let mut attrs: Vec<(&str, &str)> = Vec::new();
        if let Some(sid) = pp.party_identification_scheme_id.as_deref()
            && !php_empty_str(sid)
        {
            attrs.push(("schemeID", sid));
        }
        w.open_element("cac:PartyIdentification", &[]);
        w.text_element("cbc:ID", &attrs, pid);
        w.close_element("cac:PartyIdentification");
    }
    if let Some(name) = &pp.party_name {
        w.open_element("cac:PartyName", &[]);
        w.text_element("cbc:Name", &[], name);
        w.close_element("cac:PartyName");
    }
    if let Some(cid) = &pp.party_legal_entity_company_id {
        w.open_element("cac:PartyLegalEntity", &[]);
        w.text_element("cbc:CompanyID", &[], cid);
        w.close_element("cac:PartyLegalEntity");
    }
    w.close_element("cac:PayeeParty");
}

fn write_delivery(w: &mut XmlWriter, del: &Delivery) {
    if del.actual_delivery_date.is_none() && del.delivery_location.is_none() && del.delivery_party.is_none() {
        w.empty_element("cac:Delivery", &[]);
        return;
    }
    w.open_element("cac:Delivery", &[]);
    if let Some(date) = del.actual_delivery_date {
        w.text_element("cbc:ActualDeliveryDate", &[], &date.format_ymd());
    }
    if let Some(loc) = &del.delivery_location {
        w.open_element("cac:DeliveryLocation", &[]);
        write_address(w, "cac:Address", loc);
        w.close_element("cac:DeliveryLocation");
    }
    if let Some(party) = &del.delivery_party {
        write_party(w, "cac:DeliveryParty", party);
    }
    w.close_element("cac:Delivery");
}

fn write_payment_means(w: &mut XmlWriter, pm: &PaymentMeans) {
    w.open_element("cac:PaymentMeans", &[]);
    let attrs: Vec<(&str, &str)> = pm
        .payment_means_code_attributes
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    w.optional_text_element("cbc:PaymentMeansCode", &attrs, pm.payment_means_code.as_deref());
    if let Some(date) = pm.payment_due_date {
        w.text_element("cbc:PaymentDueDate", &[], &date.format_ymd());
    }
    if let Some(v) = &pm.instruction_id {
        w.text_element("cbc:InstructionID", &[], v);
    }
    if let Some(v) = &pm.instruction_note {
        w.text_element("cbc:InstructionNote", &[], v);
    }
    if let Some(v) = &pm.payment_id {
        w.text_element("cbc:PaymentID", &[], v);
    }
    if let Some(pfa) = &pm.payee_financial_account {
        write_financial_account(w, "cac:PayeeFinancialAccount", pfa);
    }
    if let Some(mandate) = &pm.payment_mandate {
        write_payment_mandate(w, mandate);
    }
    w.close_element("cac:PaymentMeans");
}

/// Writes a financial account under `tag`: `cac:PayeeFinancialAccount` in payment means, and
/// `cac:PayerFinancialAccount` in a payment mandate, where PHP writes the payee's element, which the
/// schema has no place for.
fn write_financial_account(w: &mut XmlWriter, tag: &str, pfa: &PayeeFinancialAccount) {
    if pfa.id.is_none() && pfa.name.is_none() && pfa.financial_institution_branch.is_none() {
        w.empty_element(tag, &[]);
        return;
    }
    w.open_element(tag, &[]);
    if let Some(id) = &pfa.id {
        w.text_element("cbc:ID", &[], id);
    }
    if let Some(name) = &pfa.name {
        w.text_element("cbc:Name", &[], name);
    }
    if let Some(fib) = &pfa.financial_institution_branch {
        write_financial_institution_branch(w, fib);
    }
    w.close_element(tag);
}

fn write_financial_institution_branch(w: &mut XmlWriter, fib: &FinancialInstitutionBranch) {
    match &fib.id {
        Some(id) => {
            w.open_element("cac:FinancialInstitutionBranch", &[]);
            w.text_element("cbc:ID", &[], id);
            w.close_element("cac:FinancialInstitutionBranch");
        }
        None => w.empty_element("cac:FinancialInstitutionBranch", &[]),
    }
}

fn write_payment_mandate(w: &mut XmlWriter, pm: &PaymentMandate) {
    w.open_element("cac:PaymentMandate", &[]);
    w.optional_text_element("cbc:ID", &[], pm.id.as_deref());
    if let Some(pfa) = &pm.payee_financial_account {
        write_financial_account(w, "cac:PayerFinancialAccount", pfa);
    }
    w.close_element("cac:PaymentMandate");
}

fn write_payment_terms(w: &mut XmlWriter, pt: &PaymentTerms, currency_id: &str) -> Result<(), UblError> {
    if pt.note.is_none()
        && pt.settlement_discount_percent.is_none()
        && pt.amount.is_none()
        && pt.settlement_period.is_none()
    {
        w.empty_element("cac:PaymentTerms", &[]);
        return Ok(());
    }
    w.open_element("cac:PaymentTerms", &[]);
    if let Some(note) = &pt.note {
        w.text_element("cbc:Note", &[], note);
    }
    if let Some(pct) = &pt.settlement_discount_percent {
        w.text_element("cbc:SettlementDiscountPercent", &[], &pct.to_string());
    }
    if let Some(amount) = &pt.amount {
        let formatted = NumberFormatter::format_default(amount, Some(2));
        // The currency of the document. PHP writes `EUR` whatever currency it was given.
        w.text_element("cbc:Amount", &[("currencyID", currency_id)], &formatted);
    }
    if let Some(period) = &pt.settlement_period {
        write_settlement_period(w, period)?;
    }
    w.close_element("cac:PaymentTerms");
    Ok(())
}

fn write_settlement_period(w: &mut XmlWriter, sp: &SettlementPeriod) -> Result<(), UblError> {
    sp.validate()?;
    w.open_element("cac:SettlementPeriod", &[]);
    if let Some(start) = sp.start_date {
        w.text_element("cbc:StartDate", &[], &start.format_ymd());
    }
    if let Some(end) = sp.end_date {
        w.text_element("cbc:EndDate", &[], &end.format_ymd());
    }
    // The days between the two dates. PHP writes the days left after whole months of its interval.
    if let (Some(start), Some(end)) = (sp.start_date, sp.end_date) {
        w.text_element(
            "cbc:DurationMeasure",
            &[("unitCode", "DAY")],
            &start.days_until(end).to_string(),
        );
    }
    w.close_element("cac:SettlementPeriod");
    Ok(())
}

fn write_allowance_charge(
    w: &mut XmlWriter,
    ac: &AllowanceCharge,
    currency_id: &str,
) -> Result<(), UblError> {
    w.open_element("cac:AllowanceCharge", &[]);
    w.text_element(
        "cbc:ChargeIndicator",
        &[],
        if ac.charge_indicator { "true" } else { "false" },
    );
    if let Some(code) = &ac.allowance_charge_reason_code {
        w.text_element("cbc:AllowanceChargeReasonCode", &[], &code.to_string());
    }
    if let Some(reason) = &ac.allowance_charge_reason {
        w.text_element("cbc:AllowanceChargeReason", &[], reason);
    }
    if let Some(mult) = &ac.multiplier_factor_numeric {
        let formatted = NumberFormatter::format_default(mult, None);
        w.text_element("cbc:MultiplierFactorNumeric", &[], &formatted);
    }
    let amount = NumberFormatter::format_default(ac.amount.as_ref().unwrap_or(&Decimal::ZERO), Some(2));
    w.text_element("cbc:Amount", &[("currencyID", currency_id)], &amount);
    if let Some(base) = &ac.base_amount {
        let formatted = NumberFormatter::format_default(base, Some(2));
        w.text_element("cbc:BaseAmount", &[("currencyID", currency_id)], &formatted);
    }
    if let Some(tc) = &ac.tax_category {
        write_tax_category(w, tc)?;
    }
    w.close_element("cac:AllowanceCharge");
    Ok(())
}

fn write_tax_category(w: &mut XmlWriter, tc: &TaxCategory) -> Result<(), UblError> {
    tc.validate()?;
    w.open_element("cac:TaxCategory", &[]);
    let attrs: Vec<(&str, &str)> = tc
        .id_attributes
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    w.optional_text_element("cbc:ID", &attrs, tc.id());
    if let Some(name) = &tc.name {
        w.text_element("cbc:Name", &[], name);
    }
    if let Some(pct) = &tc.percent {
        let formatted = NumberFormatter::format_default(pct, Some(2));
        w.text_element("cbc:Percent", &[], &formatted);
    }
    if let Some(code) = &tc.tax_exemption_reason_code {
        w.text_element("cbc:TaxExemptionReasonCode", &[], code);
    }
    if let Some(reason) = &tc.tax_exemption_reason {
        w.text_element("cbc:TaxExemptionReason", &[], reason);
    }
    match &tc.tax_scheme {
        Some(ts) => write_tax_scheme(w, ts),
        None => w.empty_element("cac:TaxScheme", &[]),
    }
    w.close_element("cac:TaxCategory");
    Ok(())
}

fn write_classified_tax_category(w: &mut XmlWriter, tc: &ClassifiedTaxCategory) -> Result<(), UblError> {
    tc.validate()?;
    w.open_element("cac:ClassifiedTaxCategory", &[]);
    let mut attrs: Vec<(&str, &str)> = Vec::new();
    if let Some(sid) = &tc.scheme_id {
        attrs.push(("schemeID", sid.as_str()));
    }
    if let Some(sname) = &tc.scheme_name {
        attrs.push(("schemeName", sname.as_str()));
    }
    w.optional_text_element("cbc:ID", &attrs, tc.id());
    if let Some(name) = &tc.name {
        w.text_element("cbc:Name", &[], name);
    }
    if let Some(pct) = &tc.percent {
        let formatted = NumberFormatter::format_default(pct, Some(2));
        w.text_element("cbc:Percent", &[], &formatted);
    }
    // Each one when it is set. PHP writes the reason only together with a code, and as an empty
    // element when there is a code and no reason.
    if let Some(code) = &tc.tax_exemption_reason_code {
        w.text_element("cbc:TaxExemptionReasonCode", &[], code);
    }
    if let Some(reason) = &tc.tax_exemption_reason {
        w.text_element("cbc:TaxExemptionReason", &[], reason);
    }
    match &tc.tax_scheme {
        Some(ts) => write_tax_scheme(w, ts),
        None => w.empty_element("cac:TaxScheme", &[]),
    }
    w.close_element("cac:ClassifiedTaxCategory");
    Ok(())
}

fn write_tax_total(w: &mut XmlWriter, tt: &TaxTotal, currency_id: &str) -> Result<(), UblError> {
    tt.validate()?;
    w.open_element("cac:TaxTotal", &[]);
    let amount = NumberFormatter::format_default(tt.tax_amount.as_ref().unwrap_or(&Decimal::ZERO), Some(2));
    w.text_element("cbc:TaxAmount", &[("currencyID", currency_id)], &amount);
    for st in &tt.tax_sub_totals {
        write_tax_sub_total(w, st, currency_id)?;
    }
    w.close_element("cac:TaxTotal");
    Ok(())
}

fn write_tax_sub_total(w: &mut XmlWriter, st: &TaxSubTotal, currency_id: &str) -> Result<(), UblError> {
    st.validate()?;
    w.open_element("cac:TaxSubtotal", &[]);
    let taxable =
        NumberFormatter::format_default(st.taxable_amount.as_ref().unwrap_or(&Decimal::ZERO), Some(2));
    w.text_element("cbc:TaxableAmount", &[("currencyID", currency_id)], &taxable);
    let tax = NumberFormatter::format_default(st.tax_amount.as_ref().unwrap_or(&Decimal::ZERO), Some(2));
    w.text_element("cbc:TaxAmount", &[("currencyID", currency_id)], &tax);
    if let Some(pct) = &st.percent {
        w.text_element("cbc:Percent", &[], &pct.to_string());
    }
    if let Some(tc) = &st.tax_category {
        write_tax_category(w, tc)?;
    }
    w.close_element("cac:TaxSubtotal");
    Ok(())
}

fn write_legal_monetary_total(
    w: &mut XmlWriter,
    tag: &str,
    lmt: &LegalMonetaryTotal,
    currency_id: &str,
) -> Result<(), UblError> {
    w.open_element(tag, &[]);
    let line_ext = NumberFormatter::format_default(
        lmt.line_extension_amount.as_ref().unwrap_or(&Decimal::ZERO),
        Some(2),
    );
    w.text_element(
        "cbc:LineExtensionAmount",
        &[("currencyID", currency_id)],
        &line_ext,
    );
    let tax_excl = NumberFormatter::format_default(
        lmt.tax_exclusive_amount.as_ref().unwrap_or(&Decimal::ZERO),
        Some(2),
    );
    w.text_element(
        "cbc:TaxExclusiveAmount",
        &[("currencyID", currency_id)],
        &tax_excl,
    );
    let tax_incl = NumberFormatter::format_default(
        lmt.tax_inclusive_amount.as_ref().unwrap_or(&Decimal::ZERO),
        Some(2),
    );
    w.text_element(
        "cbc:TaxInclusiveAmount",
        &[("currencyID", currency_id)],
        &tax_incl,
    );
    if let Some(v) = &lmt.allowance_total_amount {
        let formatted = NumberFormatter::format_default(v, Some(2));
        w.text_element(
            "cbc:AllowanceTotalAmount",
            &[("currencyID", currency_id)],
            &formatted,
        );
    }
    if let Some(v) = &lmt.charge_total_amount {
        let formatted = NumberFormatter::format_default(v, Some(2));
        w.text_element(
            "cbc:ChargeTotalAmount",
            &[("currencyID", currency_id)],
            &formatted,
        );
    }
    if let Some(v) = &lmt.prepaid_amount {
        let formatted = NumberFormatter::format_default(v, Some(2));
        w.text_element("cbc:PrepaidAmount", &[("currencyID", currency_id)], &formatted);
    }
    if let Some(v) = &lmt.payable_rounding_amount {
        let formatted = NumberFormatter::format_default(v, Some(2));
        w.text_element(
            "cbc:PayableRoundingAmount",
            &[("currencyID", currency_id)],
            &formatted,
        );
    }
    let payable =
        NumberFormatter::format_default(lmt.payable_amount.as_ref().unwrap_or(&Decimal::ZERO), Some(2));
    w.text_element("cbc:PayableAmount", &[("currencyID", currency_id)], &payable);
    w.close_element(tag);
    Ok(())
}

fn write_line(
    w: &mut XmlWriter,
    line: &InvoiceLine,
    kind: LineKind,
    currency_id: &str,
) -> Result<(), UblError> {
    let (line_tag, qty_tag) = match kind {
        LineKind::Invoice => ("cac:InvoiceLine", "cbc:InvoicedQuantity"),
        LineKind::CreditNote => ("cac:CreditNoteLine", "cbc:CreditedQuantity"),
        LineKind::DebitNote => ("cac:DebitNoteLine", "cbc:DebitedQuantity"),
    };

    w.open_element(line_tag, &[]);
    w.optional_text_element("cbc:ID", &[], line.id.as_deref());

    if let Some(note) = line.note.as_deref()
        && !php_empty_str(note)
    {
        w.text_element("cbc:Note", &[], note);
    }

    let mut qty_attrs: Vec<(&str, &str)> = Vec::new();
    if let Some(uc) = line.unit_code.as_deref() {
        qty_attrs.push(("unitCode", uc));
    }
    if let Some(uclid) = line.unit_code_list_id.as_deref()
        && !php_empty_str(uclid)
    {
        qty_attrs.push(("unitCodeListID", uclid));
    }
    let qty =
        NumberFormatter::format_default(line.invoiced_quantity.as_ref().unwrap_or(&Decimal::ZERO), None);
    w.text_element(qty_tag, &qty_attrs, &qty);

    let line_ext = NumberFormatter::format_default(
        line.line_extension_amount.as_ref().unwrap_or(&Decimal::ZERO),
        Some(2),
    );
    w.text_element(
        "cbc:LineExtensionAmount",
        &[("currencyID", currency_id)],
        &line_ext,
    );

    if let Some(v) = &line.accounting_cost_code {
        w.text_element("cbc:AccountingCostCode", &[], v);
    }
    if let Some(v) = &line.accounting_cost {
        w.text_element("cbc:AccountingCost", &[], v);
    }
    if let Some(period) = &line.invoice_period {
        write_invoice_period(w, period)?;
    }
    if let Some(olr) = &line.order_line_reference {
        write_order_line_reference(w, olr)?;
    }
    // On an invoice line the allowances and charges come before the tax total, on a credit note line
    // and a debit note line after it. PHP writes the order of an invoice line for all three.
    let allowance_charges = |w: &mut XmlWriter| -> Result<(), UblError> {
        for ac in &line.allowance_charges {
            write_allowance_charge(w, ac, currency_id)?;
        }
        Ok(())
    };
    match kind {
        LineKind::Invoice => {
            allowance_charges(w)?;
            if let Some(tt) = &line.tax_total {
                write_tax_total(w, tt, currency_id)?;
            }
        }
        LineKind::CreditNote | LineKind::DebitNote => {
            if let Some(tt) = &line.tax_total {
                write_tax_total(w, tt, currency_id)?;
            }
            allowance_charges(w)?;
        }
    }
    if let Some(item) = &line.item {
        write_item(w, item)?;
    }
    if let Some(price) = &line.price {
        write_price(w, price, currency_id)?;
    }

    w.close_element(line_tag);
    Ok(())
}

fn write_item(w: &mut XmlWriter, item: &Item) -> Result<(), UblError> {
    w.open_element("cac:Item", &[]);
    if let Some(desc) = item.description.as_deref()
        && !php_empty_str(desc)
    {
        w.text_element("cbc:Description", &[], desc);
    }
    w.optional_text_element("cbc:Name", &[], item.name.as_deref());
    if let Some(bid) = item.buyers_item_identification.as_deref()
        && !php_empty_str(bid)
    {
        w.open_element("cac:BuyersItemIdentification", &[]);
        w.text_element("cbc:ID", &[], bid);
        w.close_element("cac:BuyersItemIdentification");
    }
    if let Some(sid) = item.sellers_item_identification.as_deref()
        && !php_empty_str(sid)
    {
        w.open_element("cac:SellersItemIdentification", &[]);
        w.text_element("cbc:ID", &[], sid);
        w.close_element("cac:SellersItemIdentification");
    }
    if let Some(std_id) = item.standard_item_identification.as_deref()
        && !php_empty_str(std_id)
    {
        let attrs: Vec<(&str, &str)> = item
            .standard_item_identification_attributes
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        w.open_element("cac:StandardItemIdentification", &[]);
        w.text_element("cbc:ID", &attrs, std_id);
        w.close_element("cac:StandardItemIdentification");
    }
    if let Some(country) = &item.origin_country {
        write_country(w, "cac:OriginCountry", country);
    }
    if let Some(cc) = &item.commodity_classification {
        write_commodity_classification(w, cc);
    }
    if let Some(ctc) = &item.classified_tax_category {
        write_classified_tax_category(w, ctc)?;
    }
    for prop in &item.additional_item_properties {
        write_additional_item_property(w, prop);
    }
    w.close_element("cac:Item");
    Ok(())
}

fn write_commodity_classification(w: &mut XmlWriter, cc: &CommodityClassification) {
    w.open_element("cac:CommodityClassification", &[]);
    let list_id = cc.item_classification_list_id.as_deref().unwrap_or("");
    let mut attrs: Vec<(&str, &str)> = vec![("listID", list_id)];
    if let Some(ver) = cc.item_classification_list_version_id.as_deref()
        && !php_empty_str(ver)
    {
        attrs.push(("listVersionID", ver));
    }
    let code = cc.item_classification_code.as_deref().unwrap_or("");
    w.text_element("cbc:ItemClassificationCode", &attrs, code);
    w.close_element("cac:CommodityClassification");
}

fn write_additional_item_property(w: &mut XmlWriter, prop: &AdditionalItemProperty) {
    if prop.name.is_none() && prop.value.is_none() {
        w.empty_element("cac:AdditionalItemProperty", &[]);
        return;
    }
    w.open_element("cac:AdditionalItemProperty", &[]);
    if let Some(name) = &prop.name {
        w.text_element("cbc:Name", &[], name);
    }
    if let Some(value) = &prop.value {
        w.text_element("cbc:Value", &[], value);
    }
    w.close_element("cac:AdditionalItemProperty");
}

fn write_price(w: &mut XmlWriter, price: &Price, currency_id: &str) -> Result<(), UblError> {
    w.open_element("cac:Price", &[]);
    let amount = NumberFormatter::format_default(price.price_amount.as_ref().unwrap_or(&Decimal::ZERO), None);
    w.text_element("cbc:PriceAmount", &[("currencyID", currency_id)], &amount);
    if let Some(base_qty) = &price.base_quantity {
        let mut attrs: Vec<(&str, &str)> = Vec::new();
        if let Some(uc) = price.unit_code.as_deref() {
            attrs.push(("unitCode", uc));
        }
        if let Some(uclid) = price.unit_code_list_id.as_deref()
            && !php_empty_str(uclid)
        {
            attrs.push(("unitCodeListID", uclid));
        }
        let qty = NumberFormatter::format_default(base_qty, None);
        w.text_element("cbc:BaseQuantity", &attrs, &qty);
    }
    if let Some(ac) = &price.allowance_charge {
        write_allowance_charge(w, ac, currency_id)?;
    }
    w.close_element("cac:Price");
    Ok(())
}
