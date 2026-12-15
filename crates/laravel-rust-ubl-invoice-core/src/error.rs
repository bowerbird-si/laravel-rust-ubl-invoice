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

    /// A numeric value is non-finite (`NaN` or infinite) and cannot be written to UBL XML.
    #[error("non-finite numeric value cannot be serialized to UBL XML")]
    InvalidNumber,

    /// A date or time string could not be parsed.
    #[error("invalid date or time value: {0}")]
    InvalidDateTime(String),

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

    /// Malformed XML or unexpected structure while parsing.
    #[error("XML parse error: {0}")]
    XmlParse(String),

    /// The XML root element is not a supported UBL document (`Invoice`, `CreditNote`, or `DebitNote`).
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

    /// An attachment file could not be read or does not exist.
    #[error("attachment I/O error: {0}")]
    AttachmentIo(String),

    /// A base64 payload could not be decoded.
    #[error("invalid base64 data: {0}")]
    InvalidBase64(String),
}
