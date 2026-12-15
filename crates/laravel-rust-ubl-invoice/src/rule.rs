//! Laravel validation rule for untrusted UBL 2.1 XML payloads.

use laravel::validation::{Field, Rule, RuleError, ValidationRule};
use laravel_rust_ubl_invoice_core::{Reader, ReaderLimits, UblDocument};

/// Default Laravel validation message for [`UblXmlRule`].
pub const DEFAULT_VALIDATION_MESSAGE: &str = "The :attribute must be a valid UBL 2.1 XML document.";

/// Expected UBL root document kind for [`UblXmlRule`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum UblDocumentKind {
    /// Accept any supported UBL document (`Invoice`, `CreditNote`, or `DebitNote`).
    #[default]
    Any,
    /// Require an OASIS UBL 2.1 `Invoice`.
    Invoice,
    /// Require an OASIS UBL 2.1 `CreditNote`.
    CreditNote,
    /// Require an OASIS UBL 2.1 `DebitNote`.
    DebitNote,
}

/// Laravel validation rule verifying that a string field contains a well-formed, bounded UBL 2.1
/// XML document with no DTDs or disallowed entities.
///
/// Blank or null values are treated as absent by Laravel (combine with `required` when mandatory).
///
/// ```
/// use laravel_rust_ubl_invoice::{UblDocumentKind, UblXmlRule};
///
/// let _rule = UblXmlRule::new().kind(UblDocumentKind::Invoice);
/// ```
#[derive(Clone, Debug)]
pub struct UblXmlRule {
    kind: UblDocumentKind,
    limits: ReaderLimits,
    message: String,
}

impl Default for UblXmlRule {
    fn default() -> Self {
        Self::new()
    }
}

impl UblXmlRule {
    /// Creates a [`UblXmlRule`] accepting any supported UBL document with default [`ReaderLimits`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: UblDocumentKind::Any,
            limits: ReaderLimits::new(),
            message: DEFAULT_VALIDATION_MESSAGE.to_owned(),
        }
    }

    /// Restricts accepted XML to a specific [`UblDocumentKind`].
    #[must_use]
    pub const fn kind(mut self, kind: UblDocumentKind) -> Self {
        self.kind = kind;
        self
    }

    /// Sets custom [`ReaderLimits`] for validation.
    #[must_use]
    pub const fn limits(mut self, limits: ReaderLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Overrides the validation error message template (`:attribute` is expanded by Laravel).
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }

    fn accepts(&self, xml: &str) -> bool {
        let reader = Reader::with_limits(self.limits);
        match reader.parse(xml) {
            Ok(doc) => match self.kind {
                UblDocumentKind::Any => true,
                UblDocumentKind::Invoice => matches!(doc, UblDocument::Invoice(_)),
                UblDocumentKind::CreditNote => matches!(doc, UblDocument::CreditNote(_)),
                UblDocumentKind::DebitNote => matches!(doc, UblDocument::DebitNote(_)),
            },
            Err(_) => false,
        }
    }
}

impl ValidationRule for UblXmlRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        if field.value.is_none_or(|value| {
            value.is_null()
                || value
                    .as_str()
                    .is_some_and(|text| text.is_empty() || self.accepts(text))
        }) {
            Ok(())
        } else {
            Err(field.reject(self.message.as_str()))
        }
    }
}

impl From<UblXmlRule> for Rule {
    fn from(rule: UblXmlRule) -> Self {
        Self::custom(rule)
    }
}
