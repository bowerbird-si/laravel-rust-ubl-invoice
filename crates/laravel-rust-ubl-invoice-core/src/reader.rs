//! Safe, bounded OASIS UBL 2.1 XML reader with XXE/DTD protection.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT) with strict resource bounds and DTD rejection.

use quick_xml::events::{BytesStart, Event};
use quick_xml::name::ResolveResult;
use quick_xml::{NsReader, XmlVersion};

use crate::model::{
    AccountingParty, AdditionalDocumentReference, AdditionalItemProperty, Address, AddressLine,
    AllowanceCharge, Attachment, BillingReference, ClassifiedTaxCategory, CommodityClassification, Contact,
    ContractDocumentReference, Country, CreditNote, CreditNoteLine, DebitNote, DebitNoteLine, Delivery,
    DespatchDocumentReference, FinancialInstitutionBranch, Invoice, InvoiceDocumentReference, InvoiceLine,
    InvoicePeriod, Item, LegalEntity, LegalMonetaryTotal, OrderLineReference, OrderReference,
    OriginatorDocumentReference, Party, PartyTaxScheme, PayeeFinancialAccount, PayeeParty, PaymentMandate,
    PaymentMeans, PaymentTerms, Price, ProjectReference, ReasonCode, ReceiptDocumentReference,
    SettlementPeriod, TaxCategory, TaxScheme, TaxSubTotal, TaxTotal, UblDocument,
};
use crate::{LimitKind, Schema, UblDate, UblError, UblTime};

/// Default maximum raw XML input size (10 MiB).
pub const DEFAULT_MAX_XML_BYTES: usize = 10 * 1024 * 1024;
/// Default maximum XML element nesting depth (`64`).
pub const DEFAULT_MAX_DEPTH: usize = 64;
/// Default maximum XML element count (`100_000`).
pub const DEFAULT_MAX_ELEMENTS: usize = 100_000;
/// Default maximum attributes on a single XML element (`64`).
pub const DEFAULT_MAX_ATTRIBUTES_PER_ELEMENT: usize = 64;
/// Default maximum cumulative text/CDATA bytes stored while parsing (10 MiB).
pub const DEFAULT_MAX_TEXT_BYTES: usize = 10 * 1024 * 1024;

/// Safety limits enforced by [`Reader`] on untrusted XML input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReaderLimits {
    /// Maximum input XML size in bytes (default 10 MiB).
    pub max_xml_bytes: usize,
    /// Maximum XML element nesting depth (default `64`).
    pub max_depth: usize,
    /// Maximum total XML elements in a document (default `100_000`).
    pub max_elements: usize,
    /// Maximum attributes allowed on a single XML element (default `64`).
    pub max_attributes_per_element: usize,
    /// Maximum cumulative text and CDATA bytes retained while parsing (default 10 MiB).
    pub max_text_bytes: usize,
}

impl Default for ReaderLimits {
    fn default() -> Self {
        Self::new()
    }
}

impl ReaderLimits {
    /// Creates [`ReaderLimits`] with conservative default bounds.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            max_xml_bytes: DEFAULT_MAX_XML_BYTES,
            max_depth: DEFAULT_MAX_DEPTH,
            max_elements: DEFAULT_MAX_ELEMENTS,
            max_attributes_per_element: DEFAULT_MAX_ATTRIBUTES_PER_ELEMENT,
            max_text_bytes: DEFAULT_MAX_TEXT_BYTES,
        }
    }

    /// Sets the maximum input XML size in bytes.
    #[must_use]
    pub const fn with_max_xml_bytes(mut self, limit: usize) -> Self {
        self.max_xml_bytes = limit;
        self
    }

    /// Sets the maximum XML element nesting depth.
    #[must_use]
    pub const fn with_max_depth(mut self, limit: usize) -> Self {
        self.max_depth = limit;
        self
    }

    /// Sets the maximum total XML element count.
    #[must_use]
    pub const fn with_max_elements(mut self, limit: usize) -> Self {
        self.max_elements = limit;
        self
    }

    /// Sets the maximum attributes allowed on a single XML element.
    #[must_use]
    pub const fn with_max_attributes_per_element(mut self, limit: usize) -> Self {
        self.max_attributes_per_element = limit;
        self
    }

    /// Sets the maximum cumulative text/CDATA bytes retained while parsing.
    #[must_use]
    pub const fn with_max_text_bytes(mut self, limit: usize) -> Self {
        self.max_text_bytes = limit;
        self
    }
}

/// Safe, bounded UBL 2.1 XML reader.
///
/// Rejects `<!DOCTYPE ...>` declarations, DTDs, and non-predefined XML entities, and enforces
/// configurable [`ReaderLimits`] on input size, nesting depth, element count, attribute count,
/// and text size.
///
/// PHP equivalent: `NumNum\UBL\Reader::ubl()`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Reader {
    limits: ReaderLimits,
}

impl Reader {
    /// Creates a [`Reader`] with default [`ReaderLimits`].
    #[must_use]
    pub const fn new() -> Self {
        Self {
            limits: ReaderLimits::new(),
        }
    }

    /// Creates a [`Reader`] with custom [`ReaderLimits`].
    #[must_use]
    pub const fn with_limits(limits: ReaderLimits) -> Self {
        Self { limits }
    }

    /// Returns the active [`ReaderLimits`].
    #[must_use]
    pub const fn limits(&self) -> ReaderLimits {
        self.limits
    }

    /// Parses any supported UBL document (`Invoice`, `CreditNote`, or `DebitNote`) from XML text.
    ///
    /// PHP equivalent: `Reader::ubl()->parse($xml)`.
    pub fn parse(&self, xml: &str) -> Result<UblDocument, UblError> {
        self.parse_bytes(xml.as_bytes())
    }

    /// Parses any supported UBL document from raw UTF-8 XML bytes.
    pub fn parse_bytes(&self, xml: &[u8]) -> Result<UblDocument, UblError> {
        if xml.len() > self.limits.max_xml_bytes {
            return Err(UblError::LimitExceeded {
                kind: LimitKind::MaxXmlBytes,
                limit: self.limits.max_xml_bytes,
            });
        }
        let xml_str =
            std::str::from_utf8(xml).map_err(|e| UblError::XmlParse(format!("invalid UTF-8: {e}")))?;

        let root = parse_bounded_tree(xml_str, self.limits)?;
        match (root.namespace.as_str(), root.local_name.as_str()) {
            (Schema::INVOICE_NS, "Invoice") => Ok(UblDocument::Invoice(Box::new(parse_invoice(&root)?))),
            (Schema::CREDITNOTE_NS, "CreditNote") => {
                Ok(UblDocument::CreditNote(Box::new(parse_credit_note(&root)?)))
            }
            (Schema::DEBITNOTE_NS, "DebitNote") => {
                Ok(UblDocument::DebitNote(Box::new(parse_debit_note(&root)?)))
            }
            (ns, local) => Err(UblError::UnsupportedDocument(if ns.is_empty() {
                local.to_owned()
            } else {
                format!("{{{ns}}}{local}")
            })),
        }
    }

