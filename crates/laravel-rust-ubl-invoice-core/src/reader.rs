//! Safe, bounded OASIS UBL 2.1 XML reader with XXE/DTD protection.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT) with strict resource bounds and DTD rejection.

use std::sync::Arc;

use quick_xml::events::{BytesPI, BytesStart, Event};
use quick_xml::{Reader as Tokenizer, XmlVersion};

use crate::decimal::is_xml_space;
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
use crate::xml_writer::{is_name_char, is_name_start_char};
use crate::{Decimal, LimitKind, Schema, UblDate, UblError, UblTime};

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
/// Maximum namespace declarations in scope at one time (`256`): the declarations of an element and of
/// every element that contains it. A document has a handful in scope, whatever their number in all:
/// some libraries declare a namespace again on every element. The declarations of an element are among
/// its attributes, and this caps the bindings a lookup of a namespace walks, so that the time to read
/// grows with the size of the document only.
pub const MAX_NAMESPACE_DECLARATIONS: usize = 256;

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
            // The name and the namespace of the root are the document's text: an error never repeats them.
            _ => Err(UblError::UnsupportedDocument(
                "not an Invoice, a CreditNote or a DebitNote in a UBL namespace".to_owned(),
            )),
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
    namespace: NamespaceUri,
    local_name: String,
    attributes: Vec<(String, String)>,
    text: String,
    has_text_or_empty: bool,
    children: Vec<XmlNode>,
}

/// The namespace of an element. No element owns a copy of the URI, whatever its length: the UBL
/// namespaces are a kind, and any other is one allocation that every element in it shares.
#[derive(Debug, Clone, PartialEq, Eq)]
enum NamespaceUri {
    None,
    Invoice,
    CreditNote,
    DebitNote,
    CommonAggregate,
    CommonBasic,
    Other(Arc<str>),
}

impl NamespaceUri {
    fn as_str(&self) -> &str {
        match self {
            Self::None => "",
            Self::Invoice => Schema::INVOICE_NS,
            Self::CreditNote => Schema::CREDITNOTE_NS,
            Self::DebitNote => Schema::DEBITNOTE_NS,
            Self::CommonAggregate => Schema::CAC_NS,
            Self::CommonBasic => Schema::CBC_NS,
            Self::Other(uri) => uri,
        }
    }

    /// The namespace of UBL that a name is, or none for a name that is no namespace; nothing for
    /// any other name.
    fn of(uri: &str) -> Option<Self> {
        match uri {
            "" => Some(Self::None),
            Schema::INVOICE_NS => Some(Self::Invoice),
            Schema::CREDITNOTE_NS => Some(Self::CreditNote),
            Schema::DEBITNOTE_NS => Some(Self::DebitNote),
            Schema::CAC_NS => Some(Self::CommonAggregate),
            Schema::CBC_NS => Some(Self::CommonBasic),
            _ => None,
        }
    }

    /// The namespace a declaration binds to. A name that is in scope already is the one it is
    /// there, so that two namespaces are compared by what they are and never by the bytes of their
    /// names: a declaration costs at most one comparison with every binding in scope, for the bytes
    /// the document wrote for it.
    fn declared(uri: &str, in_scope: &[Binding]) -> Self {
        if let Some(known) = Self::of(uri) {
            return known;
        }
        in_scope
            .iter()
            .rev()
            .find(|binding| binding.namespace == uri)
            .map(|binding| binding.namespace.clone())
            .unwrap_or_else(|| Self::Other(Arc::from(uri)))
    }
}

/// Whether two namespaces are one: the kind for a namespace of UBL, the one allocation for any
/// other. Two declarations of one name share that allocation while both are in scope.
fn same_namespace(a: &NamespaceUri, b: &NamespaceUri) -> bool {
    match (a, b) {
        (NamespaceUri::Other(a), NamespaceUri::Other(b)) => Arc::ptr_eq(a, b),
        (a, b) => std::mem::discriminant(a) == std::mem::discriminant(b),
    }
}

