//! Security and resource-bound tests for untrusted XML parsing and generation.

use laravel_rust_ubl_invoice_core::{
    AccountingParty, AdditionalDocumentReference, Attachment, Decimal, Generator, GeneratorConfig, Invoice,
    InvoiceLine, Item, LegalMonetaryTotal, LimitKind, Party, Price, Reader, ReaderLimits, TaxCategory,
    TaxScheme, TaxSubTotal, TaxTotal, UblDate, UblError, base64,
};

#[test]
fn rejects_xxe_doctype_and_external_entity() {
    let xxe = r#"<?xml version="1.0"?>
<!DOCTYPE foo [
  <!ENTITY xxe SYSTEM "file:///etc/passwd">
]>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
         xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
  <cbc:ID>&xxe;</cbc:ID>
</Invoice>"#;

    let err = Reader::new().parse(xxe).expect_err("XXE must be rejected");
    assert!(matches!(err, UblError::DisallowedDtd), "got {err:?}");
}

#[test]
fn rejects_billion_laughs_entity_expansion() {
    let bomb = r#"<?xml version="1.0"?>
<!DOCTYPE lolz [
  <!ENTITY lol "lol">
  <!ENTITY lol2 "&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;">
]>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
         xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
  <cbc:ID>&lol2;</cbc:ID>
</Invoice>"#;

    let err = Reader::new().parse(bomb).expect_err("DTD bomb must be rejected");
    assert!(matches!(err, UblError::DisallowedDtd), "got {err:?}");
}

#[test]
fn rejects_unknown_custom_entity_reference_without_doctype() {
    let xml = r#"<?xml version="1.0"?>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
         xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
  <cbc:ID>&secret;</cbc:ID>
</Invoice>"#;

    let err = Reader::new()
        .parse(xml)
        .expect_err("unknown entity must be rejected");
    assert!(matches!(err, UblError::XmlParse(_)), "got {err:?}");
}

#[test]
fn rejects_disallowed_control_character_reference() {
    let xml = r#"<?xml version="1.0"?>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
         xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
  <cbc:ID>&#0;</cbc:ID>
</Invoice>"#;

    let err = Reader::new()
        .parse(xml)
        .expect_err("NUL character reference must be rejected");
    assert!(matches!(err, UblError::XmlParse(_)), "got {err:?}");
}

#[test]
fn enforces_max_xml_bytes_limit() {
    let reader = Reader::with_limits(ReaderLimits::new().with_max_xml_bytes(64));
    let payload = "<Invoice xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:Invoice-2\">".repeat(4);
    let err = reader.parse(&payload).expect_err("oversized XML must fail");
    assert!(
        matches!(
            err,
            UblError::LimitExceeded {
                kind: LimitKind::MaxXmlBytes,
                limit: 64
            }
        ),
        "got {err:?}"
    );
}

#[test]
fn enforces_max_depth_limit() {
    let reader = Reader::with_limits(ReaderLimits::new().with_max_depth(8));
    let mut xml = String::from("<Invoice xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:Invoice-2\">");
    for _ in 0..15 {
        xml.push_str("<a>");
    }
    for _ in 0..15 {
        xml.push_str("</a>");
    }
    xml.push_str("</Invoice>");

    let err = reader.parse(&xml).expect_err("deep nesting must fail");
    assert!(
        matches!(
            err,
            UblError::LimitExceeded {
                kind: LimitKind::MaxDepth,
                limit: 8
            }
        ),
        "got {err:?}"
    );
}

#[test]
fn enforces_max_elements_limit() {
    let reader = Reader::with_limits(ReaderLimits::new().with_max_elements(10));
    let mut xml = String::from("<Invoice xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:Invoice-2\">");
    for _ in 0..20 {
        xml.push_str("<x/>");
    }
    xml.push_str("</Invoice>");

    let err = reader.parse(&xml).expect_err("element flood must fail");
    assert!(
        matches!(
            err,
            UblError::LimitExceeded {
                kind: LimitKind::MaxElements,
                limit: 10
            }
        ),
        "got {err:?}"
    );
}

#[test]
fn enforces_max_attributes_per_element_limit() {
    let reader = Reader::with_limits(ReaderLimits::new().with_max_attributes_per_element(4));
    let xml = r#"<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2" a="1" b="2" c="3" d="4" e="5"/>"#;
    let err = reader.parse(xml).expect_err("attribute flood must fail");
    assert!(
        matches!(
            err,
            UblError::LimitExceeded {
                kind: LimitKind::MaxAttributesPerElement,
                limit: 4
            }
        ),
        "got {err:?}"
    );
}

