//! Compiled and executed recipes backing `docs/cookbook.md` and `docs/home.toml`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use laravel::Application;
use laravel::validation::{Rule, Rules};
use laravel_rust_ubl_invoice::{
    AccountingParty, AdditionalDocumentReference, Address, Attachment, BillingReference,
    ClassifiedTaxCategory, Country, CreditNote, CreditNoteLine, EASCode, FinancialInstitutionBranch,
    Generator, Invoice, InvoiceDocumentReference, InvoiceLine, InvoiceTypeCode, Item, LegalEntity,
    LegalMonetaryTotal, LimitKind, Party, PartyTaxScheme, PayeeFinancialAccount, PaymentMeans, Price, Reader,
    ReaderLimits, TaxCategory, TaxScheme, TaxSubTotal, TaxTotal, UNCL4461, UNCL5305, UblDate,
    UblDocumentKind, UblError, UblInvoiceConfig, UblInvoiceService, UblInvoiceServiceProvider, UblXmlRule,
    UnitCode,
};
use serde_json::{Map, Value, json};

#[test]
fn recipe_1_peppol_invoice_with_inline_pdf() -> Result<(), UblError> {
    let pdf_bytes = b"%PDF-1.4\n%%EOF\n";
    let vat = TaxScheme::new().with_id("VAT");
    let address = Address::new()
        .with_street_name("Example Street 1")
        .with_city_name("Exampleville")
        .with_postal_zone("9999")
        .with_country(Country::new().with_identification_code("BE"));

    let supplier = AccountingParty::new().with_party(
        Party::new()
            .with_endpoint_id("0000000000", EASCode::ENTERPRISE_NUMBER)
            .with_name("Acme Example BV")
            .with_postal_address(address.clone())
            .with_party_tax_scheme(
                PartyTaxScheme::new()
                    .with_company_id("BE0000000000")
                    .with_tax_scheme(vat.clone()),
            )
            .with_legal_entity(LegalEntity::new().with_registration_name("Acme Example BV")),
    );

    let customer = AccountingParty::new().with_party(
        Party::new()
            .with_endpoint_id("BE0000000001", EASCode::BELGIUM_VATNUMBER)
            .with_name("Beta Example NV")
            .with_postal_address(address),
    );

    let payment = PaymentMeans::new()
        .with_payment_means_code(UNCL4461::SEPA_CREDIT_TRANSFER)
        .with_payment_means_code_attributes(Vec::new())
        .with_payee_financial_account(
            PayeeFinancialAccount::new()
                .with_id("BE00000000000000")
                .with_financial_institution_branch(FinancialInstitutionBranch::new().with_id("EXMPXX00")),
        );

    let invoice = Invoice::new()
        .with_customization_id("urn:cen.eu:en16931:2017#compliant#urn:fdc:peppol.eu:2017:poacc:billing:3.0")
        .with_profile_id("urn:fdc:peppol.eu:2017:poacc:billing:01:1.0")
        .with_id("INV-2026-1001")
        .with_issue_date(UblDate::from_ymd(2026, 2, 1)?)
        .with_due_date(UblDate::from_ymd(2026, 3, 3)?)
        .with_buyer_reference("PO-2026-1001")
        .add_additional_document_reference(
            AdditionalDocumentReference::new()
                .with_id("INV-2026-1001")
                .with_attachment(Attachment::from_bytes(
                    pdf_bytes,
                    "INV-2026-1001.pdf",
                    "application/pdf",
                )),
        )
        .with_accounting_supplier_party(supplier)
        .with_accounting_customer_party(customer)
        .with_payment_means(vec![payment])
        .with_tax_total(
            TaxTotal::new().with_tax_amount(21.0).add_tax_sub_total(
                TaxSubTotal::new()
                    .with_taxable_amount(100.0)
                    .with_tax_amount(21.0)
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
                .with_item(
                    Item::new()
                        .with_name("Platform subscription")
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
    let decoded = parsed.additional_document_references()[0]
        .attachment()
        .expect("attachment present")
        .decoded_bytes()?;
    assert_eq!(decoded.as_deref(), Some(pdf_bytes.as_slice()));
    Ok(())
}

#[test]
fn recipe_2_credit_note_with_billing_reference() -> Result<(), UblError> {
    let vat = TaxScheme::new().with_id("VAT");
    let credit_note = CreditNote::new()
        .with_id("CN-2026-1001")
        .with_issue_date(UblDate::from_ymd(2026, 2, 10)?)
        .with_credit_note_type_code(InvoiceTypeCode::CREDIT_NOTE)
        .with_billing_reference(
            BillingReference::new().with_invoice_document_reference(
                InvoiceDocumentReference::new()
                    .with_original_invoice_id("INV-2026-1001")
                    .with_issue_date(UblDate::from_ymd(2026, 2, 1)?),
            ),
        )
        .with_accounting_supplier_party(
            AccountingParty::new().with_party(Party::new().with_name("Acme Example BV")),
        )
        .with_accounting_customer_party(
            AccountingParty::new().with_party(Party::new().with_name("Beta Example NV")),
        )
        .with_tax_total(
            TaxTotal::new().with_tax_amount(21.0).add_tax_sub_total(
                TaxSubTotal::new()
                    .with_taxable_amount(100.0)
                    .with_tax_amount(21.0)
                    .with_tax_category(
                        TaxCategory::new()
                            .with_id(UNCL5305::STANDARD_RATE)
                            .with_id_attributes(Vec::new())
                            .with_percent(21.0)
                            .with_tax_scheme(vat),
                    ),
            ),
        )
        .with_legal_monetary_total(
            LegalMonetaryTotal::new()
                .with_line_extension_amount(100.0)
                .with_tax_exclusive_amount(100.0)
                .with_tax_inclusive_amount(121.0)
                .with_payable_amount(121.0),
        )
        .with_credit_note_lines(vec![
            CreditNoteLine::new()
                .with_id("1")
                .with_credited_quantity(1.0)
                .with_line_extension_amount(100.0)
                .with_item(Item::new().with_name("Credited subscription"))
                .with_price(Price::new().with_price_amount(100.0)),
        ]);

    let xml = Generator::credit_note(&credit_note, "EUR")?;
    let parsed = Reader::new().parse_credit_note(&xml)?;
    assert_eq!(
        parsed
            .header()
            .billing_reference()
            .and_then(|b| b.invoice_document_reference())
            .and_then(|r| r.original_invoice_id()),
        Some("INV-2026-1001")
    );
    Ok(())
}

#[tokio::test]
async fn recipe_3_validate_and_ingest_in_laravel() -> Result<(), UblError> {
    let invoice = Invoice::new()
        .with_id("INV-INGEST-1")
        .with_issue_date(UblDate::from_ymd(2026, 2, 1)?)
        .with_accounting_supplier_party(
            AccountingParty::new().with_party(Party::new().with_name("Acme Example BV")),
        )
        .with_accounting_customer_party(
            AccountingParty::new().with_party(Party::new().with_name("Beta Example NV")),
        )
        .with_legal_monetary_total(LegalMonetaryTotal::new().with_payable_amount(10.0))
        .with_invoice_lines(vec![
            InvoiceLine::new()
                .with_id("1")
                .with_invoiced_quantity(1.0)
                .with_line_extension_amount(10.0)
                .with_item(Item::new().with_name("Service"))
                .with_price(Price::new().with_price_amount(10.0)),
        ]);
    let xml = Generator::invoice(&invoice, "EUR")?;

    let Value::Object(payload) = json!({ "ubl_xml": xml }) else {
        panic!("expected object");
    };
    let payload: Map<String, Value> = payload;

    let limits = ReaderLimits::new()
        .with_max_xml_bytes(2 * 1024 * 1024)
        .with_max_depth(32)
        .with_max_elements(20_000);

    let rules = Rules::new().field(
        "ubl_xml",
        [
            Rule::required(),
            UblXmlRule::new()
                .kind(UblDocumentKind::Invoice)
                .limits(limits)
                .message("The :attribute must be a valid UBL 2.1 invoice.")
                .into(),
        ],
    );
    rules.validate(&payload).await.expect("valid UBL invoice");

    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(UblInvoiceServiceProvider);
        })
        .with_config(|config, _| {
            let section = config.section_mut::<UblInvoiceConfig>();
            section.max_xml_bytes = 2 * 1024 * 1024;
            section.max_depth = 32;
        })
        .create();

    let service = app.resolve::<UblInvoiceService>().await;
    let parsed = service.parse_invoice(payload["ubl_xml"].as_str().unwrap())?;
    assert_eq!(parsed.id(), Some("INV-INGEST-1"));
    Ok(())
}

#[test]
fn recipe_4_classify_parse_errors() {
    let classify = |xml: &str| match Reader::new().parse(xml) {
        Ok(_) => "ok",
        Err(UblError::DisallowedDtd) => "rejected: DTD/XXE disallowed",
        Err(UblError::LimitExceeded {
            kind: LimitKind::MaxXmlBytes,
            ..
        }) => "rejected: payload too large",
        Err(UblError::LimitExceeded { .. }) => "rejected: XML structure limit exceeded",
        Err(UblError::UnsupportedDocument(_)) => "rejected: unsupported root element",
        Err(UblError::XmlParse(_)) => "rejected: malformed XML",
        Err(_) => "rejected: other UBL error",
    };

    assert_eq!(classify("<!DOCTYPE a><Invoice/>"), "rejected: DTD/XXE disallowed");
    assert_eq!(classify("<Other/>"), "rejected: unsupported root element");
    assert_eq!(classify("<Invoice"), "rejected: malformed XML");
}