impl PartialEq<&'_ str> for NamespaceUri {
    fn eq(&self, other: &&'_ str) -> bool {
        self.as_str() == *other
    }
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

    /// The text of the first child `ns:local` when it holds any; an empty element, or one that holds
    /// whitespace only, reads as absent, as in PHP's parser.
    fn child_text(&self, ns: &str, local: &str) -> Option<&str> {
        let node = self.child(ns, local)?;
        node.has_text_or_empty.then_some(node.text.as_str())
    }

    fn attr(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

const DECLARATION_NOT_FIRST: &str = "an XML declaration must come first in the document";
const UNCLOSED_ELEMENT: &str = "the document ends inside an element";
const CONTENT_OUTSIDE_ROOT: &str = "the document has content outside the root element";
const UNDECLARED_PREFIX: &str = "the document uses a namespace prefix that is not declared";
const NOT_A_NAME: &str = "the document has a name that is not an XML name";
const FORBIDDEN_CHARACTER: &str = "the document holds a character that XML 1.0 does not allow";
const UNKNOWN_ENTITY: &str = "the document holds a reference to an entity that is not defined";
const INVALID_REFERENCE: &str = "the document holds a character reference that is not valid";
const RESERVED_PREFIX: &str = "the document binds a reserved namespace prefix";
const MISSING_CHARGE_INDICATOR: &str =
    "cac:AllowanceCharge has no cbc:ChargeIndicator, which the UBL 2.1 schema requires";

fn parse_bounded_tree(xml: &str, limits: ReaderLimits) -> Result<XmlNode, UblError> {
    // The parser under the reader only tokenizes: the reader keeps the namespace bindings itself,
    // of the values as it reads them, and counts the declarations.
    let mut reader = Tokenizer::from_str(xml);
    let config = reader.config_mut();
    config.check_end_names = true;
    config.check_comments = true;
    config.expand_empty_elements = false;

    let mut stack: Vec<XmlNode> = Vec::new();
    let mut root: Option<XmlNode> = None;
    let mut total_elements: usize = 0;
    let mut total_text_bytes: usize = 0;
    let mut first_event = true;
    // The namespace declarations in scope: those of the open elements. A lookup of a name walks all
    // of them.
    let mut in_scope: usize = 0;
    // The declarations of each open element, to take out of the scope when the element closes.
    let mut open_declarations: Vec<usize> = Vec::new();
    // The prefixes in scope and the namespace each is bound to, the latest last.
    let mut bindings: Vec<Binding> = vec![Binding::prebound()];
    // Text and references that follow each other form one text node, as in PHP's parser.
    let mut pending = String::new();

    macro_rules! flush {
        ($offset:expr) => {
            flush_pending(
                &mut stack,
                &mut pending,
                limits,
                &mut total_text_bytes,
                $offset,
            )?
        };
    }

    loop {
        let event = match reader.read_event() {
            Ok(event) => event,
            Err(error) => return Err(xml_error(&reader, error)),
        };
        // Where an error in this event is reported: the end of it.
        let offset = error_offset(&reader);
        let at_start = first_event;
        first_event = false;

        match event {
            Event::Decl(_) => {
                if !at_start {
                    return Err(parse_error(&reader, DECLARATION_NOT_FIRST));
                }
                check_declaration(xml, offset)?;
            }
            Event::DocType(_) => return Err(UblError::DisallowedDtd),
            // The declarations are counted before any value is read, so that the cap on the ones in
            // scope holds whatever their length.
            Event::Start(e) => {
                flush!(offset);
                check_declarations(&e, in_scope, limits)?;
                let tag = read_tag(&e, &mut bindings, limits, &mut total_text_bytes, offset)?;
                let node = start_node(
                    tag.namespace,
                    &e,
                    tag.attributes,
                    &stack,
                    &mut total_elements,
                    limits,
                    offset,
                )?;
                stack.push(node);
                in_scope = in_scope.saturating_add(tag.declared);
                open_declarations.push(tag.declared);
            }
            // An empty element declares for itself only.
            Event::Empty(e) => {
                flush!(offset);
                check_declarations(&e, in_scope, limits)?;
                let before = bindings.len();
                let tag = read_tag(&e, &mut bindings, limits, &mut total_text_bytes, offset)?;
                bindings.truncate(before);
                let mut node = start_node(
                    tag.namespace,
                    &e,
                    tag.attributes,
                    &stack,
                    &mut total_elements,
                    limits,
                    offset,
                )?;
                node.has_text_or_empty = false;
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else if root.is_none() {
                    root = Some(node);
                } else {
                    return Err(parse_error(&reader, MULTIPLE_ROOTS));
                }
            }
            Event::End(_) => {
                flush!(offset);
                let Some(finished) = stack.pop() else {
                    return Err(parse_error(&reader, CLOSING_TAG_WITHOUT_OPENING));
                };
                let declared = open_declarations.pop().unwrap_or(0);
                in_scope = in_scope.saturating_sub(declared);
                bindings.truncate(bindings.len() - declared);
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(finished);
                } else if root.is_none() {
                    root = Some(finished);
                } else {
                    return Err(parse_error(&reader, MULTIPLE_ROOTS));
                }
            }
            Event::Text(e) => {
                let text = e
                    .xml_content(XmlVersion::Implicit1_0)
                    .map_err(|error| xml_error(&reader, quick_xml::Error::from(error)))?;
                // Only a carriage return written in the document is a line end; one that comes from a
                // reference (`&#13;`) stays, so `&#13;` followed by a line feed reads as `\r\n`.
                let text = normalize_line_ends(&text);
                // `]]>` written in character data ends a CDATA section in XML; a reference may write it.
                if text.contains("]]>") {
                    return Err(parse_error(&reader, CDATA_END));
                }
                hold_text(
                    &mut stack,
                    &mut pending,
                    &text,
                    limits,
                    &mut total_text_bytes,
                    offset,
                )?;
            }
            Event::GeneralRef(e) => {
                if stack.is_empty() {
                    // A reference outside the root element is markup, which is allowed only inside it.
                    return Err(parse_error(&reader, CONTENT_OUTSIDE_ROOT));
                }
                let name = e
                    .xml_content(XmlVersion::Implicit1_0)
                    .map_err(|error| xml_error(&reader, quick_xml::Error::from(error)))?;
                let resolved = resolve_xml_entity(&name, offset)?;
                hold_text(
                    &mut stack,
                    &mut pending,
                    &resolved,
                    limits,
                    &mut total_text_bytes,
                    offset,
                )?;
            }
            Event::CData(e) => {
                if stack.is_empty() {
                    // A CDATA section outside the root element is markup too.
                    return Err(parse_error(&reader, CONTENT_OUTSIDE_ROOT));
                }
                flush!(offset);
                let text = e
                    .xml_content(XmlVersion::Implicit1_0)
                    .map_err(|error| xml_error(&reader, quick_xml::Error::from(error)))?;
                hold_cdata(&mut stack, &text, limits, &mut total_text_bytes, offset)?;
            }
            Event::PI(e) => {
                flush!(offset);
                check_instruction(&e, offset)?;
            }
            Event::Comment(e) => {
                flush!(offset);
                // A comment may hold any character but the ones XML 1.0 forbids everywhere.
                let text = e
                    .decode()
                    .map_err(|error| xml_error(&reader, quick_xml::Error::from(error)))?;
                check_characters(&text, offset)?;
            }
            Event::Eof => break,
        }
    }

    // What is left is whitespace: anything else outside the root was refused already.
    flush!(reader.buffer_position());
    if !stack.is_empty() {
        return Err(parse_error(&reader, UNCLOSED_ELEMENT));
    }

    root.ok_or_else(|| UblError::XmlParse("the document holds no XML element".to_owned()))
}

const MULTIPLE_ROOTS: &str = "the document has more than one root element";
const CLOSING_TAG_WITHOUT_OPENING: &str = "the document has a closing tag without an opening tag";
const CDATA_END: &str = "`]]>` in character data is not well-formed XML";
const MALFORMED_DECLARATION: &str = "malformed XML declaration";
const RESERVED_TARGET: &str = "a processing instruction has the reserved target xml, in another case";
const ATTRIBUTE_WITHOUT_SPACE: &str = "malformed attribute: no whitespace before an attribute";
const LT_IN_ATTRIBUTE: &str = "an attribute value with a < in it";
const RESERVED_PREFIX_IN_USE: &str = "the document uses the namespace prefix xmlns, which is reserved";
const EMPTY_NAMESPACE: &str =
    "the document declares a namespace prefix with an empty namespace name, which XML forbids";
const NOT_A_NAMESPACE_NAME: &str = "the document declares a namespace name that is not a URI";
const ATTRIBUTE_TWICE: &str =
    "the document has two attributes with one name in one namespace, which XML forbids";

const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";
const XMLNS_NAMESPACE: &str = "http://www.w3.org/2000/xmlns/";