    /// Parses an [`Invoice`] from XML text, returning [`UblError::UnexpectedDocumentKind`] if the
    /// root element is a `CreditNote` or `DebitNote`.
    pub fn parse_invoice(&self, xml: &str) -> Result<Invoice, UblError> {
        match self.parse(xml)? {
            UblDocument::Invoice(inv) => Ok(*inv),
            other => Err(UblError::UnexpectedDocumentKind {
                expected: "Invoice",
                actual: other.kind_name(),
            }),
        }
    }

    /// Parses a [`CreditNote`] from XML text.
    pub fn parse_credit_note(&self, xml: &str) -> Result<CreditNote, UblError> {
        match self.parse(xml)? {
            UblDocument::CreditNote(cn) => Ok(*cn),
            other => Err(UblError::UnexpectedDocumentKind {
                expected: "CreditNote",
                actual: other.kind_name(),
            }),
        }
    }

    /// Parses a [`DebitNote`] from XML text.
    pub fn parse_debit_note(&self, xml: &str) -> Result<DebitNote, UblError> {
        match self.parse(xml)? {
            UblDocument::DebitNote(dn) => Ok(*dn),
            other => Err(UblError::UnexpectedDocumentKind {
                expected: "DebitNote",
                actual: other.kind_name(),
            }),
        }
    }
}

#[derive(Debug)]
struct XmlNode {
    namespace: String,
    local_name: String,
    attributes: Vec<(String, String)>,
    text: String,
    has_text_or_empty: bool,
    children: Vec<XmlNode>,
}

impl XmlNode {
    fn child(&self, ns: &str, local: &str) -> Option<&Self> {
        self.children
            .iter()
            .find(|c| c.namespace == ns && c.local_name == local)
    }

    fn children_named<'a>(&'a self, ns: &'a str, local: &'a str) -> impl Iterator<Item = &'a Self> {
        self.children
            .iter()
            .filter(move |c| c.namespace == ns && c.local_name == local)
    }

    fn child_text(&self, ns: &str, local: &str) -> Option<&str> {
        let node = self.child(ns, local)?;
        if !node.has_text_or_empty && node.text.is_empty() {
            return None;
        }
        Some(node.text.as_str())
    }

    fn attr(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

fn parse_bounded_tree(xml: &str, limits: ReaderLimits) -> Result<XmlNode, UblError> {
    let mut reader = NsReader::from_str(xml);
    reader.config_mut().check_end_names = true;
    reader.config_mut().expand_empty_elements = false;

    let mut stack: Vec<XmlNode> = Vec::new();
    let mut root: Option<XmlNode> = None;
    let mut total_elements: usize = 0;
    let mut total_text_bytes: usize = 0;

    loop {
        let (ns_result, event) = reader
            .read_resolved_event()
            .map_err(|e| UblError::XmlParse(e.to_string()))?;

        match event {
            Event::DocType(_) => return Err(UblError::DisallowedDtd),
            Event::Start(ref e) => {
                total_elements = total_elements.saturating_add(1);
                if total_elements > limits.max_elements {
                    return Err(UblError::LimitExceeded {
                        kind: LimitKind::MaxElements,
                        limit: limits.max_elements,
                    });
                }
                let next_depth = stack.len().saturating_add(1);
                if next_depth > limits.max_depth {
                    return Err(UblError::LimitExceeded {
                        kind: LimitKind::MaxDepth,
                        limit: limits.max_depth,
                    });
                }
                let node = build_xml_node(ns_result, e, limits, &mut total_text_bytes)?;
                stack.push(node);
            }
            Event::Empty(ref e) => {
                total_elements = total_elements.saturating_add(1);
                if total_elements > limits.max_elements {
                    return Err(UblError::LimitExceeded {
                        kind: LimitKind::MaxElements,
                        limit: limits.max_elements,
                    });
                }
                let next_depth = stack.len().saturating_add(1);
                if next_depth > limits.max_depth {
                    return Err(UblError::LimitExceeded {
                        kind: LimitKind::MaxDepth,
                        limit: limits.max_depth,
                    });
                }
                let mut node = build_xml_node(ns_result, e, limits, &mut total_text_bytes)?;
                node.has_text_or_empty = false;
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else if root.is_none() {
                    root = Some(node);
                } else {
                    return Err(UblError::XmlParse(
                        "multiple root elements in XML document".to_owned(),
                    ));
                }
            }
            Event::End(_) => {
                let Some(finished) = stack.pop() else {
                    return Err(UblError::XmlParse("unexpected closing XML tag".to_owned()));
                };
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(finished);
                } else if root.is_none() {
                    root = Some(finished);
                } else {
                    return Err(UblError::XmlParse(
                        "multiple root elements in XML document".to_owned(),
                    ));
                }
            }
            Event::Text(ref e) => {
                if let Some(current) = stack.last_mut() {
                    let text = e
                        .xml_content(XmlVersion::Implicit1_0)
                        .map_err(|err| UblError::XmlParse(err.to_string()))?;
                    if !text.is_empty() {
                        append_bounded_text(current, &text, limits, &mut total_text_bytes)?;
                    }
                }
            }
            Event::CData(ref e) => {
                if let Some(current) = stack.last_mut() {
                    let text = e
                        .xml_content(XmlVersion::Implicit1_0)
                        .map_err(|err| UblError::XmlParse(err.to_string()))?;
                    if !text.is_empty() {
                        append_bounded_text(current, &text, limits, &mut total_text_bytes)?;
                    }
                }
            }
            Event::GeneralRef(ref e) => {
                if let Some(current) = stack.last_mut() {
                    let name = e
                        .xml_content(XmlVersion::Implicit1_0)
                        .map_err(|err| UblError::XmlParse(err.to_string()))?;
                    let resolved = resolve_xml_entity(&name)?;
                    append_bounded_text(current, &resolved, limits, &mut total_text_bytes)?;
                }
            }
            Event::Decl(_) | Event::Comment(_) | Event::PI(_) => {}
            Event::Eof => break,
        }
    }

    if !stack.is_empty() {
        return Err(UblError::XmlParse("unclosed XML element".to_owned()));
    }

    root.ok_or_else(|| UblError::XmlParse("empty XML document".to_owned()))
}