#[test]
fn enforces_max_text_bytes_limit() {
    let reader = Reader::with_limits(ReaderLimits::new().with_max_text_bytes(32));
    let big = "A".repeat(100);
    let xml = format!(
        "<Invoice xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:Invoice-2\" xmlns:cbc=\"urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2\"><cbc:Note>{big}</cbc:Note></Invoice>"
    );
    let err = reader.parse(&xml).expect_err("oversized text must fail");
    assert!(
        matches!(
            err,
            UblError::LimitExceeded {
                kind: LimitKind::MaxTextBytes,
                limit: 32
            }
        ),
        "got {err:?}"
    );
}

#[test]
fn rejects_invalid_utf8_and_unsupported_root() {
    let err = Reader::new()
        .parse_bytes(&[0xFF, 0xFE, 0x00])
        .expect_err("invalid UTF-8 must fail");
    assert!(matches!(err, UblError::XmlParse(_)), "got {err:?}");

    let err = Reader::new()
        .parse("<UnknownRoot/>")
        .expect_err("unsupported root must fail");
    assert!(matches!(err, UblError::UnsupportedDocument(_)), "got {err:?}");
}

#[test]
fn refuses_non_finite_floats_and_text_that_is_not_a_decimal() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(Decimal::from_f64(value), Err(UblError::InvalidNumber)));
    }
    for text in ["INF", "1e5", "12.50secret", ""] {
        let err = Decimal::parse(text).expect_err("not a decimal");
        assert!(matches!(err, UblError::InvalidDecimal));
        assert!(!err.to_string().contains("secret"), "an error repeats the text");
    }
    // An amount in a document that is not a decimal is refused, and the error names the element only.
    let err = Reader::new()
        .parse(
            "<Invoice xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:Invoice-2\"\
             xmlns:cbc=\"urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2\">\
             <cbc:ID>INV-1</cbc:ID>\
             <cac:LegalMonetaryTotal xmlns:cac=\"urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2\">\
             <cbc:PayableAmount>12.50secret</cbc:PayableAmount>\
             </cac:LegalMonetaryTotal></Invoice>",
        )
        .expect_err("not a decimal");
    assert_eq!(
        err.to_string(),
        "XML parse error: cbc:PayableAmount is not a decimal number"
    );
}

#[test]
fn generator_can_disable_and_bound_file_attachments() {
    let tmp = tempfile::NamedTempFile::new().expect("temp file");
    std::fs::write(tmp.path(), b"%PDF-1.4\n12345678901234567890\n%%EOF\n").expect("write");

    let inv = Invoice::new()
        .with_id("INV-SEC-1")
        .with_issue_date(UblDate::from_ymd(2026, 1, 15).unwrap())
        .add_additional_document_reference(
            AdditionalDocumentReference::new()
                .with_id("DOC-1")
                .with_attachment(Attachment::new().with_file_path(tmp.path())),
        )
        .with_accounting_supplier_party(
            AccountingParty::new().with_party(Party::new().with_name("Acme Example BV")),
        )
        .with_accounting_customer_party(
            AccountingParty::new().with_party(Party::new().with_name("Beta Example NV")),
        )
        .with_legal_monetary_total(LegalMonetaryTotal::new().with_payable_amount(10))
        .with_invoice_lines(vec![
            InvoiceLine::new()
                .with_id("1")
                .with_invoiced_quantity(1)
                .with_line_extension_amount(10)
                .with_item(Item::new().with_name("Service"))
                .with_price(Price::new().with_price_amount(10)),
        ]);

    let disabled = Generator::with_config(GeneratorConfig::new().with_allow_file_attachments(false));
    let err = disabled
        .generate_invoice(&inv, "EUR")
        .expect_err("file attachment should be rejected when disabled");
    assert!(matches!(err, UblError::FileAttachmentsDisabled), "got {err:?}");

    let tiny = Generator::with_config(GeneratorConfig::new().with_max_attachment_bytes(8));
    let err = tiny
        .generate_invoice(&inv, "EUR")
        .expect_err("oversized file attachment should fail");
    assert!(
        matches!(
            err,
            UblError::LimitExceeded {
                kind: LimitKind::MaxAttachmentBytes,
                limit: 8
            }
        ),
        "got {err:?}"
    );
}

#[test]
fn attachment_from_bytes_and_base64_roundtrip() {
    let raw = b"%PDF-1.4\n%%EOF\n";
    let att = Attachment::from_bytes(raw, "synthetic.pdf", "application/pdf");
    assert_eq!(att.decoded_bytes().unwrap().as_deref(), Some(raw.as_slice()));
    assert!(matches!(base64::decode("!!!"), Err(UblError::InvalidBase64(_))));
    assert!(matches!(base64::decode("abc"), Err(UblError::InvalidBase64(_))));
}