/// A parse error with the byte offset of the event it was found in.
fn xml_error_at(reason: &str, offset: u64) -> UblError {
    UblError::XmlParse(format!("{reason} (byte {offset})"))
}

/// Reads the declaration, which is the first thing in the document, as XML writes it:
///
/// ```text
/// <?xml version="1.0" encoding="utf-8" standalone="yes" ?>
/// ```
///
/// in that order, each part with a quoted value after whitespace, and nothing else. Another version
/// or encoding than XML 1.0 in UTF-8 is refused with its own error; a declaration of another shape is
/// malformed.
fn check_declaration(xml: &str, offset: u64) -> Result<(), UblError> {
    let bytes = xml.as_bytes();
    // The declaration ends at the first `?>`, which no value may hold.
    let end = bytes
        .windows(2)
        .position(|pair| pair == b"?>")
        .map_or(bytes.len(), |at| at + 2);
    let raw = xml.get(..end).unwrap_or(xml);
    check_characters(raw, offset)?;
    let malformed = || xml_error_at(MALFORMED_DECLARATION, offset);
    let rest = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let Some(rest) = rest.strip_prefix("<?xml") else {
        return Err(malformed());
    };
    let Some(rest) = rest.strip_suffix("?>") else {
        return Err(malformed());
    };
    // The whitespace after the name, then the parts, each after whitespace.
    let rest = skip_space(rest);
    let Some((version, rest)) = declaration_part(rest, "version") else {
        return Err(malformed());
    };
    let mut encoding: Option<&str> = None;
    let mut rest = rest;
    // A next part follows whitespace; anything else is not of the declaration.
    rest = declaration_next_part(rest).ok_or_else(malformed)?;
    if rest.starts_with("encoding") {
        let Some((value, after)) = declaration_part(rest, "encoding") else {
            return Err(malformed());
        };
        if !is_encoding_name(value) {
            return Err(malformed());
        }
        encoding = Some(value);
        rest = declaration_next_part(after).ok_or_else(malformed)?;
    }
    if rest.starts_with("standalone") {
        let Some((value, after)) = declaration_part(rest, "standalone") else {
            return Err(malformed());
        };
        if value != "yes" && value != "no" {
            return Err(malformed());
        }
        rest = declaration_next_part(after).ok_or_else(malformed)?;
    }
    if !rest.is_empty() {
        return Err(malformed());
    }
    let utf8 = encoding
        .is_none_or(|value| value.eq_ignore_ascii_case("utf-8") || value.eq_ignore_ascii_case("utf8"));
    if !version.eq_ignore_ascii_case("1.0") || !utf8 {
        return Err(UblError::UnsupportedXmlDeclaration(
            "only XML 1.0 in UTF-8 is read".to_owned(),
        ));
    }
    Ok(())
}

/// What is left after the whitespace that a next part of the declaration follows; nothing when
/// something else follows the last part.
fn declaration_next_part(rest: &str) -> Option<&str> {
    if rest.is_empty() {
        return Some(rest);
    }
    rest.starts_with([' ', '\t', '\r', '\n'])
        .then(|| skip_space(rest))
}

fn skip_space(rest: &str) -> &str {
    rest.trim_start_matches([' ', '\t', '\r', '\n'])
}

/// Reads `name`, then `=` and a quoted value, in what is left of the declaration, and gives the
/// value and what follows it.
fn declaration_part<'a>(rest: &'a str, name: &str) -> Option<(&'a str, &'a str)> {
    let rest = skip_space(rest.strip_prefix(name)?);
    let rest = skip_space(rest.strip_prefix('=')?);
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let after_quote = &rest[quote.len_utf8()..];
    let end = after_quote.find(quote)?;
    Some((&after_quote[..end], &after_quote[end + quote.len_utf8()..]))
}

/// Whether a text is an encoding name as the declaration writes it: a letter, then letters, digits,
/// dots, underscores and dashes.
fn is_encoding_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_alphabetic() && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
}

/// Reads a processing instruction: its target is a name without a colon, and it holds no character
/// XML 1.0 forbids.
fn check_instruction(e: &BytesPI<'_>, offset: u64) -> Result<(), UblError> {
    let (Ok(target), Ok(content)) = (std::str::from_utf8(e.target()), std::str::from_utf8(e.content()))
    else {
        return Err(xml_error_at(NOT_A_NAME, offset));
    };
    check_characters(target, offset)?;
    check_characters(content, offset)?;
    // The parser gives the declaration its own event: this instruction is named like it, with
    // anything but whitespace after the name.
    if target == "xml" {
        return Err(xml_error_at(MALFORMED_DECLARATION, offset));
    }
    // The name of the declaration is reserved in every spelling: PHP refuses `<?xmL?>`.
    if target.eq_ignore_ascii_case("xml") {
        return Err(xml_error_at(RESERVED_TARGET, offset));
    }
    // The parser reads the target up to the first whitespace: a name that does not end there, as
    // `pi&amp;` in `<?pi&amp; x?>`, is not a name, which is what the grammar requires after a target.
    if !is_ncname(target) {
        return Err(xml_error_at(NOT_A_NAME, offset));
    }
    Ok(())
}

/// Counts the namespace declarations of an element before its name is looked up among them, and
/// gives the count. They are attributes of the element, so there may be no more of them than an
/// element may have attributes. With `in_scope`, the declarations of the open elements, they may not
/// be more than [`MAX_NAMESPACE_DECLARATIONS`]. Only the names are read here: a value may be long.
fn check_declarations(e: &BytesStart<'_>, in_scope: usize, limits: ReaderLimits) -> Result<usize, UblError> {
    let mut count: usize = 0;
    for attribute in e.attributes().with_checks(false) {
        // One that does not parse is refused when the tag is read.
        let Ok(attribute) = attribute else {
            break;
        };
        let key = attribute.key.as_ref();
        if key == b"xmlns" || key.starts_with(b"xmlns:") {
            count += 1;
            if in_scope.saturating_add(count) > MAX_NAMESPACE_DECLARATIONS {
                return Err(UblError::LimitExceeded {
                    kind: LimitKind::MaxNamespaceDeclarations,
                    limit: MAX_NAMESPACE_DECLARATIONS,
                });
            }
        }
    }
    if count > limits.max_attributes_per_element {
        return Err(UblError::LimitExceeded {
            kind: LimitKind::MaxAttributesPerElement,
            limit: limits.max_attributes_per_element,
        });
    }
    Ok(count)
}