fn build_xml_node(
    ns_result: ResolveResult<'_>,
    e: &BytesStart<'_>,
    limits: ReaderLimits,
    total_text_bytes: &mut usize,
) -> Result<XmlNode, UblError> {
    let namespace = match ns_result {
        ResolveResult::Bound(ns) => std::str::from_utf8(ns.into_inner())
            .map_err(|err| UblError::XmlParse(err.to_string()))?
            .to_owned(),
        ResolveResult::Unbound => String::new(),
        ResolveResult::Unknown(prefix) => {
            let p = String::from_utf8_lossy(&prefix);
            return Err(UblError::XmlParse(format!("unbound XML namespace prefix: {p}")));
        }
    };

    let local_name = std::str::from_utf8(e.local_name().into_inner())
        .map_err(|err| UblError::XmlParse(err.to_string()))?
        .to_owned();

    let mut attributes = Vec::new();
    let mut attr_count: usize = 0;

    for attr_res in e.attributes() {
        let attr = attr_res.map_err(|err| UblError::XmlParse(err.to_string()))?;
        let key_bytes = attr.key.as_ref();
        if key_bytes == b"xmlns" || key_bytes.starts_with(b"xmlns:") {
            continue;
        }
        attr_count = attr_count.saturating_add(1);
        if attr_count > limits.max_attributes_per_element {
            return Err(UblError::LimitExceeded {
                kind: LimitKind::MaxAttributesPerElement,
                limit: limits.max_attributes_per_element,
            });
        }
        let key = std::str::from_utf8(attr.key.local_name().into_inner())
            .map_err(|err| UblError::XmlParse(err.to_string()))?
            .to_owned();
        let val = attr
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|err| UblError::XmlParse(err.to_string()))?
            .into_owned();
        *total_text_bytes = total_text_bytes
            .saturating_add(key.len())
            .saturating_add(val.len());
        if *total_text_bytes > limits.max_text_bytes {
            return Err(UblError::LimitExceeded {
                kind: LimitKind::MaxTextBytes,
                limit: limits.max_text_bytes,
            });
        }
        attributes.push((key, val));
    }

    Ok(XmlNode {
        namespace,
        local_name,
        attributes,
        text: String::new(),
        has_text_or_empty: true,
        children: Vec::new(),
    })
}

fn append_bounded_text(
    node: &mut XmlNode,
    text: &str,
    limits: ReaderLimits,
    total_text_bytes: &mut usize,
) -> Result<(), UblError> {
    *total_text_bytes = total_text_bytes.saturating_add(text.len());
    if *total_text_bytes > limits.max_text_bytes {
        return Err(UblError::LimitExceeded {
            kind: LimitKind::MaxTextBytes,
            limit: limits.max_text_bytes,
        });
    }
    node.text.push_str(text);
    node.has_text_or_empty = true;
    Ok(())
}

fn resolve_xml_entity(name: &str) -> Result<String, UblError> {
    match name {
        "amp" => Ok("&".to_owned()),
        "lt" => Ok("<".to_owned()),
        "gt" => Ok(">".to_owned()),
        "quot" => Ok("\"".to_owned()),
        "apos" => Ok("'".to_owned()),
        _ if name.starts_with('#') => {
            let num_str = &name[1..];
            let code = if let Some(hex) = num_str.strip_prefix('x').or_else(|| num_str.strip_prefix('X')) {
                u32::from_str_radix(hex, 16)
            } else {
                num_str.parse::<u32>()
            }
            .map_err(|_| UblError::XmlParse(format!("invalid numeric character reference: &{name};")))?;
            let ch = char::from_u32(code).ok_or_else(|| {
                UblError::XmlParse(format!("invalid Unicode scalar in reference: &{name};"))
            })?;
            // Reject XML 1.0 disallowed control characters (except \t, \n, \r).
            if matches!(code, 0x00..=0x08 | 0x0B | 0x0C | 0x0E..=0x1F) {
                return Err(UblError::XmlParse(format!(
                    "disallowed XML 1.0 control character: &{name};"
                )));
            }
            Ok(ch.to_string())
        }
        _ => Err(UblError::XmlParse(format!(
            "disallowed or unknown XML entity reference: &{name};"
        ))),
    }
}

fn parse_f64(value: &str) -> Result<f64, UblError> {
    let parsed: f64 = value
        .trim()
        .parse()
        .map_err(|_| UblError::XmlParse(format!("invalid decimal value: {value}")))?;
    if !parsed.is_finite() {
        return Err(UblError::InvalidNumber);
    }
    Ok(parsed)
}

fn parse_i32(value: &str) -> Result<i32, UblError> {
    value
        .trim()
        .parse::<i32>()
        .map_err(|_| UblError::XmlParse(format!("invalid integer value: {value}")))
}

fn parse_bool(value: &str) -> Result<bool, UblError> {
    match value.trim() {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        other => Err(UblError::XmlParse(format!("invalid boolean value: {other}"))),
    }
}

