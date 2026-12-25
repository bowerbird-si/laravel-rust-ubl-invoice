//! Unit and integration edge-case tests for `laravel-rust-ubl-invoice-core`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::thread;

use laravel_rust_ubl_invoice_core::{
    AccountingParty, Attachment, ClassifiedTaxCategory, CreditNote, CreditNoteLine, DebitNote, DebitNoteLine,
    Generator, Invoice, InvoiceLine, Item, LegalMonetaryTotal, Party, Price, Reader, TaxCategory, UblDate,
    UblError, UblTime,
};

fn minimal_invoice(id: &str) -> Invoice {
    Invoice::new()
        .with_id(id)
        .with_issue_date(UblDate::from_ymd(2026, 1, 15).unwrap())
        .with_accounting_supplier_party(
            AccountingParty::new().with_party(Party::new().with_name("Acme Example BV")),
        )
        .with_accounting_customer_party(
            AccountingParty::new().with_party(Party::new().with_name("Beta Example NV")),
        )
        .with_legal_monetary_total(LegalMonetaryTotal::new().with_payable_amount(100))
        .with_invoice_lines(vec![
            InvoiceLine::new()
                .with_id("1")
                .with_invoiced_quantity(1)
                .with_line_extension_amount(100)
                .with_item(Item::new().with_name("Service"))
                .with_price(Price::new().with_price_amount(100)),
        ])
}

#[test]
fn generator_is_thread_safe_across_concurrent_currencies() {
    let currencies = ["EUR", "USD", "GBP", "CHF", "SEK", "NOK", "DKK", "PLN"];
    let handles: Vec<_> = currencies
        .iter()
        .map(|&cur| {
            thread::spawn(move || {
                let inv = minimal_invoice(&format!("INV-{cur}"));
                for _ in 0..25 {
                    let xml = Generator::invoice(&inv, cur).expect("generate");
                    assert!(xml.contains(&format!("currencyID=\"{cur}\"")));
                }
            })
        })
        .collect();
    for h in handles {
        h.join().expect("thread join");
    }
}

#[test]
fn typed_reader_methods_enforce_document_kind() {
    let inv_xml = Generator::invoice(&minimal_invoice("INV-1"), "EUR").unwrap();
    let cn = CreditNote::new()
        .with_id("CN-1")
        .with_issue_date(UblDate::from_ymd(2026, 1, 15).unwrap())
        .with_accounting_supplier_party(
            AccountingParty::new().with_party(Party::new().with_name("Acme Example BV")),
        )
        .with_accounting_customer_party(
            AccountingParty::new().with_party(Party::new().with_name("Beta Example NV")),
        )
        .with_legal_monetary_total(LegalMonetaryTotal::new().with_payable_amount(10))
        .with_credit_note_lines(vec![
            CreditNoteLine::new()
                .with_id("1")
                .with_credited_quantity(1)
                .with_line_extension_amount(10)
                .with_item(Item::new().with_name("Item"))
                .with_price(Price::new().with_price_amount(10)),
        ]);
    let cn_xml = Generator::credit_note(&cn, "EUR").unwrap();

    let dn = DebitNote::new()
        .with_id("DN-1")
        .with_issue_date(UblDate::from_ymd(2026, 1, 15).unwrap())
        .with_accounting_supplier_party(
            AccountingParty::new().with_party(Party::new().with_name("Acme Example BV")),
        )
        .with_accounting_customer_party(
            AccountingParty::new().with_party(Party::new().with_name("Beta Example NV")),
        )
        .with_legal_monetary_total(LegalMonetaryTotal::new().with_payable_amount(10))
        .with_debit_note_lines(vec![
            DebitNoteLine::new()
                .with_id("1")
                .with_debited_quantity(1)
                .with_line_extension_amount(10)
                .with_item(Item::new().with_name("Item"))
                .with_price(Price::new().with_price_amount(10)),
        ]);
    let dn_xml = Generator::debit_note(&dn, "EUR").unwrap();

    let reader = Reader::new();
    assert_eq!(reader.parse_invoice(&inv_xml).unwrap().id(), Some("INV-1"));
    assert_eq!(
        reader.parse_credit_note(&cn_xml).unwrap().header().id(),
        Some("CN-1")
    );
    assert_eq!(
        reader.parse_debit_note(&dn_xml).unwrap().header().id(),
        Some("DN-1")
    );

    assert!(matches!(
        reader.parse_invoice(&cn_xml),
        Err(UblError::UnexpectedDocumentKind {
            expected: "Invoice",
            actual: "CreditNote"
        })
    ));
    assert!(matches!(
        reader.parse_credit_note(&dn_xml),
        Err(UblError::UnexpectedDocumentKind {
            expected: "CreditNote",
            actual: "DebitNote"
        })
    ));
    assert!(matches!(
        reader.parse_debit_note(&inv_xml),
        Err(UblError::UnexpectedDocumentKind {
            expected: "DebitNote",
            actual: "Invoice"
        })
    ));
}

