# Getting started

Install `laravel-rust-ubl-invoice`, generate a UBL 2.1 invoice, parse it back, and wire the service provider into Laravel for Rust.

## Prerequisites

- Rust 1.99 or newer (edition 2024).
- `laravel-rust` 0.5 when you use the Laravel adapter. `laravel-rust-ubl-invoice-core` needs no framework.

## Installation

Add the Laravel adapter from Git while the package is pre-release:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-ubl-invoice laravel-rust-ubl-invoice
```

For a CLI tool, a worker or another framework, depend on the core crate alone:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-ubl-invoice laravel-rust-ubl-invoice-core
```

## Generate and read an invoice

This is [quickstart.rs](../crates/laravel-rust-ubl-invoice/examples/quickstart.rs). It builds an invoice with a VAT total, writes it as XML and reads it back:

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

## Amounts

An amount is a `Decimal` that keeps the digits you give it. There is no float on the way, so `1.005` at two places is `1.01` and `0.1 + 0.2` is what you make of it:

```rust
use laravel_rust_ubl_invoice::Decimal;

let from_text = Decimal::parse("19.99")?;
let from_integer = Decimal::from(21);
// For a float you already have. `NaN` and the infinities are an error.
let from_float = Decimal::from_f64(19.99)?;
```

`Decimal` has no arithmetic. Add, multiply and divide the amounts yourself, as decimals, before you set them.

## The currency

The second argument of `Generator::invoice`, `credit_note` and `debit_note` is the `currencyID` of every amount of the document. It does not set `cbc:DocumentCurrencyCode`: that is the document's own field, `EUR` until you set it. An invoice in USD needs both:

```rust
use laravel_rust_ubl_invoice::{Generator, Invoice, UblError};

/// Writes an invoice in USD: its amounts and its document currency say so.
pub fn invoice_in_usd(invoice: Invoice) -> Result<String, UblError> {
    let invoice = invoice.with_document_currency_code("USD");
    Generator::invoice(&invoice, "USD")
}
```

In the Laravel adapter, `UBL_INVOICE_CURRENCY` is that argument for `UblInvoiceService`.

## Register in Laravel for Rust

`UblInvoiceServiceProvider` binds `UblInvoiceConfig`, `UblInvoiceService` and a `Reader`:

```rust
use laravel::Application;
use laravel_rust_ubl_invoice::{UblInvoiceConfig, UblInvoiceServiceProvider};

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(UblInvoiceServiceProvider);
    })
    .with_config(|config, _| {
        let section = config.section_mut::<UblInvoiceConfig>();
        section.default_currency = "EUR".to_owned();
    })
    .create();
```

The `UBL_INVOICE_*` environment variables fill the same section; see [Reference](reference.md).

## What the port checks, and what it does not

The generator writes each element in the order of the UBL 2.1 schemas. It refuses a required element that is missing, an element the schema has no place for and an attribute the schema does not declare, with an error that names the element. It does not check values, such as the number of digits of an amount, and it does not check the rules of EN 16931 or of Peppol. Validate a document with a validator for those rules before you send it.

## Next

- Set the identifiers of Peppol BIS Billing 3.0 and EN 16931 in [Peppol and EN 16931](peppol-and-en16931.md).
- Copy a recipe from the [Cookbook](cookbook.md).
- See what the reader refuses in [Security](security.md).
