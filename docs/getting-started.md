# Getting started

Install `laravel-rust-ubl-invoice`, generate a UBL 2.1 XML invoice, parse it back safely, and wire the service provider into Laravel for Rust.

## Prerequisites

- Rust 1.99 or newer (edition 2024).
- `laravel-rust` 0.3 when using the Laravel adapter (`laravel-rust-ubl-invoice-core` has no framework dependency).

## Installation

Add the Laravel adapter from Git while the package is pre-release:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-ubl-invoice laravel-rust-ubl-invoice
```

For framework-free usage (CLI tools, workers, or non-Laravel services), depend only on the core crate:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-ubl-invoice laravel-rust-ubl-invoice-core
```

## Minimal example

This matches [quickstart.rs](../crates/laravel-rust-ubl-invoice/examples/quickstart.rs) and builds a UBL 2.1 invoice with VAT totals, serializes it to XML, and reads it back:

```rust
use laravel_rust_ubl_invoice::{
    AccountingParty, Address, Country, Generator, Invoice, InvoiceLine, Item, LegalMonetaryTotal,
    Party, Price, Reader, TaxCategory, TaxScheme, TaxSubTotal, TaxTotal, UblDate, UblError,
    UnitCode,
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
    let tax_total = TaxTotal::new().with_tax_amount(21.0).add_tax_sub_total(
        TaxSubTotal::new()
            .with_taxable_amount(100.0)
            .with_tax_amount(21.0)
            .with_tax_category(
                TaxCategory::new()
                    .with_id("S")
                    .with_id_attributes(Vec::new())
                    .with_percent(21.0)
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
                .with_line_extension_amount(100.0)
                .with_tax_exclusive_amount(100.0)
                .with_tax_inclusive_amount(121.0)
                .with_payable_amount(121.0),
        )
        .with_invoice_lines(vec![
            InvoiceLine::new()
                .with_id("1")
                .with_invoiced_quantity(1.0)
                .with_unit_code(UnitCode::UNIT)
                .with_line_extension_amount(100.0)
                .with_item(Item::new().with_name("Monthly advisory"))
                .with_price(Price::new().with_price_amount(100.0)),
        ]);

    let xml = Generator::invoice(&invoice, "EUR")?;
    let parsed = Reader::new().parse_invoice(&xml)?;

    assert_eq!(parsed.id(), Some("INV-2026-0001"));
    Ok(())
}
```

## Register in Laravel for Rust

Add `UblInvoiceServiceProvider` during application bootstrap to bind `UblInvoiceConfig`, `UblInvoiceService`, and `Reader`:

```rust
use laravel::Application;
use laravel_rust_ubl_invoice::{UblInvoiceConfig, UblInvoiceServiceProvider};

let _app = Application::configure()
    .with_providers(|providers| {
        providers.add(UblInvoiceServiceProvider);
    })
    .with_config(|config, _| {
        let section = config.section_mut::<UblInvoiceConfig>();
        section.default_currency = "EUR".to_owned();
    });
```

Environment variables (`UBL_INVOICE_*`) override defaults automatically; see [Reference](reference.md).

## Next

- Build compliant EU e-invoices in [Peppol and EN 16931](peppol-and-en16931.md).
- Browse end-to-end patterns in the [Cookbook](cookbook.md).
- Review XML parser bounds and attachment controls in [Security](security.md).