fn parse_invoice(node: &XmlNode) -> Result<Invoice, UblError> {
    let mut inv = Invoice::new();
    inv.ubl_version_id = node.child_text(Schema::CBC_NS, "UBLVersionID").map(str::to_owned);
    inv.customization_id = node
        .child_text(Schema::CBC_NS, "CustomizationID")
        .map(str::to_owned);
    inv.profile_id = node.child_text(Schema::CBC_NS, "ProfileID").map(str::to_owned);
    inv.id = node.child_text(Schema::CBC_NS, "ID").map(str::to_owned);
    inv.copy_indicator = match node.child_text(Schema::CBC_NS, "CopyIndicator") {
        Some(v) => Some(parse_bool(v)?),
        None => None,
    };
    inv.issue_date = match node.child_text(Schema::CBC_NS, "IssueDate") {
        Some(v) => Some(UblDate::parse(v)?),
        None => None,
    };
    inv.issue_time = match node.child_text(Schema::CBC_NS, "IssueTime") {
        Some(v) => Some(UblTime::parse(v)?),
        None => None,
    };
    inv.due_date = match node.child_text(Schema::CBC_NS, "DueDate") {
        Some(v) => Some(UblDate::parse(v)?),
        None => None,
    };
    inv.document_currency_code = node
        .child_text(Schema::CBC_NS, "DocumentCurrencyCode")
        .map(str::to_owned);
    inv.tax_currency_code = node
        .child_text(Schema::CBC_NS, "TaxCurrencyCode")
        .map(str::to_owned);
    inv.invoice_type_code = match node.child_text(Schema::CBC_NS, "InvoiceTypeCode") {
        Some(v) => Some(parse_i32(v)?),
        None => None,
    };
    inv.note = node.child_text(Schema::CBC_NS, "Note").map(str::to_owned);
    inv.tax_point_date = match node.child_text(Schema::CBC_NS, "TaxPointDate") {
        Some(v) => Some(UblDate::parse(v)?),
        None => None,
    };
    inv.buyer_reference = node
        .child_text(Schema::CBC_NS, "BuyerReference")
        .map(str::to_owned);
    inv.accounting_cost_code = node
        .child_text(Schema::CBC_NS, "AccountingCostCode")
        .map(str::to_owned);

    if let Some(el) = node.child(Schema::CAC_NS, "InvoicePeriod") {
        inv.invoice_period = Some(parse_invoice_period(el)?);
    }
    if let Some(el) = node.child(Schema::CAC_NS, "OrderReference") {
        inv.order_reference = Some(parse_order_reference(el)?);
    }
    if let Some(el) = node.child(Schema::CAC_NS, "BillingReference") {
        inv.billing_reference = Some(parse_billing_reference(el)?);
    }
    if let Some(el) = node.child(Schema::CAC_NS, "ContractDocumentReference") {
        inv.contract_document_reference = Some(ContractDocumentReference {
            id: el.child_text(Schema::CBC_NS, "ID").map(str::to_owned),
        });
    }
    if let Some(el) = node.child(Schema::CAC_NS, "DespatchDocumentReference") {
        inv.despatch_document_reference = Some(DespatchDocumentReference {
            id: el.child_text(Schema::CBC_NS, "ID").map(str::to_owned),
        });
    }
    if let Some(el) = node.child(Schema::CAC_NS, "ReceiptDocumentReference") {
        inv.receipt_document_reference = Some(ReceiptDocumentReference {
            id: el.child_text(Schema::CBC_NS, "ID").map(str::to_owned),
        });
    }
    if let Some(el) = node.child(Schema::CAC_NS, "OriginatorDocumentReference") {
        inv.originator_document_reference = Some(OriginatorDocumentReference {
            id: el.child_text(Schema::CBC_NS, "ID").map(str::to_owned),
        });
    }
    if let Some(el) = node.child(Schema::CAC_NS, "ProjectReference") {
        inv.project_reference = Some(ProjectReference {
            id: el.child_text(Schema::CBC_NS, "ID").map(str::to_owned),
        });
    }

    let mut adrs = Vec::new();
    for el in node.children_named(Schema::CAC_NS, "AdditionalDocumentReference") {
        adrs.push(parse_additional_document_reference(el));
    }
    inv.additional_document_references = adrs;

    if let Some(el) = node.child(Schema::CAC_NS, "AccountingSupplierParty") {
        inv.accounting_supplier_party = Some(parse_accounting_party(el));
    }
    if let Some(el) = node.child(Schema::CAC_NS, "AccountingCustomerParty") {
        inv.accounting_customer_party = Some(parse_accounting_party(el));
    }
    if let Some(el) = node.child(Schema::CAC_NS, "PayeeParty") {
        inv.payee_party = Some(parse_payee_party(el));
    }
    if let Some(el) = node.child(Schema::CAC_NS, "Delivery") {
        inv.delivery = Some(parse_delivery(el)?);
    }

    let mut pms = Vec::new();
    for el in node.children_named(Schema::CAC_NS, "PaymentMeans") {
        pms.push(parse_payment_means(el)?);
    }
    inv.payment_means = Some(pms);

    if let Some(el) = node.child(Schema::CAC_NS, "PaymentTerms") {
        inv.payment_terms = Some(parse_payment_terms(el)?);
    }

    let mut acs = Vec::new();
    for el in node.children_named(Schema::CAC_NS, "AllowanceCharge") {
        acs.push(parse_allowance_charge(el)?);
    }
    inv.allowance_charges = Some(acs);

    if let Some(el) = node.child(Schema::CAC_NS, "TaxTotal") {
        inv.tax_total = Some(parse_tax_total(el)?);
    }
    if let Some(el) = node.child(Schema::CAC_NS, "LegalMonetaryTotal") {
        inv.legal_monetary_total = Some(parse_legal_monetary_total(el)?);
    }

    let mut lines = Vec::new();
    for el in node.children_named(Schema::CAC_NS, "InvoiceLine") {
        lines.push(parse_line(el, "InvoicedQuantity")?);
    }
    inv.invoice_lines = Some(lines);

    Ok(inv)
}

fn parse_credit_note(node: &XmlNode) -> Result<CreditNote, UblError> {
    let mut inner = parse_invoice(node)?;
    if let Some(code) = node.child_text(Schema::CBC_NS, "CreditNoteTypeCode") {
        inner.invoice_type_code = Some(parse_i32(code)?);
    }
    inner.invoice_lines = None;

    let mut lines = Vec::new();
    for el in node.children_named(Schema::CAC_NS, "CreditNoteLine") {
        lines.push(CreditNoteLine {
            inner: parse_line(el, "CreditedQuantity")?,
        });
    }

    Ok(CreditNote {
        inner,
        credit_note_lines: Some(lines),
    })
}

fn parse_debit_note(node: &XmlNode) -> Result<DebitNote, UblError> {
    let mut inner = parse_invoice(node)?;
    if inner.legal_monetary_total.is_none()
        && let Some(el) = node.child(Schema::CAC_NS, "RequestedMonetaryTotal")
    {
        inner.legal_monetary_total = Some(parse_legal_monetary_total(el)?);
    }
    inner.invoice_lines = None;

    let mut lines = Vec::new();
    for el in node.children_named(Schema::CAC_NS, "DebitNoteLine") {
        lines.push(DebitNoteLine {
            inner: parse_line(el, "DebitedQuantity")?,
        });
    }

    Ok(DebitNote {
        inner,
        debit_note_lines: Some(lines),
    })
}

fn parse_accounting_party(node: &XmlNode) -> AccountingParty {
    AccountingParty {
        supplier_assigned_account_id: node
            .child_text(Schema::CBC_NS, "SupplierAssignedAccountID")
            .map(str::to_owned),
        party: node.child(Schema::CAC_NS, "Party").map(parse_party),
        accounting_contact: node.child(Schema::CAC_NS, "AccountingContact").map(parse_contact),
    }
}