/// The prefix bound and the namespace it is bound to, as the element that declares it says once the
/// references in the value are read.
struct Binding {
    prefix: Arc<str>,
    namespace: NamespaceUri,
}

impl Binding {
    /// The prefix `xml`, which every document may use without declaring it.
    fn prebound() -> Self {
        Self {
            prefix: Arc::from("xml"),
            namespace: NamespaceUri::Other(Arc::from(XML_NAMESPACE)),
        }
    }
}

/// The latest declaration of a prefix that is in scope.
fn lookup<'a>(bindings: &'a [Binding], prefix: &str) -> Option<&'a NamespaceUri> {
    bindings
        .iter()
        .rev()
        .find(|binding| &*binding.prefix == prefix)
        .map(|binding| &binding.namespace)
}

/// Binds a prefix to a namespace name that the element declares. The name is read already: a
/// reference in it gives the same result as the character it writes.
fn declare(bindings: &mut Vec<Binding>, prefix: &str, uri: &str, offset: u64) -> Result<(), UblError> {
    let reserved = prefix == "xmlns"
        || uri == XMLNS_NAMESPACE
        || (prefix == "xml" && uri != XML_NAMESPACE)
        || (!prefix.is_empty() && prefix != "xml" && uri == XML_NAMESPACE);
    if reserved {
        return Err(xml_error_at(RESERVED_PREFIX, offset));
    }
    if !prefix.is_empty() && uri.is_empty() {
        return Err(xml_error_at(EMPTY_NAMESPACE, offset));
    }
    // A namespace name is a URI, as PHP's parser reads it too: a name with a space in it, which a
    // broken document has, would put every element of that namespace in another one.
    if !is_namespace_name(uri) {
        return Err(xml_error_at(NOT_A_NAMESPACE_NAME, offset));
    }
    bindings.push(Binding {
        prefix: Arc::from(prefix),
        namespace: NamespaceUri::declared(uri, bindings),
    });
    Ok(())
}

/// What a start tag says of its element.
struct StartTag {
    namespace: NamespaceUri,
    /// The attributes without a prefix.
    attributes: Vec<(String, String)>,
    /// How many declarations the tag made, which are bound now.
    declared: usize,
}

/// Whether a namespace name is a URI, by the characters PHP's parser takes in one, libxml: every
/// character is one of `!` to `~`, none is `"` `<` `>` `^` `` ` `` `{` `|` `}` `\`, and a `%`
/// begins an escape of two hexadecimal digits. `[` and `]` are read here: libxml reads them in the
/// host of a URL and refuses them elsewhere.
fn is_namespace_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.iter().enumerate().all(|(at, &byte)| match byte {
        b'%' => {
            let escape = bytes.get(at + 1..at + 3).unwrap_or_default();
            escape.len() == 2 && escape.iter().all(u8::is_ascii_hexdigit)
        }
        b'!'..=b'~' => !matches!(
            byte,
            b'"' | b'<' | b'>' | b'^' | b'`' | b'{' | b'|' | b'}' | b'\\'
        ),
        _ => false,
    })
}

/// Reads a tag as XML writes it: every value is read as an attribute value, a declaration binds a
/// prefix, and an attribute with a prefix needs it declared in the tag or around it, wherever the
/// declaration comes in the tag.
fn read_tag(
    e: &BytesStart<'_>,
    bindings: &mut Vec<Binding>,
    limits: ReaderLimits,
    total_text_bytes: &mut usize,
    offset: u64,
) -> Result<StartTag, UblError> {
    check_tag_spacing(e.attributes_raw(), offset)?;
    let raw_name = e.name();
    let name = std::str::from_utf8(raw_name.as_ref()).map_err(|_| xml_error_at(NOT_A_NAME, offset))?;
    if !is_xml_name(name.as_bytes()) {
        return Err(xml_error_at(NOT_A_NAME, offset));
    }
    let (prefix, _) = name.split_once(':').unwrap_or(("", name));
    if prefix == "xmlns" {
        return Err(xml_error_at(RESERVED_PREFIX_IN_USE, offset));
    }

    let mut attributes = Vec::new();
    let mut prefixed: Vec<(String, String)> = Vec::new();
    let mut declared = 0usize;
    let mut count = 0usize;
    for attribute in e.attributes() {
        let attribute = attribute.map_err(|error| xml_error_at_reason(&error.into(), offset))?;
        let key = attribute.key.as_ref();
        if !is_xml_name(key) {
            return Err(xml_error_at(NOT_A_NAME, offset));
        }
        // A namespace declaration is one of the attributes of its element.
        count += 1;
        if count > limits.max_attributes_per_element {
            return Err(UblError::LimitExceeded {
                kind: LimitKind::MaxAttributesPerElement,
                limit: limits.max_attributes_per_element,
            });
        }
        // Markup does not start inside a value, whatever the parser reads after it.
        if attribute.value.as_ref().contains(&b'<') {
            return Err(xml_error_at(LT_IN_ATTRIBUTE, offset));
        }
        // The value as XML reads it: references decoded, a whitespace character written in it a space.
        let value = attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|error| xml_error_at_reason(&error, offset))?;
        check_characters(&value, offset)?;
        *total_text_bytes = total_text_bytes
            .saturating_add(key.len())
            .saturating_add(value.len());
        if *total_text_bytes > limits.max_text_bytes {
            return Err(UblError::LimitExceeded {
                kind: LimitKind::MaxTextBytes,
                limit: limits.max_text_bytes,
            });
        }
        let key = std::str::from_utf8(key).map_err(|_| xml_error_at(NOT_A_NAME, offset))?;
        let (key_prefix, key_local) = key.split_once(':').unwrap_or(("", key));
        match key_prefix {
            // The default namespace.
            "" if key_local == "xmlns" => {
                declare(bindings, "", &value, offset)?;
                declared += 1;
            }
            "xmlns" => {
                declare(bindings, key_local, &value, offset)?;
                declared += 1;
            }
            // An attribute with a prefix is in a namespace. PHP keeps those under a Clark-notation
            // name that no model reads, so they are dropped here; the prefix is resolved when the
            // whole tag is read.
            _ if !key_prefix.is_empty() => {
                prefixed.push((key_prefix.to_owned(), key_local.to_owned()));
            }
            _ => attributes.push((key_local.to_owned(), value.into_owned())),
        }
    }

    // The declarations of an element are in scope over its whole start tag: a declaration may come
    // after an attribute that uses its prefix, as libxml and the namespace recommendation read it.
    // Two attributes may not have one name in one namespace, whatever prefixes write them: PHP's
    // parser refuses that, as the namespace recommendation does. The name is compared first; the
    // namespace then by what it is, never by the bytes of its name, which a document may make long.
    let mut expanded: Vec<(&NamespaceUri, &str)> = Vec::new();
    for (prefix, local) in &prefixed {
        let Some(namespace) = lookup(bindings, prefix) else {
            return Err(xml_error_at(UNDECLARED_PREFIX, offset));
        };
        if expanded
            .iter()
            .any(|(seen, name)| *name == local.as_str() && same_namespace(seen, namespace))
        {
            return Err(xml_error_at(ATTRIBUTE_TWICE, offset));
        }
        expanded.push((namespace, local.as_str()));
    }

    // The declarations of the element are in scope for its own name and its attributes.
    let namespace = match prefix {
        "" => lookup(bindings, "").cloned().unwrap_or(NamespaceUri::None),
        _ => lookup(bindings, prefix)
            .cloned()
            .ok_or_else(|| xml_error_at(UNDECLARED_PREFIX, offset))?,
    };
    Ok(StartTag {
        namespace,
        attributes,
        declared,
    })
}