/// The time to read a document grows with its size: the same invoice with ten times the lines
/// takes less than forty times as long. A reader that looked at every line again for each line
/// would take a hundred.
#[test]
fn reading_time_grows_with_the_document() {
    const HEAD: &str = r#"<?xml version="1.0"?><Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2" xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2" xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"><cbc:ID>INV-1</cbc:ID><cbc:IssueDate>2026-01-15</cbc:IssueDate>"#;
    const LINE: &str = r#"<cac:InvoiceLine><cbc:ID>1</cbc:ID><cbc:InvoicedQuantity unitCode="H87">2</cbc:InvoicedQuantity><cbc:LineExtensionAmount currencyID="EUR">100.00</cbc:LineExtensionAmount><cac:Item><cbc:Name>Advisory hours</cbc:Name></cac:Item><cac:Price><cbc:PriceAmount currencyID="EUR">50</cbc:PriceAmount></cac:Price></cac:InvoiceLine>"#;
    const TAIL: &str = "</Invoice>";
    let document = |lines: usize| format!("{HEAD}{}{TAIL}", LINE.repeat(lines));
    let reader = Reader::with_limits(
        ReaderLimits::new()
            .with_max_elements(1_000_000)
            .with_max_xml_bytes(64 * 1024 * 1024)
            .with_max_text_bytes(64 * 1024 * 1024),
    );
    let read = |xml: &str| {
        let start = std::time::Instant::now();
        std::hint::black_box(reader.parse(xml).expect("the document is read"));
        start.elapsed()
    };
    read(&document(500));
    let small = read(&document(2_000));
    let large = read(&document(20_000));
    assert!(
        large.as_secs_f64() < 40.0 * small.as_secs_f64(),
        "ten times the lines took {:?} against {:?}",
        large,
        small
    );
}

/// What the generator refuses in an attribute list: a name that is no XML name, two with one name,
/// one the schema does not declare, and a character XML 1.0 does not allow in the value. Every
/// error names the element.
#[test]
fn attribute_errors_name_the_element() {
    let write = |attributes: Vec<(String, String)>| {
        let category = TaxCategory::new()
            .with_id("S")
            .with_id_attributes(attributes)
            .with_percent(21)
            .with_tax_scheme(TaxScheme::new().with_id("VAT"));
        let total = TaxTotal::new().with_tax_amount(21).add_tax_sub_total(
            TaxSubTotal::new()
                .with_taxable_amount(100)
                .with_tax_amount(21)
                .with_tax_category(category),
        );
        Generator::invoice(
            &Invoice::new()
                .with_id("INV-1")
                .with_issue_date(UblDate::from_ymd(2026, 1, 15).expect("a date"))
                .with_accounting_supplier_party(
                    AccountingParty::new().with_party(Party::new().with_name("Acme Example BV")),
                )
                .with_accounting_customer_party(
                    AccountingParty::new().with_party(Party::new().with_name("Beta Example NV")),
                )
                .with_tax_total(total)
                .with_legal_monetary_total(LegalMonetaryTotal::new().with_payable_amount(121))
                .with_invoice_lines(vec![
                    InvoiceLine::new()
                        .with_id("1")
                        .with_line_extension_amount(100)
                        .with_item(Item::new().with_name("Advisory hours")),
                ]),
            "EUR",
        )
    };

    // A declared attribute is written.
    let xml = write(vec![("schemeID".to_owned(), "UNCL5305".to_owned())]).expect("a declared attribute");
    assert!(xml.contains(r#"<cbc:ID schemeID="UNCL5305">S</cbc:ID>"#));

    let refused = "cbc:ID";
    for (attributes, expected) in [
        (
            vec![("a b".to_owned(), "x".to_owned())],
            "has an attribute name that is not an XML name without a prefix",
        ),
        (
            vec![("x:schemeID".to_owned(), "x".to_owned())],
            "has an attribute name that is not an XML name without a prefix",
        ),
        (
            vec![("xmlns".to_owned(), "x".to_owned())],
            "has an attribute name that is not an XML name without a prefix",
        ),
        (
            vec![
                ("schemeID".to_owned(), "a".to_owned()),
                ("schemeName".to_owned(), "b".to_owned()),
                ("schemeID".to_owned(), "c".to_owned()),
            ],
            "has two attributes with the same name",
        ),
        (
            vec![("lang".to_owned(), "en".to_owned())],
            "has no attribute lang in UBL 2.1",
        ),
        (
            vec![("schemeID".to_owned(), "a\u{0B}b".to_owned())],
            "contains a character XML 1.0 does not allow (U+000B)",
        ),
    ] {
        assert_eq!(
            write(attributes).expect_err("refused").to_string(),
            format!("{refused} {expected}")
        );
    }
}