#[test]
fn tax_category_auto_derives_standard_and_zero_ids() {
    let tc_std = TaxCategory::new().with_percent(21);
    assert_eq!(tc_std.id(), Some("S"));
    let tc_zero = TaxCategory::new().with_percent(0);
    assert_eq!(tc_zero.id(), Some("Z"));
    let tc_zero_id = TaxCategory::new().with_id("0").with_percent(6);
    assert_eq!(tc_zero_id.id(), Some("S"));

    let ctc_std = ClassifiedTaxCategory::new().with_percent(12);
    assert_eq!(ctc_std.id(), Some("S"));
    let ctc_zero = ClassifiedTaxCategory::new().with_percent(0);
    assert_eq!(ctc_zero.id(), Some("Z"));
}

#[test]
fn ubl_date_and_time_validation_and_diff() {
    assert_eq!(
        UblDate::parse("2024-02-29").unwrap(),
        UblDate::from_ymd(2024, 2, 29).unwrap()
    );
    assert!(UblDate::from_ymd(2026, 2, 29).is_err());
    assert!(UblDate::parse("not-a-date").is_err());

    let d1 = UblDate::from_ymd(2026, 1, 25).unwrap();
    let d2 = UblDate::from_ymd(2026, 2, 5).unwrap();
    assert_eq!(d1.days_until(d2), 11);
    assert_eq!(
        d2.days_until(d1),
        11,
        "the order of the two dates does not matter"
    );
    // PHP's interval of the same two dates leaves 1 day after four whole months.
    assert_eq!(
        UblDate::from_ymd(2026, 2, 28)
            .unwrap()
            .days_until(UblDate::from_ymd(2026, 7, 1).unwrap()),
        123
    );
    assert_eq!(
        UblDate::from_ymd(2000, 1, 1)
            .unwrap()
            .days_until(UblDate::from_ymd(2001, 1, 1).unwrap()),
        366,
        "2000 is a leap year"
    );
    assert_eq!(
        UblDate::from_ymd(1900, 1, 1)
            .unwrap()
            .days_until(UblDate::from_ymd(1901, 1, 1).unwrap()),
        365,
        "1900 is not"
    );
    assert_eq!(
        UblDate::from_ymd(1969, 12, 31)
            .unwrap()
            .days_until(UblDate::from_ymd(1970, 1, 1).unwrap()),
        1
    );

    assert_eq!(
        UblTime::parse("09:05:03+01:00").unwrap(),
        UblTime::from_hms(9, 5, 3).unwrap()
    );
    assert!(UblTime::from_hms(24, 0, 0).is_err());
    assert!(UblTime::parse("bad").is_err());
}

#[test]
fn attachment_mime_detection_handles_magic_and_extensions() {
    assert_eq!(
        Attachment::detect_mime_type(Path::new("doc.bin"), b"%PDF-1.7"),
        "application/pdf"
    );
    assert_eq!(
        Attachment::detect_mime_type(Path::new("img.bin"), b"\x89PNG\r\n\x1a\n"),
        "image/png"
    );
    assert_eq!(
        Attachment::detect_mime_type(Path::new("sheet.xlsx"), b"data"),
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    );
    assert_eq!(
        Attachment::detect_mime_type(Path::new("notes.txt"), b"hello"),
        "text/plain"
    );
    assert_eq!(
        Attachment::detect_mime_type(Path::new("unknown"), b"raw"),
        "application/octet-stream"
    );
}
