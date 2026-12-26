# laravel-rust-ubl-invoice

<!-- kit:badges -->
[![CI](https://img.shields.io/github/actions/workflow/status/bowerbird-si/laravel-rust-ubl-invoice/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=white&label=CI)](https://github.com/bowerbird-si/laravel-rust-ubl-invoice/actions/workflows/ci.yml) [![status: alpha](https://img.shields.io/badge/status-alpha-orange?style=flat)](#status-and-licence) [![crates.io](https://img.shields.io/crates/v/laravel-rust-ubl-invoice?style=flat&logo=rust&label=crates.io)](https://crates.io/crates/laravel-rust-ubl-invoice) [![docs.rs](https://img.shields.io/docsrs/laravel-rust-ubl-invoice?style=flat&logo=docsdotrs&label=docs.rs)](https://docs.rs/laravel-rust-ubl-invoice) [![PHP parity: full](https://img.shields.io/badge/parity-full%20%C2%B7%20183%20fixtures-brightgreen?style=flat&logo=php)](#php-parity) [![MSRV 1.99](https://img.shields.io/badge/MSRV-1.99-blue?style=flat&logo=rust)](#compatibility) [![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue?style=flat)](LICENSE) [![Discord](https://img.shields.io/badge/community-Discord-5865F2?style=flat&logo=discord)](https://bowerbird.si/community)
<!-- /kit:badges -->

Rust port of [`num-num/ubl-invoice`](https://github.com/num-num/ubl-invoice) v2.4.1: build and read OASIS UBL 2.1 invoices, credit notes and debit notes for Laravel for Rust. EN 16931 and Peppol BIS Billing 3.0 are rule sets on that XML.

The port writes every element in the order of the UBL 2.1 schemas. It refuses a required element that is missing, an element the schema has no place for and an attribute the schema does not declare, or leaves the element out. It does not check values, such as the number of digits of an amount, nor the rules of EN 16931 or of Peppol: run a validator for those before you send a document.

<!-- kit:counts -->
81 tests · 183 PHP fixtures · 2 fuzz targets (counted by `kit readme`)
<!-- /kit:counts -->

## Quick start

Add the crate:

```shellscript
cargo add laravel-rust-ubl-invoice
```

Build a UBL 2.1 invoice, serialize it to XML, and parse it back (compiled and run in CI from [quickstart.rs](crates/laravel-rust-ubl-invoice/examples/quickstart.rs)):

```rust
use laravel_rust_ubl_invoice::{
    AccountingParty, Address, Country, Decimal, Generator, Invoice, InvoiceLine, Item, LegalMonetaryTotal,
    Party, Price, Reader, TaxCategory, TaxScheme, TaxSubTotal, TaxTotal, UblDate, UblError, UnitCode,
};

fn main() -> Result<(), UblError> {
    let address = Address::new()
        .with_street_name("Example Street 1")
        .with_city_name("Exampleville")
        .with_postal_zone("9999")
        .with_country(Country::new().with_identification_code("BE"));

    let supplier = AccountingParty::new().with_party(
        Party::new()
            .with_name("Acme Example BV")
            .with_postal_address(address.clone()),
    );

    let customer = AccountingParty::new().with_party(
        Party::new()
            .with_name("Beta Example NV")
            .with_postal_address(address),
    );

    let tax_scheme = TaxScheme::new().with_id("VAT");
    let tax_total = TaxTotal::new().with_tax_amount(21).add_tax_sub_total(
        TaxSubTotal::new()
            .with_taxable_amount(100)
            .with_tax_amount(21)
            .with_tax_category(
                TaxCategory::new()
                    .with_id("S")
                    .with_id_attributes(Vec::new())
                    .with_percent(21)
                    .with_tax_scheme(tax_scheme),
            ),
    );

    let invoice = Invoice::new()
        .with_id("INV-2026-0001")
        .with_issue_date(UblDate::from_ymd(2026, 1, 15)?)
        .with_due_date(UblDate::from_ymd(2026, 2, 14)?)
        .with_accounting_supplier_party(supplier)
        .with_accounting_customer_party(customer)
        .with_tax_total(tax_total)
        .with_legal_monetary_total(
            LegalMonetaryTotal::new()
                .with_line_extension_amount(100)
                .with_tax_exclusive_amount(100)
                .with_tax_inclusive_amount(121)
                .with_payable_amount(121),
        )
        .with_invoice_lines(vec![
            InvoiceLine::new()
                .with_id("1")
                .with_invoiced_quantity(1)
                .with_unit_code(UnitCode::UNIT)
                .with_line_extension_amount(100)
                .with_item(Item::new().with_name("Monthly advisory"))
                // An amount comes from its digits; a float is never taken without `Decimal::from_f64`.
                .with_price(Price::new().with_price_amount(Decimal::parse("100.00")?)),
        ]);

    let xml = Generator::invoice(&invoice, "EUR")?;
    let parsed = Reader::new().parse_invoice(&xml)?;

    assert_eq!(parsed.id(), Some("INV-2026-0001"));
    let payable = Decimal::parse("121")?;
    assert_eq!(
        parsed.legal_monetary_total().and_then(|t| t.payable_amount()),
        Some(&payable)
    );
    println!("{xml}");
    Ok(())
}
```

Every amount is a `Decimal` that holds its digits as you write them: `Decimal::parse("100.00")` for text, `21` for an integer, and `Decimal::from_f64(19.99)` for a float you already have. There is no float on the way, so `1.005` at two places is `1.01`. `Decimal` has no arithmetic: add, multiply and divide yourself.

## PHP parity

<!-- kit:parity -->
Follows [num-num/ubl-invoice](https://github.com/num-num/ubl-invoice) 2.4.1 (commit `30fc1d9a1a8b`).

| Parity level | Abilities | Covered | Diverged | Planned | PHP fixtures | Last verified |
| --- | --- | --- | --- | --- | --- | --- |
| full | 54 | 33 | 21 | 0 | 183 | 2026-12-25 |

Fixtures are generated by PHP itself: PHP 8.5, carbonphp/carbon-doctrine-types 3.2.1, doctrine/collections 2.6.0, doctrine/deprecations 1.2.0, nesbot/carbon 3.15.2, num-num/ubl-invoice v2.4.1, psr/clock 1.0.0, sabre/uri 3.1.0, sabre/xml 4.1.0, symfony/clock v8.2.0, symfony/polyfill-mbstring v1.44.1, symfony/polyfill-php84 v1.43.0, symfony/polyfill-time v1.42.0, symfony/translation v8.2.1, symfony/translation-contracts v3.8.1.

Every ability is listed in [`parity.toml`](https://github.com/bowerbird-si/laravel-rust-ubl-invoice/blob/main/parity.toml), with the tests that cover it or the reason it differs.
<!-- /kit:parity -->

## Differences from PHP

PHP is the reference, and the tests compare the port with it case by case. The port differs where PHP's own output breaks the UBL 2.1 schemas, where a float loses digits, or where reading must be safe on an untrusted document:

- **The order of the elements (`generator.element_order`):** the port writes the children of every element in the order of the UBL 2.1 schemas. PHP writes the document references of an invoice in another order (despatch after contract), on a credit note the type code and the notes before the tax point date, and on a credit note line and a debit note line the tax total after the allowances and charges.
- **What the schema requires (`generator.schema_requirements`):** the port refuses an invoice, a credit note or a debit note without a line, a document reference or an order reference without ID, an address line without its line, a tax scheme missing from a party's tax scheme or from a tax category, an additional item property without a name, an invoice line without an item, an attachment whose text is not base64, and a supplier account ID on the supplier party (the customer party has it). PHP writes these documents. The error names the element that is missing.
- **The currency of the payment terms (`payment_terms.amount_currency`):** `cbc:Amount` of the payment terms carries the currency of the call, as every other amount does. PHP writes `EUR` there, also on an invoice in another currency.
- **The exemption reason of a classified tax category (`classified_tax_category.exemption_reason`):** `cbc:TaxExemptionReasonCode` is written when a code is set and `cbc:TaxExemptionReason` when a reason is set. PHP writes both only under a code, and the reason as an empty element when there is none.
- **Attributes (`generator.attribute_names`):** an attribute the schema does not declare on the element is refused, such as `listID` on an identifier or `lang` on `cbc:CompanyLegalForm` (it has `languageID`). PHP writes it.
- **Debit notes (`generator.debit_note`):** a DebitNote has no buyer reference, originator document reference or project reference in the schema, and a DebitNoteLine no invoice period and no order line reference. The port leaves the first three out and refuses a line with the last two; PHP writes all of them.
- **The account of a payment mandate (`payment_mandate.account`):** the port writes `cac:PayerFinancialAccount`, the element of the schema. PHP writes the payee's account there, where the schema has no place for it. The reader takes both.
- **The Peppol and EN 16931 example of the PHP package (`profile.en16931_peppol_bis3`):** it has the supplier's account ID on the supplier party and `lang` on the legal form, so the port refuses it as it is. Without the first and with the second as `languageID`, the port writes the same fields.
- **The days of a settlement period (`settlement_period.serialize`):** `cbc:DurationMeasure` holds the days between the start date and the end date. PHP writes the days left after whole months: 5 for the 36 days from 2026-01-10 to 2026-02-15.
- **Amounts (`model.amounts`, `number_formatter.format`):** PHP keeps an amount as a float and prints the digits of that float. The port keeps it as an exact decimal and gives the same text wherever the float holds the digits as they were written. It differs where the float does not: `format(1e23, 2)` is `99999999999999991611392.00` in PHP and `100000000000000000000000.00` here, and `format(1.5e-5, null)` is `0.0000` in PHP and `0.000015` here.
- **Values that are not of their type (`reader.typed_values`):** a date, a time, a number or a boolean whose text is not of its XML Schema type is an error that names the element. PHP rolls `2026-02-30` over to March, reads `381abc` as 381 and `1,5` as 1, and takes any text but `0` as true. `cbc:ChargeIndicator` is a boolean here: `1` and ` true ` are a charge, where PHP reads an allowance from any text but `true`; `yes` is an error, and so is an allowance or charge without the indicator.
- **A repeated element (`reader.repeated_element`):** where the schema has an element once and a document has it more than once, the reader keeps the first, as PHP does, with one exception. A document in a tax currency has two `cac:TaxTotal`, and nothing in UBL says whether the one in the tax currency comes first: `tax_total()` is the first whose amount is in the document currency, and otherwise the first. PHP keeps the first whatever its currency. PHP also throws a `TypeError` for two `cac:OrderReference` and keeps the last of two `cac:TaxCategory` in a tax subtotal.
- **No issue date (`reader.issue_date`):** a document without an issue date, or with an empty one, has none in the port. PHP returns the current date and time.
- **Debit notes (`reader.parse_debit_note`):** the port reads `cac:RequestedMonetaryTotal` and an optional `cac:TaxTotal`. PHP throws a `TypeError` for a document without `cac:TaxTotal`.
- **Fields PHP drops (`reader.roundtrip_field_fixes`):** the port reads the delivery location and party, the accounting contact, the contact ID, the project reference, the additional item properties, the list of a country, `cbc:PayableRoundingAmount` and the unit of a quantity where PHP leaves them out or reads them in the wrong place, and it keeps a reason code of `1.5` as text where PHP cuts it to 1.
- **The reader's limits (`reader.limits_and_dtd`):** `Reader` enforces `ReaderLimits` (input bytes, nesting depth, elements, attributes per element with their namespace declarations, text bytes with the name and the value of a namespace declaration counted) and at most 256 namespace declarations in scope at one time, and rejects a `<!DOCTYPE>` declaration, an unknown entity, an XML declaration that is not first or not XML 1.0 in UTF-8, and content outside the root element. A parse error names the reason and the byte offset, or for a value that is not of its type the element, and never the text of the document.
- **What XML the reader takes (`reader.well_formedness`):** the reader refuses what PHP's parser refuses: a prefix declared to no namespace (`xmlns:p=""`), a namespace name that is not a URI (one with a space in it, for example), an instruction whose target is `xml` in another case (`<?xmL …?>`), the prefix `xmlns` in a name, a declaration that binds a reserved prefix, two attributes with one name in one namespace, no whitespace between attributes, a `<` in an attribute value, a reference after the root element, two hyphens in a comment, a character XML 1.0 does not allow, and an XML declaration of another shape than that of XML 1.0. A namespace name written with a character reference is the name it writes. The reader reads what PHP's parser refuses: `xml:space` with another value than `default` or `preserve`, a processing instruction whose target begins with `xml` in another way than `xml-stylesheet` and `xml-model`, and a namespace name with `[` or `]` in it or of another shape that is not a URI, as `:::`. PHP's parser reads a declaration without whitespace between its parts (`encoding="utf-8"standalone="yes"`), which the reader refuses, as XML 1.0 does.
- **No Doctrine helper (`reader.helper`):** `ReaderHelper` is not ported; XML is parsed into typed Rust structs, and the lists are slices from 0. PHP keys a list by the position of each element among its parent's children, so `getInvoiceLines()[0]` is `null` unless the first line is the first child of the document.
- **Attachments (`attachment.file_path`):** `Attachment::from_bytes` encodes bytes in memory. A local file is read only when `GeneratorConfig::allow_file_attachments` is on (off by default in the Laravel adapter) and never larger than `max_attachment_bytes`. MIME types come from magic bytes and the file extension, not from `libmagic`.
- **The currency (`generator.currency_state`):** PHP keeps the currency in a public static. The port passes it to each call or holds it on `UblInvoiceService`.

A character above U+007F in an attribute value is written as the character; PHP writes `&#xE9;` for `é`. Both are the same attribute value.

The currency argument of a `Generator` call is the `currencyID` of the amounts. It does not set `cbc:DocumentCurrencyCode`, which is the document's own field: set both for an invoice in another currency.

## Installation and configuration

For framework-free usage, depend only on `laravel-rust-ubl-invoice-core`:

```shellscript
cargo add laravel-rust-ubl-invoice-core
```

In a Laravel for Rust application, register `UblInvoiceServiceProvider` in `Application::configure()`. Configure defaults via `UBL_INVOICE_*` environment variables (`UBL_INVOICE_CURRENCY`, `UBL_INVOICE_MAX_XML_BYTES`, `UBL_INVOICE_MAX_DEPTH`, `UBL_INVOICE_MAX_ELEMENTS`, `UBL_INVOICE_MAX_ATTRIBUTES_PER_ELEMENT`, `UBL_INVOICE_MAX_TEXT_BYTES`, `UBL_INVOICE_ALLOW_FILE_ATTACHMENTS`, `UBL_INVOICE_MAX_ATTACHMENT_BYTES`). See [docs/reference.md](docs/reference.md) for details.


## Compatibility

<!-- kit:compatibility -->
| Crate | Framework | Lowest supported | Latest tested | MSRV |
| --- | --- | --- | --- | --- |
| `laravel-rust-ubl-invoice` | `laravel-rust` 0.5 | 0.5.0 | 0.5.0 | 1.99 |
| `laravel-rust-ubl-invoice-core` | none | — | — | 1.99 |
<!-- /kit:compatibility -->

## Related packages

<!-- kit:related -->
## Related packages

- [`laravel-go-ubl-invoice`](https://github.com/bowerbird-si/laravel-go-ubl-invoice): the Go version of this package.
<!-- /kit:related -->

## Contributing

Contributions of every size are welcome, including AI-assisted ones. Please say what you checked in your pull request, run `scripts/kit ci` before opening it, and see [CONTRIBUTING.md](CONTRIBUTING.md). Open an issue first if you are unsure about a design change.

## Credits

Based on [`num-num/ubl-invoice`](https://github.com/num-num/ubl-invoice) v2.4.1 (MIT). Third-party notices are kept in [NOTICE](NOTICE).

## Status and licence

Maintenance status: active.

<!-- kit:licence -->
Licence: [MIT](LICENSE).
<!-- /kit:licence -->

Community package, not affiliated with Laravel.
