//! Rust port of [`num-num/ubl-invoice`](https://github.com/num-num/ubl-invoice) v2.4.1:
//! framework-free builder and safe reader for OASIS UBL 2.1, EN 16931, and Peppol BIS Billing 3.0
//! invoices, credit notes, and debit notes.
//!
//! Community package, not affiliated with Laravel.
//!
//! ```
//! use laravel_rust_ubl_invoice_core::{
//!     AccountingParty, Generator, Invoice, InvoiceLine, Item, LegalMonetaryTotal, Party, Price,
//!     Reader, UblDate,
//! };
//!
//! let invoice = Invoice::new()
//!     .with_id("INV-2026-0001")
//!     .with_issue_date(UblDate::from_ymd(2026, 1, 15)?)
//!     .with_accounting_supplier_party(
//!         AccountingParty::new().with_party(Party::new().with_name("Acme Example BV")),
//!     )
//!     .with_accounting_customer_party(
//!         AccountingParty::new().with_party(Party::new().with_name("Beta Example NV")),
//!     )
//!     .with_legal_monetary_total(LegalMonetaryTotal::new().with_payable_amount(121))
//!     .with_invoice_lines(vec![
//!         InvoiceLine::new()
//!             .with_id("1")
//!             .with_invoiced_quantity(1)
//!             .with_line_extension_amount(100)
//!             .with_item(Item::new().with_name("Consulting"))
//!             .with_price(Price::new().with_price_amount(100)),
//!     ]);
//!
//! let xml = Generator::invoice(&invoice, "EUR")?;
//! let parsed = Reader::new().parse_invoice(&xml)?;
//! assert_eq!(parsed.id(), Some("INV-2026-0001"));
//! # Ok::<(), laravel_rust_ubl_invoice_core::UblError>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod base64;
pub mod codelists;
mod datetime;
mod decimal;
mod error;
mod generator;
pub mod model;
mod number;
mod reader;
mod schema;
mod xml_writer;

pub use codelists::{EASCode, ICDCode, InvoiceTypeCode, UNCL4461, UNCL5305, UnitCode, VatExemptionCode};
pub use datetime::{UblDate, UblTime};
pub use decimal::Decimal;
pub use error::{LimitKind, UblError};
pub use generator::{DEFAULT_MAX_ATTACHMENT_BYTES, Generator, GeneratorConfig};
pub use model::{
    AccountingParty, AdditionalDocumentReference, AdditionalItemProperty, Address, AddressLine,
    AllowanceCharge, Attachment, BillingReference, ClassifiedTaxCategory, CommodityClassification, Contact,
    ContractDocumentReference, Country, CreditNote, CreditNoteLine, DebitNote, DebitNoteLine, Delivery,
    DespatchDocumentReference, FinancialInstitutionBranch, Invoice, InvoiceDocumentReference, InvoiceLine,
    InvoicePeriod, Item, LegalEntity, LegalMonetaryTotal, OrderLineReference, OrderReference,
    OriginatorDocumentReference, Party, PartyTaxScheme, PayeeFinancialAccount, PayeeParty, PaymentMandate,
    PaymentMeans, PaymentTerms, Price, ProjectReference, ReasonCode, ReceiptDocumentReference,
    SettlementPeriod, TaxCategory, TaxScheme, TaxSubTotal, TaxTotal, UblDocument,
};
pub use number::NumberFormatter;
pub use reader::{
    DEFAULT_MAX_ATTRIBUTES_PER_ELEMENT, DEFAULT_MAX_DEPTH, DEFAULT_MAX_ELEMENTS, DEFAULT_MAX_TEXT_BYTES,
    DEFAULT_MAX_XML_BYTES, MAX_NAMESPACE_DECLARATIONS, Reader, ReaderLimits,
};
pub use schema::Schema;

/// Returns the version of `laravel-rust-ubl-invoice-core`.
///
/// ```
/// assert!(!laravel_rust_ubl_invoice_core::version().is_empty());
/// ```
#[must_use]
pub const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
