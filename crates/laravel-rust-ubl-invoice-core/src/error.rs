//! Typed errors for UBL XML generation, validation, and parsing.

use std::fmt;

/// The resource limit category that was exceeded while reading or writing UBL XML.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LimitKind {
    /// Raw XML input exceeded `ReaderLimits::max_xml_bytes`.
    MaxXmlBytes,
    /// XML element nesting depth exceeded `ReaderLimits::max_depth`.
    MaxDepth,
    /// Total XML element count exceeded `ReaderLimits::max_elements`.
    MaxElements,
    /// Attributes on a single XML element exceeded `ReaderLimits::max_attributes_per_element`.
    MaxAttributesPerElement,
    /// Text or CDATA payload exceeded `ReaderLimits::max_text_bytes`.
    MaxTextBytes,
    /// File-based attachment exceeded `GeneratorConfig::max_attachment_bytes`.
    MaxAttachmentBytes,
    /// Namespace declarations in the document exceeded [`crate::MAX_NAMESPACE_DECLARATIONS`].
    MaxNamespaceDeclarations,
}

impl fmt::Display for LimitKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MaxXmlBytes => f.write_str("maximum XML byte size"),
            Self::MaxDepth => f.write_str("maximum XML element nesting depth"),
            Self::MaxElements => f.write_str("maximum XML element count"),
            Self::MaxAttributesPerElement => f.write_str("maximum attributes per element"),
            Self::MaxTextBytes => f.write_str("maximum XML text size"),
            Self::MaxAttachmentBytes => f.write_str("maximum attachment file size"),
            Self::MaxNamespaceDeclarations => f.write_str("maximum namespace declarations"),
        }
    }
}

/// Errors produced when building, validating, or reading UBL documents.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum UblError {
    /// A required model field is missing or invalid during validation.
    #[error("{0}")]
    Validation(String),

    /// A float given to `Decimal::from_f64` is `NaN` or infinite, where PHP writes `NAN` or `INF`.
    #[error("non-finite numeric value cannot be written to UBL XML")]
    InvalidNumber,
    /// Text is not a decimal number. The error does not repeat the text.
    #[error("not a decimal number: an optional sign, digits, and an optional point with more digits")]
    InvalidDecimal,

    /// A date or time string could not be parsed. The text names the expected form; it never quotes
    /// the value that was read.
    #[error("invalid date or time value: {0}")]
    InvalidDateTime(String),

    /// A value to be written contains a character that XML 1.0 does not allow (a control character
    /// other than tab, line feed and carriage return, or U+FFFE or U+FFFF). PHP writes it unescaped.
    #[error("{element} contains a character XML 1.0 does not allow (U+{code:04X})")]
    InvalidXmlCharacter {
        /// The element that was being written.
        element: String,
        /// The character's code point.
        code: u32,
    },

    /// An attribute name to be written is not an XML name without a prefix. PHP throws a `ValueError`.
    #[error("{element} has an attribute name that is not an XML name without a prefix")]
    InvalidAttributeName {
        /// The element that was being written.
        element: String,
    },

    /// Two attributes with the same name are written on one element.
    #[error("{element} has two attributes with the same name")]
    DuplicateAttribute {
        /// The element that was being written.
        element: String,
    },

    /// An attribute is written that the UBL 2.1 schema does not declare on the element. PHP writes it.
    #[error("{element} has no attribute {attribute} in UBL 2.1")]
    UndeclaredAttribute {
        /// The element that was being written.
        element: String,
        /// The attribute.
        attribute: String,
    },

    /// The XML input contains a `<!DOCTYPE ...>` declaration or DTD, which is forbidden.
    #[error("XML DOCTYPE and DTD declarations are disallowed")]
    DisallowedDtd,

    /// A configured safety limit was exceeded.
    #[error("safety limit exceeded: {kind} (limit {limit})")]
    LimitExceeded {
        /// Which limit was hit.
        kind: LimitKind,
        /// The configured maximum value.
        limit: usize,
    },

    /// Malformed XML or unexpected structure while parsing. The text says what is wrong and where (a
    /// byte offset); it never quotes what the document holds.
    #[error("XML parse error: {0}")]
    XmlParse(String),

    /// The XML root element is not a supported UBL document (`Invoice`, `CreditNote`, or `DebitNote`).
    /// The error does not name the element the document has, so a log never repeats its text.
    #[error("unsupported UBL root element: {0}")]
    UnsupportedDocument(String),

    /// Expected one UBL document kind (for example `Invoice`) but parsed another.
    #[error("expected UBL {expected}, got {actual}")]
    UnexpectedDocumentKind {
        /// The expected root document kind.
        expected: &'static str,
        /// The actual parsed root document kind.
        actual: &'static str,
    },

    /// File-path attachments are disabled by `GeneratorConfig::allow_file_attachments`.
    #[error(
        "file-path attachments are disabled; use Attachment::from_bytes or enable allow_file_attachments"
    )]
    FileAttachmentsDisabled,

    /// The document is not UTF-8 XML 1.0: it declares another XML version or encoding. PHP reads
    /// ISO-8859-1 documents by converting them.
    #[error("unsupported XML version or encoding: {0}")]
    UnsupportedXmlDeclaration(String),

    /// An attachment file could not be read or does not exist.
    #[error("attachment I/O error: {0}")]
    AttachmentIo(String),

    /// A base64 payload could not be decoded.
    #[error("invalid base64 data: {0}")]
    InvalidBase64(String),
}