/// Reads over the text of a tag after the name of its element and refuses what the grammar of XML
/// does not allow: an attribute that does not follow whitespace.
fn check_tag_spacing(raw: &[u8], offset: u64) -> Result<(), UblError> {
    let mut i = 0;
    loop {
        let before_space = i;
        while i < raw.len() && is_blank(raw[i]) {
            i += 1;
        }
        // The end of the tag, with the `/` of an empty element.
        if i >= raw.len() || raw[i] == b'/' {
            return Ok(());
        }
        if i == before_space {
            return Err(xml_error_at(ATTRIBUTE_WITHOUT_SPACE, offset));
        }
        let name = i;
        while i < raw.len() && is_name_byte(raw[i]) {
            i += 1;
        }
        if i == name {
            return Err(xml_error_at(NOT_A_NAME, offset));
        }
        while i < raw.len() && is_blank(raw[i]) {
            i += 1;
        }
        if i >= raw.len() || raw[i] != b'=' {
            return Err(xml_error_at("malformed attribute", offset));
        }
        i += 1;
        while i < raw.len() && is_blank(raw[i]) {
            i += 1;
        }
        let Some(&quote) = raw.get(i) else {
            return Err(xml_error_at("ill-formed XML", offset));
        };
        if quote != b'"' && quote != b'\'' {
            return Err(xml_error_at("malformed attribute", offset));
        }
        i += 1;
        while i < raw.len() && raw[i] != quote {
            i += 1;
        }
        if i >= raw.len() {
            return Err(xml_error_at("ill-formed XML", offset));
        }
        i += 1;
    }
}

/// Whether a byte may be in a name as the parser reads it: a letter, a digit, `_`, `.`, `-`, `:`, or
/// a byte of a character outside ASCII, whose validity [`is_xml_name`] checks.
const fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-' | b':') || byte >= 0x80
}

/// Checks the element and depth limits and builds the node for an opening or self-closing tag.
fn start_node(
    namespace: NamespaceUri,
    e: &BytesStart<'_>,
    attributes: Vec<(String, String)>,
    stack: &[XmlNode],
    total_elements: &mut usize,
    limits: ReaderLimits,
    offset: u64,
) -> Result<XmlNode, UblError> {
    *total_elements = total_elements.saturating_add(1);
    if *total_elements > limits.max_elements {
        return Err(UblError::LimitExceeded {
            kind: LimitKind::MaxElements,
            limit: limits.max_elements,
        });
    }
    if stack.len() >= limits.max_depth {
        return Err(UblError::LimitExceeded {
            kind: LimitKind::MaxDepth,
            limit: limits.max_depth,
        });
    }
    let raw_name = e.name();
    let name = std::str::from_utf8(raw_name.as_ref()).map_err(|_| xml_error_at(NOT_A_NAME, offset))?;
    Ok(XmlNode {
        namespace,
        local_name: name.rsplit_once(':').map_or(name, |(_, local)| local).to_owned(),
        attributes,
        text: String::new(),
        has_text_or_empty: false,
        children: Vec::new(),
    })
}

/// Whether `raw` is an XML name, with or without a one-colon prefix. The characters are those of
/// XML 1.0 Fifth Edition, which libxml reads as well.
fn is_xml_name(raw: &[u8]) -> bool {
    let Ok(name) = std::str::from_utf8(raw) else {
        return false;
    };
    match name.split_once(':') {
        None => is_ncname(name),
        Some((prefix, local)) => is_ncname(prefix) && is_ncname(local),
    }
}

fn is_ncname(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(is_name_start_char) && chars.all(is_name_char)
}
/// Turns a parser error into a message with the reason and the byte offset, without what the document
/// holds there (the parser's own text quotes names and entities).
fn xml_error(reader: &Tokenizer<&[u8]>, error: impl Into<quick_xml::Error>) -> UblError {
    let error = error.into();
    match error_reason(&error) {
        Ok(reason) => xml_error_at(reason, error_offset(reader)),
        Err(error) => error,
    }
}

/// The reason of a parser error: the parser's own text quotes names and entities of the document,
/// so it is never repeated.
fn error_reason(error: &quick_xml::Error) -> Result<&'static str, UblError> {
    use quick_xml::Error;
    Ok(match error {
        Error::Io(_) => "the input could not be read",
        Error::Syntax(_) => "malformed XML",
        Error::IllFormed(_) => "ill-formed XML",
        Error::InvalidAttr(_) => "malformed attribute",
        Error::Encoding(_) => "the input is not UTF-8 text",
        Error::Escape(_) => "malformed entity or character reference",
        Error::Namespace(_) => UNDECLARED_PREFIX,
    })
}

/// The byte offset of an error: where the parser failed when it says so, and otherwise the end of
/// the last event it read, which is the tag that was being checked.
fn error_offset(reader: &Tokenizer<&[u8]>) -> u64 {
    let failed_at = reader.error_position();
    if failed_at == 0 {
        reader.buffer_position()
    } else {
        failed_at
    }
}

/// A parse error with its byte offset.
fn parse_error(reader: &Tokenizer<&[u8]>, reason: &str) -> UblError {
    xml_error_at(reason, error_offset(reader))
}