fn parse_party(node: &XmlNode) -> Party {
    let endpoint = node.child(Schema::CBC_NS, "EndpointID");
    let party_ident_id = node
        .child(Schema::CAC_NS, "PartyIdentification")
        .and_then(|pi| pi.child(Schema::CBC_NS, "ID"));
    let party_name = node
        .child(Schema::CAC_NS, "PartyName")
        .and_then(|pn| pn.child_text(Schema::CBC_NS, "Name"))
        .map(str::to_owned);
    let physical_location = node
        .child(Schema::CAC_NS, "PhysicalLocation")
        .and_then(|pl| pl.child(Schema::CAC_NS, "Address"))
        .map(parse_address);

    Party {
        name: party_name,
        party_identification_id: party_ident_id
            .filter(|n| n.has_text_or_empty)
            .map(|n| n.text.clone()),
        party_identification_scheme_id: party_ident_id.and_then(|n| n.attr("schemeID")).map(str::to_owned),
        party_identification_scheme_name: party_ident_id
            .and_then(|n| n.attr("schemeName"))
            .map(str::to_owned),
        postal_address: node.child(Schema::CAC_NS, "PostalAddress").map(parse_address),
        physical_location,
        contact: node.child(Schema::CAC_NS, "Contact").map(parse_contact),
        party_tax_scheme: node
            .child(Schema::CAC_NS, "PartyTaxScheme")
            .map(parse_party_tax_scheme),
        legal_entity: node
            .child(Schema::CAC_NS, "PartyLegalEntity")
            .map(parse_legal_entity),
        endpoint_id: endpoint.filter(|n| n.has_text_or_empty).map(|n| n.text.clone()),
        endpoint_id_scheme_id: endpoint.and_then(|n| n.attr("schemeID")).map(str::to_owned),
    }
}

fn parse_address(node: &XmlNode) -> Address {
    let address_lines = node
        .children_named(Schema::CAC_NS, "AddressLine")
        .map(|el| AddressLine {
            line: el.child_text(Schema::CBC_NS, "Line").map(str::to_owned),
        })
        .collect();
    Address {
        street_name: node.child_text(Schema::CBC_NS, "StreetName").map(str::to_owned),
        additional_street_name: node
            .child_text(Schema::CBC_NS, "AdditionalStreetName")
            .map(str::to_owned),
        building_number: node
            .child_text(Schema::CBC_NS, "BuildingNumber")
            .map(str::to_owned),
        city_name: node.child_text(Schema::CBC_NS, "CityName").map(str::to_owned),
        postal_zone: node.child_text(Schema::CBC_NS, "PostalZone").map(str::to_owned),
        country_subentity: node
            .child_text(Schema::CBC_NS, "CountrySubentity")
            .map(str::to_owned),
        address_lines,
        country: node.child(Schema::CAC_NS, "Country").map(parse_country),
    }
}

fn parse_country(node: &XmlNode) -> Country {
    let code_el = node.child(Schema::CBC_NS, "IdentificationCode");
    Country {
        identification_code: code_el.filter(|n| n.has_text_or_empty).map(|n| n.text.clone()),
        list_id: code_el.and_then(|n| n.attr("listID")).map(str::to_owned),
    }
}

fn parse_contact(node: &XmlNode) -> Contact {
    Contact {
        id: node.child_text(Schema::CBC_NS, "ID").map(str::to_owned),
        name: node.child_text(Schema::CBC_NS, "Name").map(str::to_owned),
        telephone: node.child_text(Schema::CBC_NS, "Telephone").map(str::to_owned),
        telefax: node.child_text(Schema::CBC_NS, "Telefax").map(str::to_owned),
        electronic_mail: node
            .child_text(Schema::CBC_NS, "ElectronicMail")
            .map(str::to_owned),
    }
}

fn parse_legal_entity(node: &XmlNode) -> LegalEntity {
    let cid = node.child(Schema::CBC_NS, "CompanyID");
    let form = node.child(Schema::CBC_NS, "CompanyLegalForm");
    LegalEntity {
        registration_name: node
            .child_text(Schema::CBC_NS, "RegistrationName")
            .map(str::to_owned),
        company_id: cid.filter(|n| n.has_text_or_empty).map(|n| n.text.clone()),
        company_id_attributes: cid
            .filter(|n| !n.attributes.is_empty())
            .map(|n| n.attributes.clone()),
        company_legal_form: form.filter(|n| n.has_text_or_empty).map(|n| n.text.clone()),
        company_legal_form_attributes: form
            .filter(|n| !n.attributes.is_empty())
            .map(|n| n.attributes.clone()),
    }
}

fn parse_party_tax_scheme(node: &XmlNode) -> PartyTaxScheme {
    PartyTaxScheme {
        registration_name: node
            .child_text(Schema::CBC_NS, "RegistrationName")
            .map(str::to_owned),
        company_id: node.child_text(Schema::CBC_NS, "CompanyID").map(str::to_owned),
        tax_scheme: node.child(Schema::CAC_NS, "TaxScheme").map(parse_tax_scheme),
    }
}

fn parse_tax_scheme(node: &XmlNode) -> TaxScheme {
    TaxScheme {
        id: node.child_text(Schema::CBC_NS, "ID").map(str::to_owned),
        name: node.child_text(Schema::CBC_NS, "Name").map(str::to_owned),
        tax_type_code: node.child_text(Schema::CBC_NS, "TaxTypeCode").map(str::to_owned),
        currency_code: node.child_text(Schema::CBC_NS, "CurrencyCode").map(str::to_owned),
    }
}

fn parse_payee_party(node: &XmlNode) -> PayeeParty {
    let pid = node
        .child(Schema::CAC_NS, "PartyIdentification")
        .and_then(|el| el.child(Schema::CBC_NS, "ID"));
    let pname = node
        .child(Schema::CAC_NS, "PartyName")
        .and_then(|el| el.child_text(Schema::CBC_NS, "Name"))
        .map(str::to_owned);
    let legal = node
        .child(Schema::CAC_NS, "PartyLegalEntity")
        .map(parse_legal_entity);

    PayeeParty {
        party_identification_id: pid.filter(|n| n.has_text_or_empty).map(|n| n.text.clone()),
        party_identification_scheme_id: pid.and_then(|n| n.attr("schemeID")).map(str::to_owned),
        party_name: pname,
        party_legal_entity_company_id: legal.as_ref().and_then(|l| l.company_id.clone()),
        party_legal_entity_company_scheme_id: legal
            .as_ref()
            .and_then(|l| l.company_id_scheme_id().map(str::to_owned)),
    }
}

