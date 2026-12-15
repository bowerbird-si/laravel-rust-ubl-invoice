//! Rust port of [`num-num/ubl-invoice`](https://github.com/num-num/ubl-invoice) v2.4.1:
//! build and read OASIS UBL 2.1, EN 16931, and Peppol BIS Billing 3.0 invoices, credit notes,
//! and debit notes for Laravel for Rust.
//!
//! Community package, not affiliated with Laravel.
//!
//! ```
//! use laravel_rust_ubl_invoice::{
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
//!     .with_legal_monetary_total(LegalMonetaryTotal::new().with_payable_amount(121.0))
//!     .with_invoice_lines(vec![
//!         InvoiceLine::new()
//!             .with_id("1")
//!             .with_invoiced_quantity(1.0)
//!             .with_line_extension_amount(100.0)
//!             .with_item(Item::new().with_name("Consulting"))
//!             .with_price(Price::new().with_price_amount(100.0)),
//!     ]);
//!
//! let xml = Generator::invoice(&invoice, "EUR")?;
//! let parsed = Reader::new().parse_invoice(&xml)?;
//! assert_eq!(parsed.id(), Some("INV-2026-0001"));
//! # Ok::<(), laravel_rust_ubl_invoice::UblError>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod config;
mod provider;
mod rule;
mod service;

/// Framework-free UBL invoice builder and reader core crate.
pub use laravel_rust_ubl_invoice_core as core;
pub use laravel_rust_ubl_invoice_core::*;

pub use config::{DEFAULT_CURRENCY, UblInvoiceConfig};
pub use provider::UblInvoiceServiceProvider;
pub use rule::{DEFAULT_VALIDATION_MESSAGE, UblDocumentKind, UblXmlRule};
pub use service::UblInvoiceService;

/// Returns the version of `laravel-rust-ubl-invoice`.
///
/// ```
/// assert!(!laravel_rust_ubl_invoice::version().is_empty());
/// ```
#[must_use]
pub const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
