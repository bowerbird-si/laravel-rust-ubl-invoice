# Cookbook

Recipes for an invoice with an embedded PDF, a credit note for an earlier invoice, validating uploaded UBL XML in Laravel, and classifying parse errors.

The four functions of the recipes are the code of [cookbook.rs](../crates/laravel-rust-ubl-invoice/tests/cookbook.rs), which compiles and runs them. Recipe 3 adds one line there, `for_testing`, that gives the application of the test its base path. The package writes UBL 2.1 XML; it does not check the rules of EN 16931 or of Peppol, so validate a document before you send it.

## Recipe 1: An invoice with an embedded PDF

**Goal:** Build an invoice that carries the customization and profile identifiers of Peppol BIS Billing 3.0 and a PDF attachment held in memory, then read the attachment back.

**Setup:** `laravel-rust-ubl-invoice` or `laravel-rust-ubl-invoice-core`.

**Code:**

```rust
use laravel_rust_ubl_invoice::{
    AccountingParty, AdditionalDocumentReference, Address, Attachment, ClassifiedTaxCategory,
    Country, EASCode, FinancialInstitutionBranch, Generator, Invoice, InvoiceLine, Item,
    LegalEntity, LegalMonetaryTotal, Party, PartyTaxScheme, PayeeFinancialAccount, PaymentMeans,
    Price, Reader, TaxCategory, TaxScheme, TaxSubTotal, TaxTotal, UNCL4461, UNCL5305, UblDate,
    UblError, UnitCode,
};

pub fn build_invoice_with_pdf(pdf_bytes: &[u8]) -> Result<String, UblError> {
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
            TaxTotal::new().with_tax_amount(21).add_tax_sub_total(
                TaxSubTotal::new()
                    .with_taxable_amount(100)
                    .with_tax_amount(21)
                    .with_tax_category(
                        TaxCategory::new()
                            .with_id(UNCL5305::STANDARD_RATE)
                            .with_id_attributes(Vec::new())
                            .with_percent(21)
                            .with_tax_scheme(vat.clone()),
                    ),
            ),
        )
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
                .with_item(
                    Item::new()
                        .with_name("Platform subscription")
                        .with_classified_tax_category(
                            ClassifiedTaxCategory::new()
                                .with_id(UNCL5305::STANDARD_RATE)
                                .with_percent(21)
                                .with_tax_scheme(vat),
                        ),
                )
                .with_price(Price::new().with_price_amount(100)),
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

**How it works:**

- `Attachment::from_bytes` encodes the PDF where it is; no file is read from disk. `decoded_bytes` gives the bytes back after reading.
- The amounts are integers here. An amount with cents comes from its digits: `Decimal::parse("19.99")`.
- `with_id_attributes(Vec::new())` leaves the `schemeID` and `schemeName` attributes off the tax category's `cbc:ID`.
- The party's tax scheme must have a scheme, and an invoice line an item. The generator refuses the document otherwise, with an error that names the element.

## Recipe 2: A credit note for an earlier invoice

**Goal:** Issue a credit note of type `381` that names the invoice it credits, through `BillingReference` and `InvoiceDocumentReference`.

**Code:**

```rust
use laravel_rust_ubl_invoice::{
    AccountingParty, BillingReference, CreditNote, CreditNoteLine, Generator,
    InvoiceDocumentReference, InvoiceTypeCode, Item, LegalMonetaryTotal, Party, Price, Reader,
    TaxCategory, TaxScheme, TaxSubTotal, TaxTotal, UNCL5305, UblDate, UblError,
};

pub fn build_credit_note(credit_note_id: &str, original_invoice_id: &str) -> Result<String, UblError> {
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
            TaxTotal::new().with_tax_amount(21).add_tax_sub_total(
                TaxSubTotal::new()
                    .with_taxable_amount(100)
                    .with_tax_amount(21)
                    .with_tax_category(
                        TaxCategory::new()
                            .with_id(UNCL5305::STANDARD_RATE)
                            .with_id_attributes(Vec::new())
                            .with_percent(21)
                            .with_tax_scheme(vat),
                    ),
            ),
        )
        .with_legal_monetary_total(
            LegalMonetaryTotal::new()
                .with_line_extension_amount(100)
                .with_tax_exclusive_amount(100)
                .with_tax_inclusive_amount(121)
                .with_payable_amount(121),
        )
        .with_credit_note_lines(vec![
            CreditNoteLine::new()
                .with_id("1")
                .with_credited_quantity(1)
                .with_line_extension_amount(100)
                .with_item(Item::new().with_name("Credited subscription"))
                .with_price(Price::new().with_price_amount(100)),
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

**Pitfalls:**

- `InvoiceDocumentReference` needs its original invoice ID; the generator refuses it otherwise.
- A credit note has no `cbc:DueDate` in the UBL 2.1 schema, so the generator leaves a due date out. Give the payment date on the `PaymentMeans`.
- A self-billed credit note takes the type code `InvoiceTypeCode::SELF_BILLING_CREDIT_NOTE` (`261`).

## Recipe 3: Validate uploaded UBL XML in Laravel

**Goal:** Validate an uploaded XML string with `UblXmlRule`, then parse it through the `UblInvoiceService` of the container.

**Setup:** `UblInvoiceServiceProvider` is registered in `Application::configure()`.

**Code:**

```rust
use laravel::Application;
use laravel::validation::{Rule, Rules};
use laravel_rust_ubl_invoice::{
    ReaderLimits, UblDocumentKind, UblError, UblInvoiceConfig, UblInvoiceService,
    UblInvoiceServiceProvider, UblXmlRule,
};
use serde_json::{Map, Value};

pub async fn ingest_invoice(payload: &Map<String, Value>) -> Result<String, UblError> {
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
    let xml = payload["ubl_xml"].as_str().expect("the rule required it");
    let invoice = service.parse_invoice(xml)?;
    Ok(invoice.id().unwrap_or_default().to_owned())
}

```

**How it works:** `UblXmlRule` and `UblInvoiceService` both refuse a `<!DOCTYPE>` declaration, an unknown entity, a document over the limits, a value that is not of its type, and another kind of root element (a `CreditNote` sent to an invoice endpoint). The rule's limits and the service's limits are set separately: keep them the same. File attachments are off by default in the adapter, and the service never reads a path from a document.

## Recipe 4: Classify a parse error

**Goal:** Map `UblError` variants to a short answer for a user or a log.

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
        Err(UblError::XmlParse(_)) => "rejected: malformed XML or a value of the wrong type",
        Err(_) => "rejected: other UBL error",
    }
}

```

No error carries the text of the document: `XmlParse` names the element and the reason (`cbc:IssueDate is not a date`), so the message is safe to log. The other variants name the limit or the kind.
