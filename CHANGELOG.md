# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.1.0] - 2026-12-25

Requires `laravel-rust` 0.5 for the adapter crate. `laravel-rust-ubl-invoice-core` needs no framework.

### Added

- Core crate `laravel-rust-ubl-invoice-core`, a port of `num-num/ubl-invoice` v2.4.1: UBL 2.1 invoices, credit notes and debit notes, the XML that EN 16931 and Peppol BIS Billing 3.0 use.
- The UBL model types, seven code-list modules (495 constants), `NumberFormatter`, `Generator` and `Reader`.
- `Decimal`, an amount that keeps its digits with no float on the way. Text, every integer type and `Decimal::from_f64` convert to it. It does no arithmetic.
- A generator that writes every element in the order of the UBL 2.1 schemas. It refuses a document without a line, a reference without ID, an address line without its line, a tax category without a scheme, an element the schema has no place for, an attribute the schema does not declare, and an attachment whose text is not base64. It does not check values, such as the number of digits of an amount.
- A reader for untrusted XML: no DTD, limits on bytes, depth, elements, attributes, namespace declarations in scope and text, typed values that must be of their type, and errors that hold no text of the document.
- Laravel for Rust adapter crate `laravel-rust-ubl-invoice` with `UblInvoiceConfig`, `UblInvoiceService`, `UblInvoiceServiceProvider`, `UblXmlRule`, and the examples `quickstart` and `peppol_en16931`.
- 163 PHP parity fixtures and 77 cases of a decimal reference model (`conformance/fixtures/`), a test that checks the order of the written elements against the UBL 2.1 schemas, a synthetic-data scan test, and `cargo-fuzz` targets with seed corpora (`fuzz/`).
- Documentation under `docs/` and the threat model in `design/threat-model.md`.