fn parse_delivery(node: &XmlNode) -> Result<Delivery, UblError> {
    let actual_delivery_date = match node.child_text(Schema::CBC_NS, "ActualDeliveryDate") {
        Some(v) => Some(UblDate::parse(v)?),
        None => None,
    };
    let delivery_location = node
        .child(Schema::CAC_NS, "DeliveryLocation")
        .and_then(|dl| dl.child(Schema::CAC_NS, "Address"))
        .map(parse_address);
    let delivery_party = node.child(Schema::CAC_NS, "DeliveryParty").map(parse_party);
    Ok(Delivery {
        actual_delivery_date,
        delivery_location,
        delivery_party,
    })
}

fn parse_payment_means(node: &XmlNode) -> Result<PaymentMeans, UblError> {
    let code_el = node.child(Schema::CBC_NS, "PaymentMeansCode");
    let payment_due_date = match node.child_text(Schema::CBC_NS, "PaymentDueDate") {
        Some(v) => Some(UblDate::parse(v)?),
        None => None,
    };
    Ok(PaymentMeans {
        payment_means_code: code_el.filter(|n| n.has_text_or_empty).map(|n| n.text.clone()),
        payment_means_code_attributes: code_el.map(|n| n.attributes.clone()).unwrap_or_default(),
        payment_due_date,
        instruction_id: node
            .child_text(Schema::CBC_NS, "InstructionID")
            .map(str::to_owned),
        instruction_note: node
            .child_text(Schema::CBC_NS, "InstructionNote")
            .map(str::to_owned),
        payment_id: node.child_text(Schema::CBC_NS, "PaymentID").map(str::to_owned),
        payee_financial_account: node
            .child(Schema::CAC_NS, "PayeeFinancialAccount")
            .map(parse_payee_financial_account),
        payment_mandate: node
            .child(Schema::CAC_NS, "PaymentMandate")
            .map(parse_payment_mandate),
    })
}

fn parse_payee_financial_account(node: &XmlNode) -> PayeeFinancialAccount {
    PayeeFinancialAccount {
        id: node.child_text(Schema::CBC_NS, "ID").map(str::to_owned),
        name: node.child_text(Schema::CBC_NS, "Name").map(str::to_owned),
        financial_institution_branch: node
            .child(Schema::CAC_NS, "FinancialInstitutionBranch")
            .map(|el| FinancialInstitutionBranch {
                id: el.child_text(Schema::CBC_NS, "ID").map(str::to_owned),
            }),
    }
}

fn parse_payment_mandate(node: &XmlNode) -> PaymentMandate {
    PaymentMandate {
        id: node.child_text(Schema::CBC_NS, "ID").map(str::to_owned),
        payee_financial_account: node
            .child(Schema::CAC_NS, "PayeeFinancialAccount")
            .map(parse_payee_financial_account),
    }
}

fn parse_payment_terms(node: &XmlNode) -> Result<PaymentTerms, UblError> {
    let settlement_discount_percent = match node.child_text(Schema::CBC_NS, "SettlementDiscountPercent") {
        Some(v) => Some(parse_f64(v)?),
        None => None,
    };
    let amount = match node.child_text(Schema::CBC_NS, "Amount") {
        Some(v) => Some(parse_f64(v)?),
        None => None,
    };
    let settlement_period = match node.child(Schema::CAC_NS, "SettlementPeriod") {
        Some(el) => Some(parse_settlement_period(el)?),
        None => None,
    };
    Ok(PaymentTerms {
        note: node.child_text(Schema::CBC_NS, "Note").map(str::to_owned),
        settlement_discount_percent,
        amount,
        settlement_period,
    })
}

fn parse_settlement_period(node: &XmlNode) -> Result<SettlementPeriod, UblError> {
    let start_date = match node.child_text(Schema::CBC_NS, "StartDate") {
        Some(v) => Some(UblDate::parse(v)?),
        None => None,
    };
    let end_date = match node.child_text(Schema::CBC_NS, "EndDate") {
        Some(v) => Some(UblDate::parse(v)?),
        None => None,
    };
    Ok(SettlementPeriod { start_date, end_date })
}

fn parse_invoice_period(node: &XmlNode) -> Result<InvoicePeriod, UblError> {
    let start_date = match node.child_text(Schema::CBC_NS, "StartDate") {
        Some(v) => Some(UblDate::parse(v)?),
        None => None,
    };
    let end_date = match node.child_text(Schema::CBC_NS, "EndDate") {
        Some(v) => Some(UblDate::parse(v)?),
        None => None,
    };
    let description_code = match node.child_text(Schema::CBC_NS, "DescriptionCode") {
        Some(v) => Some(parse_i32(v)?),
        None => None,
    };
    Ok(InvoicePeriod {
        start_date,
        end_date,
        description_code,
    })
}

fn parse_order_reference(node: &XmlNode) -> Result<OrderReference, UblError> {
    let issue_date = match node.child_text(Schema::CBC_NS, "IssueDate") {
        Some(v) => Some(UblDate::parse(v)?),
        None => None,
    };
    Ok(OrderReference {
        id: node.child_text(Schema::CBC_NS, "ID").map(str::to_owned),
        sales_order_id: node.child_text(Schema::CBC_NS, "SalesOrderID").map(str::to_owned),
        issue_date,
    })
}

fn parse_billing_reference(node: &XmlNode) -> Result<BillingReference, UblError> {
    let idr = match node.child(Schema::CAC_NS, "InvoiceDocumentReference") {
        Some(el) => {
            let issue_date = match el.child_text(Schema::CBC_NS, "IssueDate") {
                Some(v) => Some(UblDate::parse(v)?),
                None => None,
            };
            Some(InvoiceDocumentReference {
                original_invoice_id: el.child_text(Schema::CBC_NS, "ID").map(str::to_owned),
                issue_date,
            })
        }
        None => None,
    };
    Ok(BillingReference {
        invoice_document_reference: idr,
    })
}

fn parse_additional_document_reference(node: &XmlNode) -> AdditionalDocumentReference {
    AdditionalDocumentReference {
        id: node.child_text(Schema::CBC_NS, "ID").map(str::to_owned),
        document_type: node.child_text(Schema::CBC_NS, "DocumentType").map(str::to_owned),
        document_type_code: node
            .child_text(Schema::CBC_NS, "DocumentTypeCode")
            .map(str::to_owned),
        document_description: node
            .child_text(Schema::CBC_NS, "DocumentDescription")
            .map(str::to_owned),
        attachment: node.child(Schema::CAC_NS, "Attachment").map(parse_attachment),
    }
}

