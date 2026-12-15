//! Laravel configuration section for UBL invoice generation and parsing.

use laravel_rust_ubl_invoice_core::{
    DEFAULT_MAX_ATTACHMENT_BYTES, DEFAULT_MAX_ATTRIBUTES_PER_ELEMENT, DEFAULT_MAX_DEPTH,
    DEFAULT_MAX_ELEMENTS, DEFAULT_MAX_TEXT_BYTES, DEFAULT_MAX_XML_BYTES, GeneratorConfig, ReaderLimits,
};

/// Default currency code (`"EUR"`).
pub const DEFAULT_CURRENCY: &str = "EUR";

/// Laravel configuration section for `laravel-rust-ubl-invoice` (`UBL_INVOICE_*`).
///
/// Defaults `allow_file_attachments` to `false` in web applications so models populated from user
/// input cannot accidentally read local files during XML generation. Use
/// [`laravel_rust_ubl_invoice_core::Attachment::from_bytes`] or explicitly enable
/// `allow_file_attachments` when reading from allowlisted paths.
///
/// ```
/// use laravel_rust_ubl_invoice::UblInvoiceConfig;
///
/// let cfg = UblInvoiceConfig::default();
/// assert_eq!(cfg.default_currency, "EUR");
/// assert!(!cfg.allow_file_attachments);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UblInvoiceConfig {
    /// Default ISO 4217 currency code passed to the UBL generator (`"EUR"`).
    pub default_currency: String,
    /// Maximum XML input bytes accepted by the reader (default 10 MiB).
    pub max_xml_bytes: usize,
    /// Maximum XML element nesting depth (default `64`).
    pub max_depth: usize,
    /// Maximum XML element count (default `100_000`).
    pub max_elements: usize,
    /// Maximum attributes on a single XML element (default `64`).
    pub max_attributes_per_element: usize,
    /// Maximum cumulative text and CDATA bytes retained while parsing (default 10 MiB).
    pub max_text_bytes: usize,
    /// Whether `Attachment::with_file_path` may read from the local filesystem (default `false`).
    pub allow_file_attachments: bool,
    /// Maximum file size when `allow_file_attachments` is enabled (default 10 MiB).
    pub max_attachment_bytes: usize,
}

impl Default for UblInvoiceConfig {
    fn default() -> Self {
        Self {
            default_currency: DEFAULT_CURRENCY.to_owned(),
            max_xml_bytes: DEFAULT_MAX_XML_BYTES,
            max_depth: DEFAULT_MAX_DEPTH,
            max_elements: DEFAULT_MAX_ELEMENTS,
            max_attributes_per_element: DEFAULT_MAX_ATTRIBUTES_PER_ELEMENT,
            max_text_bytes: DEFAULT_MAX_TEXT_BYTES,
            allow_file_attachments: false,
            max_attachment_bytes: DEFAULT_MAX_ATTACHMENT_BYTES,
        }
    }
}

impl UblInvoiceConfig {
    /// Builds [`ReaderLimits`] from this configuration section.
    #[must_use]
    pub const fn to_reader_limits(&self) -> ReaderLimits {
        ReaderLimits::new()
            .with_max_xml_bytes(self.max_xml_bytes)
            .with_max_depth(self.max_depth)
            .with_max_elements(self.max_elements)
            .with_max_attributes_per_element(self.max_attributes_per_element)
            .with_max_text_bytes(self.max_text_bytes)
    }

    /// Builds [`GeneratorConfig`] from this configuration section.
    #[must_use]
    pub const fn to_generator_config(&self) -> GeneratorConfig {
        GeneratorConfig::new()
            .with_allow_file_attachments(self.allow_file_attachments)
            .with_max_attachment_bytes(self.max_attachment_bytes)
    }
}
