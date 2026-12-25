//! Security and resource-bound tests for untrusted XML parsing and generation.

use laravel_rust_ubl_invoice_core::{
    AccountingParty, AdditionalDocumentReference, Attachment, Decimal, Generator, GeneratorConfig, Invoice,
    InvoiceLine, Item, LegalMonetaryTotal, LimitKind, MAX_NAMESPACE_DECLARATIONS, Party, Price, Reader,
    ReaderLimits, Schema, TaxCategory, TaxScheme, TaxSubTotal, TaxTotal, UblDate, UblDocument, UblError,
    base64,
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
    const DEFAULT: &str = "xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:Invoice-2\"";
    const CBC: &str = "xmlns:cbc=\"urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2\"";
    // The declarations of the root count as text: the name and the value of each, without the quotes.
    let declared = DEFAULT.len() + CBC.len() - 4;
    let limit = declared + 32;
    let reader = Reader::with_limits(ReaderLimits::new().with_max_text_bytes(limit));
    let document = |note: &str| format!("<Invoice {DEFAULT} {CBC}><cbc:Note>{note}</cbc:Note></Invoice>");
    reader
        .parse(&document(&"A".repeat(30)))
        .expect("the declarations and a short note are within the limit");
    let err = reader
        .parse(&document(&"A".repeat(100)))
        .expect_err("oversized text must fail");
    assert!(
        matches!(
            err,
            UblError::LimitExceeded {
                kind: LimitKind::MaxTextBytes,
                limit: found
            } if found == limit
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
            // A line of a string with a `\` at its end starts without its whitespace: the space
            // before an attribute is written out here.
            "<Invoice xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:Invoice-2\" \
             xmlns:cbc=\"urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2\"> \
             <cbc:ID>INV-1</cbc:ID> \
             <cac:LegalMonetaryTotal xmlns:cac=\"urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2\"> \
             <cbc:PayableAmount>12.50secret</cbc:PayableAmount> \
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

const ROOT: &str = "<Invoice xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:Invoice-2\"";

/// An invoice with `inner` as the children of its root.
fn invoice_with(inner: &str) -> String {
    format!(
        "{ROOT} xmlns:cbc=\"urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2\" \
         xmlns:cac=\"urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2\">{inner}</Invoice>"
    )
}

/// `count` namespace declarations, ` xmlns:p1="urn:p1"` and so on.
fn declarations(count: usize) -> String {
    (1..=count).map(|i| format!(" xmlns:p{i}=\"urn:p{i}\"")).collect()
}

/// A wrapper element that stays open, with the default namespace and 63 more declarations: 64
/// attributes, the most one element may have.
fn wrapper_open() -> String {
    format!("<cac:InvoicePeriod xmlns=\"urn:x\"{}>", declarations(63))
}

/// A document with `wrappers` such wrappers open inside each other and `inner` in the innermost.
/// Three give the most declarations in scope: the root's 64 and three times 64.
fn declared_in_scope(wrappers: usize, inner: &str) -> String {
    let mut xml = format!(
        "{ROOT} xmlns:cbc=\"urn:cbc\" xmlns:cac=\"urn:cac\"{}>",
        declarations(61)
    );
    for _ in 0..wrappers {
        xml.push_str(&wrapper_open());
    }
    xml.push_str(inner);
    for _ in 0..wrappers {
        xml.push_str("</cac:InvoicePeriod>");
    }
    xml.push_str("</Invoice>");
    xml
}

/// Namespace declarations are attributes of their element, and the declarations in scope at one time
/// are capped, so that a lookup of a namespace walks at most that many bindings. Their number in the
/// document is not capped: a library may declare a namespace again on every element.
#[test]
fn namespace_declarations_are_attributes_and_are_capped() {
    // 64 attributes, the default namespace among them: the most one element may have.
    Reader::new()
        .parse(&format!("{ROOT}{}/>", declarations(63)))
        .expect("64 attributes on one element");
    // One declaration more is one attribute more.
    let err = Reader::new()
        .parse(&format!("{ROOT}{}/>", declarations(64)))
        .expect_err("65 attributes on one element");
    assert!(
        matches!(
            err,
            UblError::LimitExceeded {
                kind: LimitKind::MaxAttributesPerElement,
                limit: 64
            }
        ),
        "got {err:?}"
    );
    // More than the cap on one element is that cap, not an unknown prefix.
    let err = Reader::new()
        .parse(&format!("{ROOT}{}/>", declarations(300)))
        .expect_err("300 declarations on one element");
    assert!(
        matches!(
            err,
            UblError::LimitExceeded {
                kind: LimitKind::MaxNamespaceDeclarations,
                limit: MAX_NAMESPACE_DECLARATIONS
            }
        ),
        "got {err:?}"
    );

    // 256 in scope: the root's 64 and three wrappers with 64 each.
    Reader::new()
        .parse(&declared_in_scope(3, "<cbc:Note/>"))
        .expect("256 declarations in scope");
    // One declaration more, on a note inside them: 257.
    let err = Reader::new()
        .parse(&declared_in_scope(3, "<cbc:Note xmlns:n=\"urn:n\"/>"))
        .expect_err("257 declarations in scope");
    assert!(
        matches!(
            err,
            UblError::LimitExceeded {
                kind: LimitKind::MaxNamespaceDeclarations,
                limit: MAX_NAMESPACE_DECLARATIONS
            }
        ),
        "got {err:?}"
    );
    // The declarations of an element leave the scope when it closes: after the three wrappers a
    // note may declare 64 again.
    let after = declared_in_scope(3, "").replace(
        "</Invoice>",
        &format!("<cbc:Note{}/></Invoice>", declarations(63)),
    );
    Reader::new()
        .parse(&after)
        .expect("64 declarations after the wrappers closed");

    // The document may declare more than the cap in all: 1,000 lines with a declaration on every
    // element, never more than three in scope.
    let line = format!(
        "<cac:InvoiceLine xmlns:cac=\"{cac}\"><cbc:ID xmlns:cbc=\"{cbc}\">1</cbc:ID>\
         <cbc:LineExtensionAmount xmlns:cbc=\"{cbc}\" currencyID=\"EUR\">1.00</cbc:LineExtensionAmount>\
         <cac:Item xmlns:cac=\"{cac}\"><cbc:Name xmlns:cbc=\"{cbc}\">Advisory hours</cbc:Name></cac:Item>\
         </cac:InvoiceLine>",
        cac = Schema::CAC_NS,
        cbc = Schema::CBC_NS
    );
    let xml = invoice_with(&line.repeat(1_000));
    let UblDocument::Invoice(invoice) = Reader::new()
        .parse(&xml)
        .expect("1,000 lines with a declaration on every element")
    else {
        panic!("not an invoice");
    };
    let lines = invoice.invoice_lines().expect("the lines");
    assert_eq!(lines.len(), 1_000);
    assert_eq!(lines[999].id(), Some("1"));
    assert_eq!(
        lines[999].item().and_then(|item| item.name()),
        Some("Advisory hours")
    );
}

/// The time to read grows with the size of the document when its names are looked up through the
/// most declarations the limits allow in scope: ten times the elements take less than forty times as
/// long.
#[test]
fn reading_time_grows_with_declarations() {
    let attributes = (1..=61).map(|i| format!(" p{i}=\"x\"")).collect::<String>();
    let document = |notes: usize| declared_in_scope(3, &format!("<cbc:Note{attributes}/>").repeat(notes));
    let read = |notes: usize| {
        let xml = document(notes);
        let start = std::time::Instant::now();
        std::hint::black_box(Reader::new().parse(&xml).expect("the document is read"));
        start.elapsed()
    };
    read(500);
    let small = read(1_000);
    let large = read(10_000);
    assert!(
        large.as_secs_f64() < 40.0 * small.as_secs_f64(),
        "ten times the elements took {large:?} against {small:?}"
    );
}

/// A document whose namespace names are long: two declarations of 4 MB, the same name or two that
/// differ in their last byte, and elements with 32 attributes in each of the two namespaces. Two
/// namespaces are compared by what they are and never by the bytes of their names: 200 of these
/// elements cost under a second over the declarations alone, where a comparison of the bytes for
/// every pair of attributes cost 17 seconds, and ten times the elements take less than forty times
/// as long.
#[test]
fn reading_time_does_not_depend_on_the_length_of_a_namespace_name() {
    const CBC: &str = "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2";
    let name = "a".repeat(4 * 1024 * 1024);
    let attributes = (1..=32)
        .map(|i| format!(" p:a{i}=\"x\" q:b{i}=\"x\""))
        .collect::<String>();
    let element = format!("<cbc:Note{attributes}/>");
    for (p, q) in [("a", "a"), ("a", "b")] {
        let document = |elements: usize| {
            format!(
                "{ROOT} xmlns:cbc=\"{CBC}\" xmlns:p=\"urn:x:{name}{p}\" xmlns:q=\"urn:x:{name}{q}\">{element}\
                 {}</Invoice>",
                element.repeat(elements)
            )
        };
        let read = |elements: usize| {
            let xml = document(elements);
            assert!(xml.len() < 10 * 1024 * 1024, "{} bytes", xml.len());
            let start = std::time::Instant::now();
            std::hint::black_box(Reader::new().parse(&xml).expect("the document is read"));
            start.elapsed()
        };
        // The declarations alone, and 200 elements more.
        let alone = read(0);
        let heavy = read(200);
        assert!(
            heavy.saturating_sub(alone) < std::time::Duration::from_secs(1),
            "200 elements with 64 attributes in namespaces of 4 MB took {heavy:?} against {alone:?} for the declarations alone"
        );
        let small = read(100);
        let large = read(1_000);
        assert!(
            large.as_secs_f64() < 40.0 * small.as_secs_f64(),
            "ten times the elements took {large:?} against {small:?}"
        );
    }
}

/// A character reference and a CDATA section outside the root element are markup, which is allowed
/// only inside it. A comment, a processing instruction and plain whitespace are allowed there.
#[test]
fn reference_and_cdata_outside_the_root_are_refused() {
    let document = Generator::invoice(
        &Invoice::new()
            .with_id("INV-1")
            .with_issue_date(UblDate::from_ymd(2026, 1, 15).expect("a date"))
            .with_accounting_supplier_party(
                AccountingParty::new().with_party(Party::new().with_name("Acme Example BV")),
            )
            .with_accounting_customer_party(
                AccountingParty::new().with_party(Party::new().with_name("Beta Example NV")),
            )
            .with_legal_monetary_total(LegalMonetaryTotal::new().with_payable_amount(121))
            .with_invoice_lines(vec![
                InvoiceLine::new()
                    .with_id("1")
                    .with_line_extension_amount(121)
                    .with_item(Item::new().with_name("Advisory hours")),
            ]),
        "EUR",
    )
    .expect("written");
    let end = document.trim_end();
    for trailing in ["&#32;", "&#65;", "<![CDATA[ ]]>"] {
        let err = Reader::new()
            .parse(&format!("{end}{trailing}"))
            .expect_err("markup after the root");
        let message = err.to_string();
        assert!(
            message.starts_with("XML parse error: the document has content outside the root element (byte"),
            "got {message}"
        );
    }
    for allowed in [" ", "\n", "<!-- a comment -->", "<?pi data?>"] {
        Reader::new()
            .parse(&format!("{end}{allowed}"))
            .expect("allowed after the root");
    }
}

/// A character reference holds digits only. `&#+65;` and `&#x+41;` are refused in text as in an
/// attribute value.
#[test]
fn character_references_hold_digits_only() {
    for (reference, text) in [("&#65;", "A"), ("&#x41;", "A"), ("&#x2b;", "+"), ("&#43;", "+")] {
        let xml = invoice_with(&format!("<cbc:ID a=\"x\">{reference}</cbc:ID>"));
        let UblDocument::Invoice(invoice) = Reader::new().parse(&xml).expect("a reference of digits") else {
            panic!("{reference}: not an invoice");
        };
        assert_eq!(invoice.id(), Some(text), "{reference}");
    }
    for reference in [
        "&#+65;",
        "&#x+41;",
        "&#;",
        "&#x;",
        "&#xG;",
        "&#xZ;",
        "&#X41;",
        "&#999999999;",
    ] {
        let xml = invoice_with(&format!("<cbc:ID>{reference}</cbc:ID>"));
        let err = Reader::new().parse(&xml).expect_err("not of the form");
        // Not of the form of a character reference is not an entity either, and the offset is named.
        assert!(
            err.to_string().starts_with(
                "XML parse error: the document holds a character reference that is not valid (byte "
            ),
            "{reference}: got {err}"
        );
        let xml = format!("{ROOT} a=\"{reference}\"/>");
        let err = Reader::new()
            .parse(&xml)
            .expect_err("not of the form in an attribute");
        assert!(
            err.to_string().starts_with("XML parse error: "),
            "{reference} in an attribute: got {err}"
        );
    }
    // Without the semicolon it is not a reference at all: the parser refuses the document.
    let err = Reader::new()
        .parse(&invoice_with("<cbc:ID>&#65</cbc:ID>"))
        .expect_err("no semicolon");
    assert!(
        err.to_string()
            .starts_with("XML parse error: ill-formed XML (byte "),
        "got {err}"
    );
}

/// A parse error names the byte offset, also for one found in an attribute or a namespace.
#[test]
fn parse_errors_name_a_byte_offset() {
    for (xml, reason) in [
        (format!("{ROOT} a==\"1\"/>"), "malformed attribute"),
        (
            format!("{ROOT} a=\"&#+65;\"/>"),
            "malformed entity or character reference",
        ),
        (
            invoice_with("<cbc:ID x:y=\"1\">INV-1</cbc:ID>"),
            "the document uses a namespace prefix that is not declared",
        ),
        (
            format!("{ROOT}><x:cbc/>"),
            "the document uses a namespace prefix that is not declared",
        ),
        (
            invoice_with("<cbc:ID>text</cbc:ID>")
                .trim_end_matches("</Invoice>")
                .to_owned(),
            "the document ends inside an element",
        ),
        (
            invoice_with("<cbc:ID>&secret;</cbc:ID>"),
            "the document holds a reference to an entity that is not defined",
        ),
        (
            invoice_with("<cbc:ID>&#xZ;</cbc:ID>"),
            "the document holds a character reference that is not valid",
        ),
        (
            invoice_with("<cbc:ID a=\"&#xB;\">INV-1</cbc:ID>"),
            "the document holds a character that XML 1.0 does not allow",
        ),
    ] {
        let err = Reader::new().parse(&xml).expect_err("malformed");
        let UblError::XmlParse(message) = err else {
            panic!("{reason}: got {err:?}");
        };
        let Some((before, after)) = message.rsplit_once(" (byte ") else {
            panic!("{reason}: no offset in {message}");
        };
        assert!(before.starts_with(reason), "{reason}: got {message}");
        let offset: usize = after
            .strip_suffix(')')
            .and_then(|offset| offset.parse().ok())
            .unwrap_or_else(|| panic!("{reason}: no offset in {message}"));
        assert!(
            offset > 0 && offset <= xml.len(),
            "{reason}: offset {offset} in {message}"
        );
    }
}

/// `cbc:ChargeIndicator` is a boolean of XML Schema, and the schema requires it. PHP reads only the
/// text `true` as a charge, so `1` and ` true ` become discounts there, and an absent one too.
#[test]
fn charge_indicator_is_a_boolean_of_xml_schema() {
    let charge = |indicator: &str| {
        invoice_with(&format!(
            "<cac:AllowanceCharge><cbc:ChargeIndicator>{indicator}</cbc:ChargeIndicator>\
             <cbc:Amount currencyID=\"EUR\">5.00</cbc:Amount></cac:AllowanceCharge>"
        ))
    };
    let charges = |xml: &str| {
        let UblDocument::Invoice(invoice) = Reader::new().parse(xml).expect("the document is read") else {
            panic!("not an invoice");
        };
        invoice
            .allowance_charges()
            .expect("the allowance charges")
            .to_vec()
    };
    for (indicator, is_charge) in [
        ("true", true),
        ("1", true),
        (" true ", true),
        ("\ntrue\t", true),
        ("false", false),
        ("0", false),
        (" false ", false),
    ] {
        let charges = charges(&charge(indicator));
        assert_eq!(charges.len(), 1, "{indicator:?}");
        assert_eq!(charges[0].is_charge_indicator(), is_charge, "{indicator:?}");
    }
    for (xml, message) in [
        (charge("yes"), "cbc:ChargeIndicator is not true or false"),
        (charge("TRUE"), "cbc:ChargeIndicator is not true or false"),
        // XML whitespace only is trimmed: a no-break space before `true` is other text.
        (charge("\u{a0}true"), "cbc:ChargeIndicator is not true or false"),
        (
            invoice_with("<cbc:InvoiceTypeCode>\u{a0}380</cbc:InvoiceTypeCode>"),
            "cbc:InvoiceTypeCode is not a whole number",
        ),
        (charge(""), "cac:AllowanceCharge has no cbc:ChargeIndicator"),
        (charge(" "), "cac:AllowanceCharge has no cbc:ChargeIndicator"),
        (
            invoice_with(
                "<cac:AllowanceCharge><cbc:Amount currencyID=\"EUR\">5.00</cbc:Amount></cac:AllowanceCharge>",
            ),
            "cac:AllowanceCharge has no cbc:ChargeIndicator",
        ),
        (
            invoice_with(
                "<cac:AllowanceCharge><cbc:ChargeIndicator/>\
                 <cbc:Amount currencyID=\"EUR\">5.00</cbc:Amount></cac:AllowanceCharge>",
            ),
            "cac:AllowanceCharge has no cbc:ChargeIndicator",
        ),
    ] {
        let err = Reader::new().parse(&xml).expect_err("refused");
        assert!(
            err.to_string()
                .starts_with(&format!("XML parse error: {message}")),
            "got {err}"
        );
    }
}

/// A document in a tax currency has two `cac:TaxTotal`, and nothing in UBL says which comes first:
/// of more than one, the first whose amount is in the document currency is `tax_total()`, and
/// otherwise the first. PHP keeps the first, whatever its currency.
#[test]
fn tax_total_is_the_one_in_the_document_currency() {
    let total = |currency: &str, amount: &str| {
        format!(
            "<cac:TaxTotal><cbc:TaxAmount currencyID=\"{currency}\">{amount}</cbc:TaxAmount></cac:TaxTotal>"
        )
    };
    let amount = |xml: &str| {
        let UblDocument::Invoice(invoice) = Reader::new().parse(xml).expect("the document is read") else {
            panic!("not an invoice");
        };
        invoice.tax_total().and_then(|total| total.tax_amount()).cloned()
    };
    // The document currency is EUR, which `invoice_with` does not say: a total without a currency
    // or in another one is the first.
    assert_eq!(
        amount(&invoice_with(&total("SEK", "230.00"))),
        Decimal::parse("230.00").ok()
    );
    let two = invoice_with(&format!("{}{}", total("SEK", "230.00"), total("USD", "23.00")));
    assert_eq!(amount(&two), Decimal::parse("230.00").ok());
    // With the document currency in the document, the total in it is the one, in either order.
    let in_eur = |totals: &str| {
        invoice_with(&format!(
            "<cbc:DocumentCurrencyCode>EUR</cbc:DocumentCurrencyCode>{totals}"
        ))
    };
    assert_eq!(
        amount(&in_eur(&format!(
            "{}{}",
            total("SEK", "230.00"),
            total("EUR", "21.00")
        ))),
        Decimal::parse("21.00").ok()
    );
    assert_eq!(
        amount(&in_eur(&format!(
            "{}{}",
            total("EUR", "21.00"),
            total("SEK", "230.00")
        ))),
        Decimal::parse("21.00").ok()
    );
    // One total only is the one, whatever its currency.
    assert_eq!(
        amount(&in_eur(&total("SEK", "230.00"))),
        Decimal::parse("230.00").ok()
    );
    // UBL allows two totals in one currency: the first in the document currency is the one.
    assert_eq!(
        amount(&in_eur(&format!(
            "{}{}",
            total("EUR", "21.00"),
            total("EUR", "5.00")
        ))),
        Decimal::parse("21.00").ok()
    );
    // Without a document currency, a total without `currencyID` is no match: the first is the one.
    let plain = "<cac:TaxTotal><cbc:TaxAmount>5.00</cbc:TaxAmount></cac:TaxTotal>";
    assert_eq!(
        amount(&invoice_with(&format!("{}{}", total("EUR", "21.00"), plain))),
        Decimal::parse("21.00").ok()
    );
}
