//! Injectable UBL invoice service bound in the Laravel container.

use laravel_rust_ubl_invoice_core::{
    CreditNote, DebitNote, Generator, Invoice, Reader, UblDocument, UblError,
};

use crate::UblInvoiceConfig;

/// Application service combining configured UBL XML generation and safe bounded parsing.
///
/// Bound as a singleton by [`crate::UblInvoiceServiceProvider`].
#[derive(Clone, Debug)]
pub struct UblInvoiceService {
    config: UblInvoiceConfig,
    generator: Generator,
    reader: Reader,
}

impl UblInvoiceService {
    /// Creates a new service from [`UblInvoiceConfig`].
    #[must_use]
    pub fn new(config: UblInvoiceConfig) -> Self {
        let generator = Generator::with_config(config.to_generator_config());
        let reader = Reader::with_limits(config.to_reader_limits());
        Self {
            config,
            generator,
            reader,
        }
    }

    /// Returns the active [`UblInvoiceConfig`].
    #[must_use]
    pub fn config(&self) -> &UblInvoiceConfig {
        &self.config
    }

    /// Returns the configured [`Generator`].
    #[must_use]
    pub const fn generator(&self) -> Generator {
        self.generator
    }

    /// Returns the configured [`Reader`].
    #[must_use]
    pub const fn reader(&self) -> Reader {
        self.reader
    }

    /// Generates UBL 2.1 XML for an [`Invoice`] using `config.default_currency`.
    pub fn invoice(&self, invoice: &Invoice) -> Result<String, UblError> {
        self.generator
            .generate_invoice(invoice, &self.config.default_currency)
    }

    /// Generates UBL 2.1 XML for an [`Invoice`] using an explicit currency code.
    pub fn invoice_with_currency(&self, invoice: &Invoice, currency_id: &str) -> Result<String, UblError> {
        self.generator.generate_invoice(invoice, currency_id)
    }

    /// Generates UBL 2.1 XML for a [`CreditNote`] using `config.default_currency`.
    pub fn credit_note(&self, credit_note: &CreditNote) -> Result<String, UblError> {
        self.generator
            .generate_credit_note(credit_note, &self.config.default_currency)
    }

    /// Generates UBL 2.1 XML for a [`CreditNote`] using an explicit currency code.
    pub fn credit_note_with_currency(
        &self,
        credit_note: &CreditNote,
        currency_id: &str,
    ) -> Result<String, UblError> {
        self.generator.generate_credit_note(credit_note, currency_id)
    }

    /// Generates UBL 2.1 XML for a [`DebitNote`] using `config.default_currency`.
    pub fn debit_note(&self, debit_note: &DebitNote) -> Result<String, UblError> {
        self.generator
            .generate_debit_note(debit_note, &self.config.default_currency)
    }

    /// Generates UBL 2.1 XML for a [`DebitNote`] using an explicit currency code.
    pub fn debit_note_with_currency(
        &self,
        debit_note: &DebitNote,
        currency_id: &str,
    ) -> Result<String, UblError> {
        self.generator.generate_debit_note(debit_note, currency_id)
    }

    /// Parses any supported UBL document (`Invoice`, `CreditNote`, or `DebitNote`).
    pub fn parse(&self, xml: &str) -> Result<UblDocument, UblError> {
        self.reader.parse(xml)
    }

    /// Parses any supported UBL document from raw UTF-8 bytes.
    pub fn parse_bytes(&self, xml: &[u8]) -> Result<UblDocument, UblError> {
        self.reader.parse_bytes(xml)
    }

    /// Parses an [`Invoice`] document.
    pub fn parse_invoice(&self, xml: &str) -> Result<Invoice, UblError> {
        self.reader.parse_invoice(xml)
    }

    /// Parses a [`CreditNote`] document.
    pub fn parse_credit_note(&self, xml: &str) -> Result<CreditNote, UblError> {
        self.reader.parse_credit_note(xml)
    }

    /// Parses a [`DebitNote`] document.
    pub fn parse_debit_note(&self, xml: &str) -> Result<DebitNote, UblError> {
        self.reader.parse_debit_note(xml)
    }
}
