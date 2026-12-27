# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.2.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5) for the adapter crate. `laravel-rust-ubl-invoice-core` needs no framework.

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5) for the adapter crate.

### Fixed

- The README's "Status and licence" section was empty: it has the maintenance status, the licence block and the line that the package is not affiliated with Laravel.

### Migration from 0.1
Update your dependencies in `Cargo.toml`:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-ubl-invoice = "0.2"
```

If you use only `laravel-rust-ubl-invoice-core`, update it to `"0.2"`. The core crate needs no framework.

## [0.1.1] - 2026-12-25

### Security

- Every element held its own copy of its namespace name, so a small document could use a lot of memory: 1 MB with 2,000 elements took 1.9 GB. Elements now share one copy (5.4 MB for the same document). The name and the value of a namespace declaration count towards `max_text_bytes`. Upgrade if you read documents from others.

### Fixed

- An invoice whose `cac` namespace had a character reference in it (`xmlns:cac="…CommonAggregateComponents&#45;2"`), or a space or a line break at its end, was read without its lines and without an error: the reader compared the value as it was written, or looked for the lines in a namespace that nothing is in. The value is read as every attribute value is, and a namespace name that is not a URI is refused, as PHP's parser refuses it.
- A prefix declared to no namespace (`xmlns:p=""`) was read. It is refused, as PHP's parser refuses it.
- A processing instruction whose target is `xml` in another case, as `<?xmL version="1.0"?>`, was read.
- An element with the prefix `xmlns` (`<xmlns:a/>`) was read.
- A `<` in an attribute value, two attributes without whitespace between them, and two attributes with one name in one namespace (`p:a` and `q:a` under two prefixes bound to one namespace) were read.
- In the value of a namespace declaration, a `<`, a character reference of another form (`&#+65;`) and a character XML 1.0 does not allow were read.
- A character XML 1.0 does not allow in a comment or in an instruction was read.
- An XML declaration of another shape than that of XML 1.0 was read.
- The prefix `xml` bound to its own namespace with a slash written as a reference (`&#47;`) was refused. It is read, as PHP's parser reads it.

Of 482 hand-written documents run through PHP's parser, 0.1.0 read 78 that it refuses. 74 of them are refused now; the other 4 are among the differences from PHP's parser listed in the README.

## [0.1.0] - 2026-12-25

Requires `laravel-rust` 0.5 for the adapter crate. `laravel-rust-ubl-invoice-core` needs no framework.

### Added

- Core crate `laravel-rust-ubl-invoice-core`, a port of `num-num/ubl-invoice` v2.4.1: UBL 2.1 invoices, credit notes and debit notes, the XML that EN 16931 and Peppol BIS Billing 3.0 use.
- The UBL model types, seven code-list modules (495 constants), `NumberFormatter`, `Generator` and `Reader`.
- `Decimal`, an amount that keeps its digits with no float on the way. Text, every integer type and `Decimal::from_f64` convert to it. It does no arithmetic.
- A generator that writes every element in the order of the UBL 2.1 schemas. It refuses a document without a line, a reference without ID, an address line without its line, a tax category without a scheme, an element the schema has no place for, an attribute the schema does not declare, and an attachment whose text is not base64. It does not check values, such as the number of digits of an amount.
- A reader for untrusted XML: no DTD, limits on bytes, depth, elements, attributes, namespace declarations in scope and text, typed values that must be of their type, and errors that hold no text of the document.
- Laravel for Rust adapter crate `laravel-rust-ubl-invoice` with `UblInvoiceConfig`, `UblInvoiceService`, `UblInvoiceServiceProvider`, `UblXmlRule`, and the examples `quickstart` and `peppol_en16931`.
- 164 PHP parity fixtures and 77 cases of a decimal reference model (`conformance/fixtures/`), a test that checks the order of the written elements against the UBL 2.1 schemas, a synthetic-data scan test, and `cargo-fuzz` targets with seed corpora (`fuzz/`).
- Documentation under `docs/` and the threat model in `design/threat-model.md`.
