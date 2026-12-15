//! Peppol BIS Billing 3.0 / EN 16931 invoice example with strictly synthetic identifiers.

use laravel_rust_ubl_invoice::{
    AccountingParty, AdditionalDocumentReference, Address, Attachment, ClassifiedTaxCategory, Contact,
    Country, EASCode, FinancialInstitutionBranch, Generator, Invoice, InvoiceLine, Item, LegalEntity,
    LegalMonetaryTotal, Party, PartyTaxScheme, PayeeFinancialAccount, PaymentMeans, PaymentTerms, Price,
    Reader, TaxCategory, TaxScheme, TaxSubTotal, TaxTotal, UNCL4461, UNCL5305, UblDate, UblError, UnitCode,
};

fn main() -> Result<(), UblError> {
    let vat = TaxScheme::new().with_id("VAT");

    let supplier = AccountingParty::new().with_party(
        Party::new()
            .with_endpoint_id("0000000000", EASCode::ENTERPRISE_NUMBER)
            .with_name("Acme Example BV")
            .with_postal_address(
                Address::new()
                    .with_street_name("Example Street 1")
                    .with_city_name("Exampleville")
                    .with_postal_zone("9999")
                    .with_country(Country::new().with_identification_code("BE")),
            )
            .with_party_tax_scheme(
                PartyTaxScheme::new()
                    .with_company_id("BE0000000000")
                    .with_tax_scheme(vat.clone()),
            )
            .with_legal_entity(
                LegalEntity::new()
                    .with_registration_name("Acme Example BV")
                    .with_company_id_and_attributes(
                        "0000000000",
                        vec![("schemeID".to_owned(), EASCode::ENTERPRISE_NUMBER.to_owned())],
                    ),
            )
            .with_contact(
                Contact::new()
                    .with_name("Jane Van Placeholder")
                    .with_telephone("+32 2 555 01 00")
                    .with_electronic_mail("billing@supplier.example.test"),
            ),
    );

    let customer = AccountingParty::new().with_party(
        Party::new()
            .with_endpoint_id("BE0000000001", EASCode::BELGIUM_VATNUMBER)
            .with_name("Beta Example NV")
            .with_postal_address(
                Address::new()
                    .with_street_name("Sample Lane 42")
                    .with_city_name("Testburg")
                    .with_postal_zone("8888")
                    .with_country(Country::new().with_identification_code("BE")),
            )
            .with_party_tax_scheme(
                PartyTaxScheme::new()
                    .with_company_id("BE0000000001")
                    .with_tax_scheme(vat.clone()),
            )
            .with_legal_entity(LegalEntity::new().with_registration_name("Beta Example NV")),
    );

    let payment = PaymentMeans::new()
        .with_payment_means_code(UNCL4461::SEPA_CREDIT_TRANSFER)
        .with_payment_means_code_attributes(Vec::new())
        .with_payment_id("+++000/0000/00000+++")
        .with_payee_financial_account(
            PayeeFinancialAccount::new()
                .with_id("BE00000000000000")
                .with_name("Acme Example BV")
                .with_financial_institution_branch(FinancialInstitutionBranch::new().with_id("EXMPXX00")),
        );

    let invoice = Invoice::new()
        .with_customization_id("urn:cen.eu:en16931:2017#compliant#urn:fdc:peppol.eu:2017:poacc:billing:3.0")
        .with_profile_id("urn:fdc:peppol.eu:2017:poacc:billing:01:1.0")
        .with_id("INV-2026-PEPPOL-01")
        .with_issue_date(UblDate::from_ymd(2026, 1, 20)?)
        .with_due_date(UblDate::from_ymd(2026, 2, 19)?)
        .with_buyer_reference("BUYER-PO-2026")
        .add_additional_document_reference(
            AdditionalDocumentReference::new()
                .with_id("PDF-COPY")
                .with_attachment(Attachment::from_bytes(
                    b"%PDF-1.4\n%%EOF\n",
                    "INV-2026-PEPPOL-01.pdf",
                    "application/pdf",
                )),
        )
        .with_accounting_supplier_party(supplier)
        .with_accounting_customer_party(customer)
        .with_payment_means(vec![payment])
        .with_payment_terms(PaymentTerms::new().with_note("Net 30 days"))
        .with_tax_total(
            TaxTotal::new().with_tax_amount(42.0).add_tax_sub_total(
                TaxSubTotal::new()
                    .with_taxable_amount(200.0)
                    .with_tax_amount(42.0)
                    .with_tax_category(
                        TaxCategory::new()
                            .with_id(UNCL5305::STANDARD_RATE)
                            .with_id_attributes(Vec::new())
                            .with_percent(21.0)
                            .with_tax_scheme(vat.clone()),
                    ),
            ),
        )
        .with_legal_monetary_total(
            LegalMonetaryTotal::new()
                .with_line_extension_amount(200.0)
                .with_tax_exclusive_amount(200.0)
                .with_tax_inclusive_amount(242.0)
                .with_payable_amount(242.0),
        )
        .with_invoice_lines(vec![
            InvoiceLine::new()
                .with_id("1")
                .with_invoiced_quantity(2.0)
                .with_unit_code(UnitCode::HOUR)
                .with_line_extension_amount(200.0)
                .with_item(
                    Item::new()
                        .with_name("Advisory hours")
                        .with_classified_tax_category(
                            ClassifiedTaxCategory::new()
                                .with_id(UNCL5305::STANDARD_RATE)
                                .with_percent(21.0)
                                .with_tax_scheme(vat),
                        ),
                )
                .with_price(Price::new().with_price_amount(100.0)),
        ]);

    let xml = Generator::invoice(&invoice, "EUR")?;
    let parsed = Reader::new().parse_invoice(&xml)?;
    assert_eq!(parsed.profile_id(), invoice.profile_id());
    assert_eq!(parsed.buyer_reference(), Some("BUYER-PO-2026"));
    println!(
        "Generated and parsed Peppol BIS 3.0 invoice ({} bytes).",
        xml.len()
    );
    Ok(())
}
