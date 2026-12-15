//! OASIS UBL 2.1 and Peppol BIS Billing 3.0 domain models.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT).

mod document;
mod item;
mod line;
mod monetary;
mod party;
mod payment;
mod references;
mod tax;

pub use document::{CreditNote, DebitNote, Invoice, UblDocument};
pub use item::{AdditionalItemProperty, AllowanceCharge, CommodityClassification, Item, Price, ReasonCode};
pub use line::{CreditNoteLine, DebitNoteLine, InvoiceLine};
pub use monetary::LegalMonetaryTotal;
pub use party::{
    AccountingParty, Address, AddressLine, Contact, Country, LegalEntity, Party, PartyTaxScheme, PayeeParty,
};
pub use payment::{
    FinancialInstitutionBranch, PayeeFinancialAccount, PaymentMandate, PaymentMeans, PaymentTerms,
    SettlementPeriod,
};
pub use references::{
    AdditionalDocumentReference, Attachment, BillingReference, ContractDocumentReference, Delivery,
    DespatchDocumentReference, InvoiceDocumentReference, InvoicePeriod, OrderLineReference, OrderReference,
    OriginatorDocumentReference, ProjectReference, ReceiptDocumentReference,
};
pub use tax::{ClassifiedTaxCategory, TaxCategory, TaxScheme, TaxSubTotal, TaxTotal};