fn parse_attachment(node: &XmlNode) -> Attachment {
    let embedded = node.child(Schema::CBC_NS, "EmbeddedDocumentBinaryObject");
    let external = node
        .child(Schema::CAC_NS, "ExternalReference")
        .and_then(|er| er.child_text(Schema::CBC_NS, "URI"))
        .map(str::to_owned);

    Attachment {
        file_path: None,
        external_reference: external,
        base64_content: embedded.filter(|n| n.has_text_or_empty).map(|n| n.text.clone()),
        file_name: embedded.and_then(|n| n.attr("filename")).map(str::to_owned),
        mime_type: embedded.and_then(|n| n.attr("mimeCode")).map(str::to_owned),
    }
}

fn parse_allowance_charge(node: &XmlNode) -> Result<AllowanceCharge, UblError> {
    let charge_indicator = node
        .child_text(Schema::CBC_NS, "ChargeIndicator")
        .is_some_and(|v| v.trim() == "true");
    let allowance_charge_reason_code = node
        .child_text(Schema::CBC_NS, "AllowanceChargeReasonCode")
        .map(ReasonCode::parse);
    let multiplier_factor_numeric = match node.child_text(Schema::CBC_NS, "MultiplierFactorNumeric") {
        Some(v) => Some(parse_f64(v)?),
        None => None,
    };
    let base_amount = match node.child_text(Schema::CBC_NS, "BaseAmount") {
        Some(v) => Some(parse_f64(v)?),
        None => None,
    };
    let amount = match node.child_text(Schema::CBC_NS, "Amount") {
        Some(v) => Some(parse_f64(v)?),
        None => None,
    };
    let tax_category = match node.child(Schema::CAC_NS, "TaxCategory") {
        Some(el) => Some(parse_tax_category(el)?),
        None => None,
    };
    Ok(AllowanceCharge {
        charge_indicator,
        allowance_charge_reason_code,
        allowance_charge_reason: node
            .child_text(Schema::CBC_NS, "AllowanceChargeReason")
            .map(str::to_owned),
        multiplier_factor_numeric,
        base_amount,
        amount,
        tax_category,
    })
}

fn parse_tax_category(node: &XmlNode) -> Result<TaxCategory, UblError> {
    let id_el = node.child(Schema::CBC_NS, "ID");
    let percent = match node.child_text(Schema::CBC_NS, "Percent") {
        Some(v) => Some(parse_f64(v)?),
        None => None,
    };
    let tax_scheme = node.child(Schema::CAC_NS, "TaxScheme").map(parse_tax_scheme);
    Ok(TaxCategory {
        id: id_el.filter(|n| n.has_text_or_empty).map(|n| n.text.clone()),
        id_attributes: id_el.map(|n| n.attributes.clone()).unwrap_or_default(),
        name: node.child_text(Schema::CBC_NS, "Name").map(str::to_owned),
        percent,
        tax_scheme,
        tax_exemption_reason: node
            .child_text(Schema::CBC_NS, "TaxExemptionReason")
            .map(str::to_owned),
        tax_exemption_reason_code: node
            .child_text(Schema::CBC_NS, "TaxExemptionReasonCode")
            .map(str::to_owned),
    })
}

fn parse_classified_tax_category(node: &XmlNode) -> Result<ClassifiedTaxCategory, UblError> {
    let id_el = node.child(Schema::CBC_NS, "ID");
    let percent = match node.child_text(Schema::CBC_NS, "Percent") {
        Some(v) => Some(parse_f64(v)?),
        None => None,
    };
    let tax_scheme = node.child(Schema::CAC_NS, "TaxScheme").map(parse_tax_scheme);
    Ok(ClassifiedTaxCategory {
        id: id_el.filter(|n| n.has_text_or_empty).map(|n| n.text.clone()),
        name: node.child_text(Schema::CBC_NS, "Name").map(str::to_owned),
        percent,
        tax_scheme,
        tax_exemption_reason: node
            .child_text(Schema::CBC_NS, "TaxExemptionReason")
            .map(str::to_owned),
        tax_exemption_reason_code: node
            .child_text(Schema::CBC_NS, "TaxExemptionReasonCode")
            .map(str::to_owned),
        scheme_id: id_el.and_then(|n| n.attr("schemeID")).map(str::to_owned),
        scheme_name: id_el.and_then(|n| n.attr("schemeName")).map(str::to_owned),
    })
}

fn parse_tax_total(node: &XmlNode) -> Result<TaxTotal, UblError> {
    let tax_amount = match node.child_text(Schema::CBC_NS, "TaxAmount") {
        Some(v) => Some(parse_f64(v)?),
        None => None,
    };
    let mut subtotals = Vec::new();
    for el in node.children_named(Schema::CAC_NS, "TaxSubtotal") {
        subtotals.push(parse_tax_sub_total(el)?);
    }
    Ok(TaxTotal {
        tax_amount,
        tax_sub_totals: subtotals,
    })
}

fn parse_tax_sub_total(node: &XmlNode) -> Result<TaxSubTotal, UblError> {
    let taxable_amount = match node.child_text(Schema::CBC_NS, "TaxableAmount") {
        Some(v) => Some(parse_f64(v)?),
        None => None,
    };
    let tax_amount = match node.child_text(Schema::CBC_NS, "TaxAmount") {
        Some(v) => Some(parse_f64(v)?),
        None => None,
    };
    let percent = match node.child_text(Schema::CBC_NS, "Percent") {
        Some(v) => Some(parse_f64(v)?),
        None => None,
    };
    let tax_category = match node.child(Schema::CAC_NS, "TaxCategory") {
        Some(el) => Some(parse_tax_category(el)?),
        None => None,
    };
    Ok(TaxSubTotal {
        taxable_amount,
        tax_amount,
        tax_category,
        percent,
    })
}

fn parse_legal_monetary_total(node: &XmlNode) -> Result<LegalMonetaryTotal, UblError> {
    let opt_f64 = |tag: &str| -> Result<Option<f64>, UblError> {
        match node.child_text(Schema::CBC_NS, tag) {
            Some(v) => Ok(Some(parse_f64(v)?)),
            None => Ok(None),
        }
    };
    Ok(LegalMonetaryTotal {
        line_extension_amount: opt_f64("LineExtensionAmount")?,
        tax_exclusive_amount: opt_f64("TaxExclusiveAmount")?,
        tax_inclusive_amount: opt_f64("TaxInclusiveAmount")?,
        allowance_total_amount: opt_f64("AllowanceTotalAmount")?,
        charge_total_amount: opt_f64("ChargeTotalAmount")?,
        prepaid_amount: opt_f64("PrepaidAmount")?,
        payable_rounding_amount: opt_f64("PayableRoundingAmount")?,
        payable_amount: opt_f64("PayableAmount")?,
    })
}

