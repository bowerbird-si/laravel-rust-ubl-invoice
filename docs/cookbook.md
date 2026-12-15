# Cookbook

End-to-end recipes for generating Peppol invoices with PDF attachments, issuing credit notes, validating inbound UBL XML in Laravel, and running concurrent multi-currency generation.

Every recipe on this page is compiled and tested in [cookbook.rs](../crates/laravel-rust-ubl-invoice/tests/cookbook.rs).

## Recipe 1: Peppol BIS 3.0 invoice with an embedded PDF

**Goal:** Build a Belgian B2B Peppol BIS Billing 3.0 invoice with an inline base64 PDF attachment (without touching local disk) and read the attachment back.

**Setup:** Depends only on `laravel-rust-ubl-invoice` (or `laravel-rust-ubl-invoice-core`).

**Code:**

```rust
use laravel_rust_ubl_invoice::{
    AccountingParty, AdditionalDocumentReference, Address, Attachment, ClassifiedTaxCategory,
    Country, EASCode, FinancialInstitutionBranch, Generator, Invoice, InvoiceLine, Item,
    LegalEntity, LegalMonetaryTotal, Party, PartyTaxScheme, PayeeFinancialAccount, PaymentMeans,
    Price, Reader, TaxCategory, TaxScheme, TaxSubTotal, TaxTotal, UNCL4461, UNCL5305, UblDate,
    UblError, UnitCode,
};

pub fn build_peppol_invoice_with_pdf(pdf_bytes: &[u8]) -> Result<String, UblError> {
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
                .with_financial_institution_branch(
                    FinancialInstitutionBranch::new().with_id("EXMPXX00"),
                ),
        );

    let invoice = Invoice::new()
        .with_customization_id(
            "urn:cen.eu:en16931:2017#compliant#urn:fdc:peppol.eu:2017:poacc:billing:3.0",
        )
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
    assert_eq!(decoded.as_deref(), Some(pdf_bytes));
    Ok(xml)
}
```

**How it works:** `Attachment::from_bytes` base64-encodes the PDF in memory, avoiding any filesystem reads during XML generation. `Attachment::decoded_bytes` decodes the embedded payload back after parsing.

## Recipe 2: Credit note referencing an original invoice

**Goal:** Issue a credit note (type code `381` or self-billing `261`) linked to a previously issued invoice via `BillingReference`.

**Code:**

```rust
use laravel_rust_ubl_invoice::{
    AccountingParty, BillingReference, CreditNote, CreditNoteLine, Generator,
    InvoiceDocumentReference, InvoiceTypeCode, Item, LegalMonetaryTotal, Party, Price, Reader,
    TaxCategory, TaxScheme, TaxSubTotal, TaxTotal, UNCL5305, UblDate, UblError,
};

pub fn build_credit_note_for_invoice(
    credit_note_id: &str,
    original_invoice_id: &str,
) -> Result<String, UblError> {
    let vat = TaxScheme::new().with_id("VAT");
    let credit_note = CreditNote::new()
        .with_id(credit_note_id)
        .with_issue_date(UblDate::from_ymd(2026, 2, 10)?)
        .with_credit_note_type_code(InvoiceTypeCode::CREDIT_NOTE)
        .with_billing_reference(
            BillingReference::new().with_invoice_document_reference(
                InvoiceDocumentReference::new()
                    .with_original_invoice_id(original_invoice_id)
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
        Some(original_invoice_id)
    );
    Ok(xml)
}
```

**Pitfalls:** Setting `with_due_date` on a `CreditNote` is ignored during XML generation because UBL 2.1 `CreditNote` does not include `cbc:DueDate`.

## Recipe 3: Validate and ingest untrusted UBL XML in Laravel

**Goal:** Validate an incoming webhook or form field with `UblXmlRule` and parse it through the container-bound `UblInvoiceService`.

**Setup:** Register `UblInvoiceServiceProvider` in `Application::configure()`.

**Code:**

```rust
use laravel::Application;
use laravel::validation::{Rule, Rules};
use laravel_rust_ubl_invoice::{
    ReaderLimits, UblDocumentKind, UblError, UblInvoiceConfig, UblInvoiceService,
    UblInvoiceServiceProvider, UblXmlRule,
};
use serde_json::{Map, Value};

pub async fn ingest_inbound_invoice(payload: &Map<String, Value>) -> Result<String, UblError> {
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
    rules
        .validate(payload)
        .await
        .map_err(|e| UblError::Validation(e.to_string()))?;

    let app = Application::configure()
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
    let xml = payload
        .get("ubl_xml")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let invoice = service.parse_invoice(xml)?;
    Ok(invoice.id().unwrap_or_default().to_owned())
}
```

**How it works:** Both `UblXmlRule` and `UblInvoiceService` reject `<!DOCTYPE>` declarations, unknown entities, oversized inputs, and mismatched root elements (such as a `CreditNote` submitted to an invoice endpoint).

## Recipe 4: Handle typed reader and validation errors

**Goal:** Map `UblError` variants cleanly to HTTP status codes or user-facing diagnostics.

**Code:**

```rust
use laravel_rust_ubl_invoice::{LimitKind, Reader, UblError};

pub fn classify_parse_error(xml: &str) -> &'static str {
    match Reader::new().parse(xml) {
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
    }
}
```
