//! Minimal quick start: build a UBL 2.1 invoice, generate XML, and parse it back.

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