fn parse_line(node: &XmlNode, qty_tag: &str) -> Result<InvoiceLine, UblError> {
    let qty_el = node.child(Schema::CBC_NS, qty_tag);
    let invoiced_quantity = match qty_el.filter(|n| n.has_text_or_empty) {
        Some(el) => Some(parse_f64(&el.text)?),
        None => None,
    };
    let unit_code = qty_el.and_then(|el| el.attr("unitCode")).map(str::to_owned);
    let unit_code_list_id = qty_el.and_then(|el| el.attr("unitCodeListID")).map(str::to_owned);
    let line_extension_amount = match node.child_text(Schema::CBC_NS, "LineExtensionAmount") {
        Some(v) => Some(parse_f64(v)?),
        None => None,
    };
    let invoice_period = match node.child(Schema::CAC_NS, "InvoicePeriod") {
        Some(el) => Some(parse_invoice_period(el)?),
        None => None,
    };
    let order_line_reference =
        node.child(Schema::CAC_NS, "OrderLineReference")
            .map(|el| OrderLineReference {
                line_id: el.child_text(Schema::CBC_NS, "LineID").map(str::to_owned),
            });
    let mut allowance_charges = Vec::new();
    for el in node.children_named(Schema::CAC_NS, "AllowanceCharge") {
        allowance_charges.push(parse_allowance_charge(el)?);
    }
    let tax_total = match node.child(Schema::CAC_NS, "TaxTotal") {
        Some(el) => Some(parse_tax_total(el)?),
        None => None,
    };
    let item = match node.child(Schema::CAC_NS, "Item") {
        Some(el) => Some(parse_item(el)?),
        None => None,
    };
    let price = match node.child(Schema::CAC_NS, "Price") {
        Some(el) => Some(parse_price(el)?),
        None => None,
    };

    Ok(InvoiceLine {
        id: node.child_text(Schema::CBC_NS, "ID").map(str::to_owned),
        invoiced_quantity,
        line_extension_amount,
        unit_code,
        unit_code_list_id,
        tax_total,
        invoice_period,
        order_line_reference,
        note: node.child_text(Schema::CBC_NS, "Note").map(str::to_owned),
        item,
        price,
        accounting_cost_code: node
            .child_text(Schema::CBC_NS, "AccountingCostCode")
            .map(str::to_owned),
        accounting_cost: node
            .child_text(Schema::CBC_NS, "AccountingCost")
            .map(str::to_owned),
        allowance_charges,
    })
}

fn parse_item(node: &XmlNode) -> Result<Item, UblError> {
    let buyers_id = node
        .child(Schema::CAC_NS, "BuyersItemIdentification")
        .and_then(|el| el.child_text(Schema::CBC_NS, "ID"))
        .map(str::to_owned);
    let sellers_id = node
        .child(Schema::CAC_NS, "SellersItemIdentification")
        .and_then(|el| el.child_text(Schema::CBC_NS, "ID"))
        .map(str::to_owned);
    let std_el = node
        .child(Schema::CAC_NS, "StandardItemIdentification")
        .and_then(|el| el.child(Schema::CBC_NS, "ID"));
    let commodity_classification = node
        .child(Schema::CAC_NS, "CommodityClassification")
        .map(parse_commodity_classification);
    let classified_tax_category = match node.child(Schema::CAC_NS, "ClassifiedTaxCategory") {
        Some(el) => Some(parse_classified_tax_category(el)?),
        None => None,
    };
    let origin_country = node.child(Schema::CAC_NS, "OriginCountry").map(parse_country);
    let additional_item_properties = node
        .children_named(Schema::CAC_NS, "AdditionalItemProperty")
        .map(|el| AdditionalItemProperty {
            name: el.child_text(Schema::CBC_NS, "Name").map(str::to_owned),
            value: el.child_text(Schema::CBC_NS, "Value").map(str::to_owned),
        })
        .collect();

    Ok(Item {
        description: node.child_text(Schema::CBC_NS, "Description").map(str::to_owned),
        name: node.child_text(Schema::CBC_NS, "Name").map(str::to_owned),
        buyers_item_identification: buyers_id,
        sellers_item_identification: sellers_id,
        standard_item_identification: std_el.filter(|n| n.has_text_or_empty).map(|n| n.text.clone()),
        standard_item_identification_attributes: std_el.map(|n| n.attributes.clone()).unwrap_or_default(),
        commodity_classification,
        classified_tax_category,
        origin_country,
        additional_item_properties,
    })
}

fn parse_commodity_classification(node: &XmlNode) -> CommodityClassification {
    let code_el = node
        .child(Schema::CBC_NS, "ItemClassificationCode")
        .or_else(|| node.child(Schema::CBC_NS, "CommodityCode"));
    CommodityClassification {
        item_classification_code: code_el.filter(|n| n.has_text_or_empty).map(|n| n.text.clone()),
        item_classification_list_id: code_el.and_then(|n| n.attr("listID")).map(str::to_owned),
        item_classification_list_version_id: code_el.and_then(|n| n.attr("listVersionID")).map(str::to_owned),
    }
}

fn parse_price(node: &XmlNode) -> Result<Price, UblError> {
    let price_amount = match node.child_text(Schema::CBC_NS, "PriceAmount") {
        Some(v) => Some(parse_f64(v)?),
        None => None,
    };
    let base_el = node.child(Schema::CBC_NS, "BaseQuantity");
    let base_quantity = match base_el.filter(|n| n.has_text_or_empty) {
        Some(el) => Some(parse_f64(&el.text)?),
        None => None,
    };
    let allowance_charge = match node.child(Schema::CAC_NS, "AllowanceCharge") {
        Some(el) => Some(parse_allowance_charge(el)?),
        None => None,
    };
    Ok(Price {
        price_amount,
        base_quantity,
        unit_code: base_el.and_then(|el| el.attr("unitCode")).map(str::to_owned),
        unit_code_list_id: base_el
            .and_then(|el| el.attr("unitCodeListID"))
            .map(str::to_owned),
        allowance_charge,
    })
}