/// A parser error at the offset of the event it was found in.
fn xml_error_at_reason(error: &quick_xml::Error, offset: u64) -> UblError {
    match error_reason(error) {
        Ok(reason) => xml_error_at(reason, offset),
        Err(error) => error,
    }
}

/// Adds character data or a resolved reference to the text node being collected. Whitespace outside the
/// root element is allowed; anything else there is an error, as in PHP's parser.
fn hold_text(
    stack: &mut [XmlNode],
    pending: &mut String,
    text: &str,
    limits: ReaderLimits,
    total_text_bytes: &mut usize,
    offset: u64,
) -> Result<(), UblError> {
    if stack.is_empty() {
        return if text.bytes().all(is_blank) {
            Ok(())
        } else {
            Err(UblError::XmlParse(format!(
                "{CONTENT_OUTSIDE_ROOT} (byte {offset})"
            )))
        };
    }
    if text.is_empty() {
        return Ok(());
    }
    check_characters(text, offset)?;
    *total_text_bytes = total_text_bytes.saturating_add(text.len());
    if *total_text_bytes > limits.max_text_bytes {
        return Err(UblError::LimitExceeded {
            kind: LimitKind::MaxTextBytes,
            limit: limits.max_text_bytes,
        });
    }
    pending.push_str(text);
    Ok(())
}

/// XML's line-end rule for character data written in the document: "\r\n" and "\r" are one "\n".
fn normalize_line_ends(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains('\r') {
        return std::borrow::Cow::Borrowed(text);
    }
    std::borrow::Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
}

/// Ends the text node being collected: PHP's parser keeps it unless it is whitespace only, and then the
/// element reads as empty.
fn flush_pending(
    stack: &mut [XmlNode],
    pending: &mut String,
    limits: ReaderLimits,
    total_text_bytes: &mut usize,
    offset: u64,
) -> Result<(), UblError> {
    if pending.is_empty() {
        return Ok(());
    }
    if pending.bytes().all(is_blank) || stack.is_empty() {
        *total_text_bytes = total_text_bytes.saturating_sub(pending.len());
        pending.clear();
        return Ok(());
    }
    let Some(current) = stack.last_mut() else {
        pending.clear();
        return Err(UblError::XmlParse(format!(
            "{CONTENT_OUTSIDE_ROOT} (byte {offset})"
        )));
    };
    if current.text.len().saturating_add(pending.len()) > limits.max_text_bytes {
        return Err(UblError::LimitExceeded {
            kind: LimitKind::MaxTextBytes,
            limit: limits.max_text_bytes,
        });
    }
    current.text.push_str(pending);
    current.has_text_or_empty = true;
    pending.clear();
    Ok(())
}

/// Adds a CDATA section; it is its own text node, kept unless it is whitespace only.
fn hold_cdata(
    stack: &mut [XmlNode],
    text: &str,
    limits: ReaderLimits,
    total_text_bytes: &mut usize,
    offset: u64,
) -> Result<(), UblError> {
    if stack.is_empty() {
        return Err(UblError::XmlParse(format!(
            "{CONTENT_OUTSIDE_ROOT} (byte {offset})"
        )));
    }
    if text.is_empty() || text.bytes().all(is_blank) {
        return Ok(());
    }
    check_characters(text, offset)?;
    *total_text_bytes = total_text_bytes.saturating_add(text.len());
    if *total_text_bytes > limits.max_text_bytes {
        return Err(UblError::LimitExceeded {
            kind: LimitKind::MaxTextBytes,
            limit: limits.max_text_bytes,
        });
    }
    if let Some(current) = stack.last_mut() {
        current.text.push_str(text);
        current.has_text_or_empty = true;
    }
    Ok(())
}

const fn is_blank(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r')
}

fn check_characters(text: &str, offset: u64) -> Result<(), UblError> {
    if text
        .chars()
        .any(|ch| matches!(u32::from(ch), 0x00..=0x08 | 0x0B | 0x0C | 0x0E..=0x1F | 0xFFFE | 0xFFFF))
    {
        return Err(UblError::XmlParse(format!(
            "{FORBIDDEN_CHARACTER} (byte {offset})"
        )));
    }
    Ok(())
}

/// Resolves one of the five entities of XML or a character reference. An error names the byte
/// offset and never the reference: a character reference that is not of the form, as `&#+65;` and
/// `&#xZ;` are, is not an entity either.
fn resolve_xml_entity(name: &str, offset: u64) -> Result<String, UblError> {
    let code = match name {
        "amp" => return Ok("&".to_owned()),
        "lt" => return Ok("<".to_owned()),
        "gt" => return Ok(">".to_owned()),
        "quot" => return Ok("\"".to_owned()),
        "apos" => return Ok("'".to_owned()),
        // A decimal reference holds digits only, as `&#65;`: a sign, as in `&#+65;`, is not of the form.
        _ => {
            let Some(digits) = name.strip_prefix('#') else {
                return Err(UblError::XmlParse(format!("{UNKNOWN_ENTITY} (byte {offset})")));
            };
            let invalid = || UblError::XmlParse(format!("{INVALID_REFERENCE} (byte {offset})"));
            match digits.strip_prefix('x') {
                Some(hex) if !hex.is_empty() && hex.bytes().all(|byte| byte.is_ascii_hexdigit()) => {
                    u32::from_str_radix(hex, 16).map_err(|_| invalid())?
                }
                None if !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()) => {
                    digits.parse::<u32>().map_err(|_| invalid())?
                }
                _ => return Err(invalid()),
            }
        }
    };
    let invalid = || UblError::XmlParse(format!("{INVALID_REFERENCE} (byte {offset})"));
    // XML 1.0 has no character of these values: a reference may not write one.
    if matches!(code, 0x0B | 0x0C) || (0x0E..=0x1F).contains(&code) {
        return Err(invalid());
    }
    char::from_u32(code).map(|ch| ch.to_string()).ok_or_else(invalid)
}

/// Reads `cbc:$tag` of `node` as a date. An error names the element and never quotes its text.
fn date_field(node: &XmlNode, tag: &'static str) -> Result<Option<UblDate>, UblError> {
    node.child_text(Schema::CBC_NS, tag)
        .map(|text| UblDate::parse(text).map_err(|_| UblError::XmlParse(format!("cbc:{tag} is not a date"))))
        .transpose()
}

/// Reads `cbc:$tag` of `node` as a time of day. An error names the element and never quotes its text.
fn time_field(node: &XmlNode, tag: &'static str) -> Result<Option<UblTime>, UblError> {
    node.child_text(Schema::CBC_NS, tag)
        .map(|text| UblTime::parse(text).map_err(|_| UblError::XmlParse(format!("cbc:{tag} is not a time"))))
        .transpose()
}

