//! Integration tests for the Laravel for Rust adapter (`UblInvoiceServiceProvider`,
//! `UblInvoiceConfig`, `UblInvoiceService`, and `UblXmlRule`).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use laravel::Application;
use laravel::validation::{Rule, Rules, ValidationError};
use laravel_rust_ubl_invoice::{
    AccountingParty, AdditionalDocumentReference, Attachment, CreditNote, CreditNoteLine, DebitNote,
    DebitNoteLine, Invoice, InvoiceLine, Item, LegalMonetaryTotal, Party, Price, Reader, ReaderLimits,
    UblDate, UblDocumentKind, UblError, UblInvoiceConfig, UblInvoiceService, UblInvoiceServiceProvider,
    UblXmlRule,
};
use serde_json::{Map, Value, json};

fn json_map(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(obj) => obj,
        other => panic!("expected JSON object, got {other}"),
    }
}

fn sample_invoice() -> Invoice {
    Invoice::new()
        .with_id("INV-ADAPTER-01")
        .with_issue_date(UblDate::from_ymd(2026, 1, 15).unwrap())
        .with_accounting_supplier_party(
            AccountingParty::new().with_party(Party::new().with_name("Acme Example BV")),
        )
        .with_accounting_customer_party(
            AccountingParty::new().with_party(Party::new().with_name("Beta Example NV")),
        )
        .with_legal_monetary_total(LegalMonetaryTotal::new().with_payable_amount(121.0))
        .with_invoice_lines(vec![
            InvoiceLine::new()
                .with_id("1")
                .with_invoiced_quantity(1.0)
                .with_line_extension_amount(100.0)
                .with_item(Item::new().with_name("Service"))
                .with_price(Price::new().with_price_amount(100.0)),
        ])
}

#[tokio::test]
async fn service_provider_registers_config_service_and_reader() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(UblInvoiceServiceProvider);
        })
        .with_config(|config, _| {
            let section = config.section_mut::<UblInvoiceConfig>();
            section.default_currency = "USD".to_owned();
            section.max_depth = 32;
        })
        .create();

    let service = app.resolve::<UblInvoiceService>().await;
    assert_eq!(service.config().default_currency, "USD");
    assert!(!service.config().allow_file_attachments);
    assert_eq!(service.reader().limits().max_depth, 32);

    let xml = service.invoice(&sample_invoice()).expect("generate invoice");
    assert!(xml.contains("currencyID=\"USD\""));
    let parsed = service.parse_invoice(&xml).expect("parse invoice");
    assert_eq!(parsed.id(), Some("INV-ADAPTER-01"));

    let reader = app.resolve::<Reader>().await;
    assert_eq!(reader.limits().max_depth, 32);
    assert_eq!(reader.parse_invoice(&xml).unwrap().id(), Some("INV-ADAPTER-01"));
}

#[test]
fn adapter_disables_file_attachments_by_default() {
    let service = UblInvoiceService::new(UblInvoiceConfig::default());
    let inv = sample_invoice().add_additional_document_reference(
        AdditionalDocumentReference::new()
            .with_id("DOC-1")
            .with_attachment(Attachment::new().with_file_path("/etc/hosts")),
    );
    let err = service
        .invoice(&inv)
        .expect_err("file attachments must be disabled by default in adapter");
    assert!(matches!(err, UblError::FileAttachmentsDisabled));
}

#[test]
fn service_generates_and_parses_credit_and_debit_notes() {
    let service = UblInvoiceService::new(UblInvoiceConfig::default());

    let cn = CreditNote::new()
        .with_id("CN-ADAPTER-01")
        .with_issue_date(UblDate::from_ymd(2026, 1, 20).unwrap())
        .with_accounting_supplier_party(
            AccountingParty::new().with_party(Party::new().with_name("Acme Example BV")),
        )
        .with_accounting_customer_party(
            AccountingParty::new().with_party(Party::new().with_name("Beta Example NV")),
        )
        .with_legal_monetary_total(LegalMonetaryTotal::new().with_payable_amount(50.0))
        .with_credit_note_lines(vec![
            CreditNoteLine::new()
                .with_id("1")
                .with_credited_quantity(1.0)
                .with_line_extension_amount(50.0)
                .with_item(Item::new().with_name("Refund"))
                .with_price(Price::new().with_price_amount(50.0)),
        ]);

    let cn_xml = service.credit_note(&cn).expect("generate credit note");
    assert_eq!(
        service.parse_credit_note(&cn_xml).unwrap().header().id(),
        Some("CN-ADAPTER-01")
    );

    let dn = DebitNote::new()
        .with_id("DN-ADAPTER-01")
        .with_issue_date(UblDate::from_ymd(2026, 1, 21).unwrap())
        .with_accounting_supplier_party(
            AccountingParty::new().with_party(Party::new().with_name("Acme Example BV")),
        )
        .with_accounting_customer_party(
            AccountingParty::new().with_party(Party::new().with_name("Beta Example NV")),
        )
        .with_legal_monetary_total(LegalMonetaryTotal::new().with_payable_amount(25.0))
        .with_debit_note_lines(vec![
            DebitNoteLine::new()
                .with_id("1")
                .with_debited_quantity(1.0)
                .with_line_extension_amount(25.0)
                .with_item(Item::new().with_name("Fee"))
                .with_price(Price::new().with_price_amount(25.0)),
        ]);

    let dn_xml = service
        .debit_note_with_currency(&dn, "USD")
        .expect("generate debit note");
    assert!(dn_xml.contains("currencyID=\"USD\""));
    assert_eq!(
        service.parse_debit_note(&dn_xml).unwrap().header().id(),
        Some("DN-ADAPTER-01")
    );
}

#[tokio::test]
async fn ubl_xml_rule_accepts_valid_and_rejects_xxe_and_wrong_kind() {
    let service = UblInvoiceService::new(UblInvoiceConfig::default());
    let valid_invoice_xml = service.invoice(&sample_invoice()).unwrap();

    let invoice_rules = Rules::new().field(
        "xml",
        [
            Rule::required(),
            UblXmlRule::new().kind(UblDocumentKind::Invoice).into(),
        ],
    );
    assert!(
        invoice_rules
            .validate(&json_map(json!({ "xml": valid_invoice_xml })))
            .await
            .is_ok()
    );

    let credit_note_rules = Rules::new().field(
        "xml",
        [Rule::from(
            UblXmlRule::new()
                .kind(UblDocumentKind::CreditNote)
                .message("Invalid credit note in :attribute."),
        )],
    );
    let Err(ValidationError::Invalid(errs)) = credit_note_rules
        .validate(&json_map(json!({ "xml": valid_invoice_xml })))
        .await
    else {
        panic!("expected validation error for wrong document kind");
    };
    assert_eq!(errs.errors()["xml"], ["Invalid credit note in xml."]);

    let xxe = r#"<?xml version="1.0"?><!DOCTYPE x [<!ENTITY a "b">]><Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"/>"#;
    let xxe_rules = Rules::new().field(
        "xml",
        [Rule::from(
            UblXmlRule::new().limits(ReaderLimits::new().with_max_xml_bytes(64 * 1024)),
        )],
    );
    assert!(
        xxe_rules
            .validate(&json_map(json!({ "xml": xxe })))
            .await
            .is_err()
    );
}
