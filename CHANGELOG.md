# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

### Added

- Core framework-free crate `laravel-rust-ubl-invoice-core` porting `num-num/ubl-invoice` v2.4.1 (OASIS UBL 2.1, EN 16931, and Peppol BIS Billing 3.0 invoices, credit notes, and debit notes).
- All 45 UBL model types, 7 UN/CEFACT and Peppol code-list modules (495 constants), `NumberFormatter`, `Generator`, and `Reader`.
- Untrusted-XML hardening in `Reader`: rejects `<!DOCTYPE>` declarations and unknown entities, and enforces configurable `ReaderLimits` on input size, nesting depth, element count, attribute count, and accumulated text size.
- Laravel for Rust adapter crate `laravel-rust-ubl-invoice` with `UblInvoiceConfig`, `UblInvoiceService`, `UblInvoiceServiceProvider`, `UblXmlRule`, and runnable examples (`quickstart`, `peppol_en16931`).
- 60 deterministic PHP parity fixtures (`conformance/fixtures/`) covering code lists, number formatting, validation, XML generation, and XML parsing, plus a synthetic-data scan test and `cargo-fuzz` targets with seed corpora (`fuzz/`).
- Full package documentation under `docs/` and threat model in `design/threat-model.md`.