/// Reads `cbc:$tag` of `node` as an exact decimal. Text that is not a decimal number is an error where
/// PHP's `floatval` reads the start of it or zero; an error names the element only.
fn number_field(node: &XmlNode, tag: &'static str) -> Result<Option<Decimal>, UblError> {
    node.child_text(Schema::CBC_NS, tag)
        .map(|text| number_value(text, tag))
        .transpose()
}

fn number_value(text: &str, tag: &str) -> Result<Decimal, UblError> {
    Decimal::parse(text).map_err(|_| UblError::XmlParse(format!("cbc:{tag} is not a decimal number")))
}

/// Reads `cbc:$tag` of `node` as a whole number. Other text is an error where PHP's `(int)` reads a
/// prefix or zero; an error names the element only.
fn integer_field(node: &XmlNode, tag: &'static str) -> Result<Option<i32>, UblError> {
    node.child_text(Schema::CBC_NS, tag)
        .map(|text| {
            text.trim_matches(is_xml_space)
                .parse::<i32>()
                .map_err(|_| UblError::XmlParse(format!("cbc:{tag} is not a whole number")))
        })
        .transpose()
}

/// Reads `cbc:$tag` of `node` as a boolean of XML Schema: `true`, `false`, `1` or `0`, with
/// whitespace around it. Other text is an error that names the element, and an empty element reads as
/// absent, where PHP takes any other non-empty text as `true`.
fn bool_field(node: &XmlNode, tag: &'static str) -> Result<Option<bool>, UblError> {
    node.child_text(Schema::CBC_NS, tag)
        .map(|text| match text.trim_matches(is_xml_space) {
            "true" | "1" => Ok(true),
            "false" | "0" => Ok(false),
            _ => Err(UblError::XmlParse(format!("cbc:{tag} is not true or false"))),
        })
        .transpose()
}

fn parse_invoice(node: &XmlNode) -> Result<Invoice, UblError> {
    let mut inv = Invoice::new();
    inv.ubl_version_id = node.child_text(Schema::CBC_NS, "UBLVersionID").map(str::to_owned);
    inv.customization_id = node
        .child_text(Schema::CBC_NS, "CustomizationID")
        .map(str::to_owned);
    inv.profile_id = node.child_text(Schema::CBC_NS, "ProfileID").map(str::to_owned);
    inv.id = node.child_text(Schema::CBC_NS, "ID").map(str::to_owned);
    inv.copy_indicator = bool_field(node, "CopyIndicator")?;
    inv.issue_date = date_field(node, "IssueDate")?;
    inv.issue_time = time_field(node, "IssueTime")?;
    inv.due_date = date_field(node, "DueDate")?;
    inv.document_currency_code = node
        .child_text(Schema::CBC_NS, "DocumentCurrencyCode")
        .map(str::to_owned);
    inv.tax_currency_code = node
        .child_text(Schema::CBC_NS, "TaxCurrencyCode")
        .map(str::to_owned);
    inv.invoice_type_code = integer_field(node, "InvoiceTypeCode")?;
    inv.note = node.child_text(Schema::CBC_NS, "Note").map(str::to_owned);
    inv.tax_point_date = date_field(node, "TaxPointDate")?;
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

    if let Some(el) = tax_total_of(node) {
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

/// The tax total of a document. A document in a tax currency has two `cac:TaxTotal`, one in the
/// document currency and one in the tax currency, and nothing in UBL says which comes first. When the
/// document names its currency and a total's amount is in it, the first of those is the one, the first
/// total included; otherwise the first total.
fn tax_total_of(node: &XmlNode) -> Option<&XmlNode> {
    let totals = || node.children_named(Schema::CAC_NS, "TaxTotal");
    let in_document_currency = node
        .child_text(Schema::CBC_NS, "DocumentCurrencyCode")
        .and_then(|currency| {
            totals().find(|total| {
                total
                    .child(Schema::CBC_NS, "TaxAmount")
                    .and_then(|amount| amount.attr("currencyID"))
                    == Some(currency)
            })
        });
    in_document_currency.or_else(|| totals().next())
}

fn parse_credit_note(node: &XmlNode) -> Result<CreditNote, UblError> {
    let mut inner = parse_invoice(node)?;
    if let Some(code) = integer_field(node, "CreditNoteTypeCode")? {
        inner.invoice_type_code = Some(code);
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
    let actual_delivery_date = date_field(node, "ActualDeliveryDate")?;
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
    let payment_due_date = date_field(node, "PaymentDueDate")?;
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
        // The schema's name for the account of a mandate, and the one PHP writes and reads.
        payee_financial_account: node
            .child(Schema::CAC_NS, "PayerFinancialAccount")
            .or_else(|| node.child(Schema::CAC_NS, "PayeeFinancialAccount"))
            .map(parse_payee_financial_account),
    }
}

fn parse_payment_terms(node: &XmlNode) -> Result<PaymentTerms, UblError> {
    let settlement_discount_percent = number_field(node, "SettlementDiscountPercent")?;
    let amount = number_field(node, "Amount")?;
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
    let start_date = date_field(node, "StartDate")?;
    let end_date = date_field(node, "EndDate")?;
    Ok(SettlementPeriod { start_date, end_date })
}

fn parse_invoice_period(node: &XmlNode) -> Result<InvoicePeriod, UblError> {
    let start_date = date_field(node, "StartDate")?;
    let end_date = date_field(node, "EndDate")?;
    let description_code = integer_field(node, "DescriptionCode")?;
    Ok(InvoicePeriod {
        start_date,
        end_date,
        description_code,
    })
}

fn parse_order_reference(node: &XmlNode) -> Result<OrderReference, UblError> {
    let issue_date = date_field(node, "IssueDate")?;
    Ok(OrderReference {
        id: node.child_text(Schema::CBC_NS, "ID").map(str::to_owned),
        sales_order_id: node.child_text(Schema::CBC_NS, "SalesOrderID").map(str::to_owned),
        issue_date,
    })
}

fn parse_billing_reference(node: &XmlNode) -> Result<BillingReference, UblError> {
    let idr = match node.child(Schema::CAC_NS, "InvoiceDocumentReference") {
        Some(el) => {
            let issue_date = date_field(el, "IssueDate")?;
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
    // `1` is a charge too, where PHP reads only the text `true` as one; and the schema requires the
    // element, so a missing one is an error rather than a discount.
    let charge_indicator = bool_field(node, "ChargeIndicator")?
        .ok_or_else(|| UblError::XmlParse(MISSING_CHARGE_INDICATOR.to_owned()))?;
    let allowance_charge_reason_code = node
        .child_text(Schema::CBC_NS, "AllowanceChargeReasonCode")
        .map(ReasonCode::parse);
    let multiplier_factor_numeric = number_field(node, "MultiplierFactorNumeric")?;
    let base_amount = number_field(node, "BaseAmount")?;
    let amount = number_field(node, "Amount")?;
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
    let percent = number_field(node, "Percent")?;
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
    let percent = number_field(node, "Percent")?;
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
    let tax_amount = number_field(node, "TaxAmount")?;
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
    let taxable_amount = number_field(node, "TaxableAmount")?;
    let tax_amount = number_field(node, "TaxAmount")?;
    let percent = number_field(node, "Percent")?;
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
    let opt_decimal = |tag: &'static str| number_field(node, tag);
    Ok(LegalMonetaryTotal {
        line_extension_amount: opt_decimal("LineExtensionAmount")?,
        tax_exclusive_amount: opt_decimal("TaxExclusiveAmount")?,
        tax_inclusive_amount: opt_decimal("TaxInclusiveAmount")?,
        allowance_total_amount: opt_decimal("AllowanceTotalAmount")?,
        charge_total_amount: opt_decimal("ChargeTotalAmount")?,
        prepaid_amount: opt_decimal("PrepaidAmount")?,
        payable_rounding_amount: opt_decimal("PayableRoundingAmount")?,
        payable_amount: opt_decimal("PayableAmount")?,
    })
}

fn parse_line(node: &XmlNode, qty_tag: &str) -> Result<InvoiceLine, UblError> {
    let qty_el = node.child(Schema::CBC_NS, qty_tag);
    let invoiced_quantity = match qty_el.filter(|n| n.has_text_or_empty) {
        Some(el) => Some(number_value(&el.text, qty_tag)?),
        None => None,
    };
    // PHP reads the unit from a `cbc:UnitCode` child of the quantity, where UBL 2.1 has the attributes.
    let unit_code = qty_el
        .and_then(|el| {
            el.attr("unitCode")
                .or_else(|| el.child_text(Schema::CBC_NS, "UnitCode"))
        })
        .map(str::to_owned);
    let unit_code_list_id = qty_el
        .and_then(|el| {
            el.attr("unitCodeListID")
                .or_else(|| el.child_text(Schema::CBC_NS, "UnitCodeListID"))
        })
        .map(str::to_owned);
    let line_extension_amount = number_field(node, "LineExtensionAmount")?;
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
    let price_amount = number_field(node, "PriceAmount")?;
    let base_el = node.child(Schema::CBC_NS, "BaseQuantity");
    let base_quantity = match base_el.filter(|n| n.has_text_or_empty) {
        Some(el) => Some(number_value(&el.text, "BaseQuantity")?),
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

#[cfg(test)]
mod tests {
    use super::{NamespaceUri, XmlNode, parse_bounded_tree, same_namespace};
    use crate::{LimitKind, Reader, ReaderLimits, UblError};

    impl XmlNode {
        /// The children of the element.
        pub(super) fn test_children(&self) -> &[XmlNode] {
            &self.children
        }

        /// Whether two elements are in one namespace, by what it is and not by the bytes of its
        /// name.
        pub(super) fn in_one_namespace(&self, other: &XmlNode) -> bool {
            same_namespace(&self.namespace, &other.namespace)
        }

        /// Whether the element is in a UBL namespace, which no element holds a copy of.
        pub(super) fn in_ubl_namespace(&self) -> bool {
            matches!(
                self.namespace,
                NamespaceUri::None
                    | NamespaceUri::Invoice
                    | NamespaceUri::CreditNote
                    | NamespaceUri::DebitNote
                    | NamespaceUri::CommonAggregate
                    | NamespaceUri::CommonBasic
            )
        }
    }

    const HEAD: &str = concat!(
        r#"<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2""#,
        r#" xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2""#,
        r#" xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2""#,
    );

    /// No element owns a copy of the namespace name of its declaration: elements in one namespace of
    /// a megabyte share one allocation, the namespaces of UBL are a kind, and a declaration of a name
    /// that is in scope already is that namespace and not another allocation of the same bytes. Only
    /// another name is another namespace.
    #[test]
    fn elements_share_the_namespace_of_their_declaration() {
        let long = format!("urn:x:{}", "a".repeat(1_000_000));
        let xml = format!(
            "{HEAD} xmlns:p=\"{long}\">{}<p:a xmlns:p=\"{long}\"/><p:b xmlns:q=\"{long}\" q:a=\"1\"/>\
             <cbc:Note/><p:c xmlns:p=\"urn:other\"/></Invoice>",
            "<p:a/>".repeat(2_000)
        );
        let root = parse_bounded_tree(&xml, ReaderLimits::new()).expect("the document is read");
        assert!(
            root.in_ubl_namespace(),
            "the root is in the UBL invoice namespace"
        );
        let children = root.test_children();
        assert_eq!(children.len(), 2_004);
        assert!(children[0].in_one_namespace(&children[1_999]));
        assert!(
            !children[0].in_ubl_namespace(),
            "not a namespace of UBL: the shared allocation"
        );
        // The same name declared again, on another element and under another prefix: one namespace.
        assert!(children[0].in_one_namespace(&children[2_000]));
        assert!(children[0].in_one_namespace(&children[2_001]));
        assert!(children[2_002].in_ubl_namespace());
        // Another name is another namespace.
        assert!(!children[0].in_one_namespace(&children[2_003]));
    }

    /// The name and the value of a namespace declaration are text of the document, and count towards
    /// the limit on text like every other attribute.
    #[test]
    fn a_namespace_declaration_counts_towards_the_text_limit() {
        let xml = format!("{HEAD} xmlns:p=\"{}\"/>", "a".repeat(2_000));
        let error = Reader::with_limits(ReaderLimits::new().with_max_text_bytes(1_024))
            .parse(&xml)
            .expect_err("the declaration is more text than the limit allows");
        assert!(
            matches!(
                error,
                UblError::LimitExceeded {
                    kind: LimitKind::MaxTextBytes,
                    limit: 1_024
                }
            ),
            "got {error:?}"
        );
    }
}
