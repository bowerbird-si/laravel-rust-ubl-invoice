//! PHP parity conformance test suite against `conformance/fixtures/*.json`.
//!
//! With `UBL_CONFORMANCE_DIR` set, the `generated_*` tests compare every case of that directory with
//! PHP's answers there and report the differences instead of failing (see `common`).

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::path::PathBuf;

use common::{
    QuietPanics, Report, Verdict, compare_dumps, compare_read, compare_write, dump_document,
    first_difference, fixtures_dir, generated, load_fixture, same_xml, write_case,
};
use laravel_rust_ubl_invoice_core::{
    AccountingParty, Attachment, BillingReference, ClassifiedTaxCategory, Decimal, EASCode, ICDCode, Invoice,
    InvoiceDocumentReference, InvoiceLine, InvoicePeriod, InvoiceTypeCode, LegalMonetaryTotal,
    NumberFormatter, OrderLineReference, Party, PartyTaxScheme, Reader, Schema, SettlementPeriod,
    TaxCategory, TaxSubTotal, TaxTotal, UNCL4461, UNCL5305, UblDate, UblDocument, UblError, UnitCode,
    VatExemptionCode,
};
use serde_json::Value;

#[test]
fn codelist_constants_match_php_fixtures() {
    let fixture = load_fixture("codelists.json");
    let cases = fixture["cases"].as_array().expect("cases array");
    assert_eq!(cases.len(), 8);

    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let cls = case["input"]["class"].as_str().expect("class");
        let expected = case["expected"]["constants"]
            .as_object()
            .unwrap_or_else(|| panic!("case {id}: missing constants"));

        match cls {
            "Schema" => {
                let actual = [
                    ("CAC", Schema::CAC),
                    ("CBC", Schema::CBC),
                    ("CREDITNOTE", Schema::CREDITNOTE),
                    ("DEBITNOTE", Schema::DEBITNOTE),
                    ("INVOICE", Schema::INVOICE),
                ];
                assert_eq!(actual.len(), expected.len(), "case {id}: constant count mismatch");
                for (k, v) in actual {
                    assert_eq!(expected[k].as_str(), Some(v), "case {id}: Schema::{k}");
                }
            }
            "InvoiceTypeCode" => {
                assert_eq!(
                    InvoiceTypeCode::ALL.len(),
                    expected.len(),
                    "case {id}: constant count mismatch"
                );
                for &(k, v) in InvoiceTypeCode::ALL {
                    assert_eq!(
                        expected[k].as_i64(),
                        Some(i64::from(v)),
                        "case {id}: InvoiceTypeCode::{k}"
                    );
                }
            }
            "UNCL5305" => verify_str_codelist(id, UNCL5305::ALL, expected),
            "UNCL4461" => verify_str_codelist(id, UNCL4461::ALL, expected),
            "UnitCode" => verify_str_codelist(id, UnitCode::ALL, expected),
            "EASCode" => verify_str_codelist(id, EASCode::ALL, expected),
            "ICDCode" => verify_str_codelist(id, ICDCode::ALL, expected),
            "VatExemptionCode" => verify_str_codelist(id, VatExemptionCode::ALL, expected),
            other => panic!("case {id}: unexpected codelist class {other}"),
        }
    }
}

fn verify_str_codelist(case_id: &str, actual: &[(&str, &str)], expected: &serde_json::Map<String, Value>) {
    assert_eq!(
        actual.len(),
        expected.len(),
        "case {case_id}: constant count mismatch"
    );
    for &(k, v) in actual {
        assert_eq!(
            expected.get(k).and_then(Value::as_str),
            Some(v),
            "case {case_id}: mismatch for {k}"
        );
    }
}

/// Where PHP prints the digits of its binary float, as the port gives the same number: the decimal
/// it was written with. Measured with PHP 8.5; the fixture holds PHP's text.
const PHP_FLOAT_ARTEFACTS: &[(&str, &str)] = &[
    ("nf-float-double-digits", "100000000000000000000000.00"),
    ("nf-float-seventeen-places", "0.10000000000000000"),
    ("nf-float-tiny-without-scale", "0.000015"),
    ("nf-float-large-without-scale", "100000000000000000000000"),
    ("nf-float-fourteen-digits", "3.14159265358979"),
    ("nf-float-sum-noise", "0.30000000000000004"),
];

#[test]
fn number_formatter_matches_php_fixtures() {
    let fixture = load_fixture("number_formatter.json");
    let cases = fixture["cases"].as_array().expect("cases array");
    assert_eq!(cases.len(), 27);

    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let input = &case["input"];
        // An integer keeps its digits; a float comes through `from_f64`.
        let number = match (
            input["number"].as_i64(),
            input["number"].as_u64(),
            input["number"].as_f64(),
        ) {
            (Some(integer), _, _) => Decimal::from(integer),
            (None, Some(integer), _) => Decimal::from(integer),
            (_, _, Some(float)) => Decimal::from_f64(float).expect("finite number"),
            _ => panic!("case {id}: no number"),
        };
        let decimals = input["decimals"].as_i64().map(|decimals| decimals as i32);
        let dec_sep = input["decimal_separator"].as_str().unwrap_or(".");
        let thou_sep = input["thousands_separator"].as_str().unwrap_or("");

        let actual = NumberFormatter::format(&number, decimals, dec_sep, thou_sep);
        let expected = match PHP_FLOAT_ARTEFACTS.iter().find(|(artefact, _)| *artefact == id) {
            Some((_, exact)) => *exact,
            None => case["expected"]["value"].as_str().expect("expected value"),
        };
        assert_eq!(actual, expected, "case {id}: formatted output mismatch");
    }
}

#[test]
fn decimal_matches_the_reference_model() {
    let fixture = load_fixture("decimal.json");
    let cases = fixture["cases"].as_array().expect("cases array");
    assert_eq!(cases.len(), 77);

    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let op = case["op"].as_str().expect("op");
        let input = &case["input"];
        let (status, value) = match op {
            "decimal.parse" => match Decimal::parse(input["text"].as_str().expect("text")) {
                Ok(decimal) => ("ok", Value::String(decimal.to_string())),
                Err(_) => ("error", Value::Null),
            },
            "decimal.from_float" => match Decimal::from_f64(input["number"].as_f64().expect("number")) {
                Ok(decimal) => ("ok", Value::String(decimal.to_string())),
                Err(_) => ("error", Value::Null),
            },
            "decimal.format" => match Decimal::parse(input["text"].as_str().expect("text")) {
                Ok(decimal) => (
                    "ok",
                    Value::String(NumberFormatter::format(
                        &decimal,
                        input
                            .get("decimals")
                            .and_then(Value::as_i64)
                            .map(|decimals| decimals as i32),
                        input["decimal_separator"].as_str().unwrap_or("."),
                        input["thousands_separator"].as_str().unwrap_or(""),
                    )),
                ),
                Err(_) => ("error", Value::Null),
            },
            "decimal.compare" => {
                let texts = [input["a"].as_str(), input["b"].as_str()];
                match texts.map(|text| Decimal::parse(text.expect("a decimal"))) {
                    [Ok(a), Ok(b)] => (
                        "ok",
                        Value::from(match a.cmp(&b) {
                            std::cmp::Ordering::Less => -1,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        }),
                    ),
                    _ => ("error", Value::Null),
                }
            }
            other => panic!("case {id}: unexpected op {other}"),
        };
        assert_eq!(status, expected_status(case, id), "case {id}: status");
        if status == "ok" {
            assert_eq!(value, case["expected"]["value"], "case {id}: value");
        }
    }
}

fn expected_status<'a>(case: &'a Value, id: &str) -> &'a str {
    case["expected"]["status"]
        .as_str()
        .unwrap_or_else(|| panic!("case {id}: expected status"))
}

#[test]
fn validation_rules_match_php_fixtures() {
    let fixture = load_fixture("validation.json");
    let cases = fixture["cases"].as_array().expect("cases array");
    assert_eq!(cases.len(), 22);

    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let op = case["op"].as_str().expect("op");
        let input = &case["input"];
        let expected_msg = case["expected"]["message"]
            .as_str()
            .unwrap_or_else(|| panic!("case {id}: expected error message"));

        let res = match op {
            "validate.invoice" => {
                let omit = input["omit"].as_str().expect("omit");
                let mut inv = Invoice::new();
                if omit != "id" {
                    inv = inv.with_id("INV-1");
                }
                if omit != "issue_date" {
                    inv = inv.with_issue_date(UblDate::from_ymd(2026, 1, 15).unwrap());
                }
                if omit == "invoice_type_code" {
                    inv = inv.without_invoice_type_code();
                }
                if omit != "accounting_supplier_party" {
                    inv = inv.with_accounting_supplier_party(
                        AccountingParty::new().with_party(Party::new().with_name("Acme Example BV")),
                    );
                }
                if omit != "accounting_customer_party" {
                    inv = inv.with_accounting_customer_party(
                        AccountingParty::new().with_party(Party::new().with_name("Beta Example NV")),
                    );
                }
                if omit != "invoice_lines" {
                    inv = inv
                        .with_invoice_lines(vec![InvoiceLine::new().with_id("1").with_invoiced_quantity(1)]);
                }
                if omit != "legal_monetary_total" {
                    inv = inv.with_legal_monetary_total(LegalMonetaryTotal::new());
                }
                inv.validate()
            }
            "validate.attachment" => {
                let kind = input["kind"].as_str().expect("kind");
                let att = match kind {
                    "empty" => Attachment::new(),
                    "base64_no_mime" => {
                        Attachment::new().with_base64_content("SGVsbG8=", Some("hello.txt".to_owned()), None)
                    }
                    "missing_file" => {
                        Attachment::new().with_file_path("/nonexistent/ubl-conformance-missing-file.pdf")
                    }
                    other => panic!("case {id}: unknown attachment kind {other}"),
                };
                att.validate()
            }
            "validate.billing_reference" => BillingReference::new().validate(),
            "validate.invoice_document_reference" => InvoiceDocumentReference::new().validate(),
            "validate.invoice_period" => InvoicePeriod::new().validate(),
            "validate.order_line_reference" => OrderLineReference::new().validate(),
            "validate.party_tax_scheme" => PartyTaxScheme::new().validate(),
            "validate.settlement_period" => SettlementPeriod::new().validate(),
            "validate.tax_category" => TaxCategory::new().validate(),
            "validate.classified_tax_category" => ClassifiedTaxCategory::new().validate(),
            "validate.tax_subtotal" => {
                let omit = input["omit"].as_str().expect("omit");
                let mut st = TaxSubTotal::new();
                if omit != "taxable_amount" {
                    st = st.with_taxable_amount(100);
                }
                if omit != "tax_amount" {
                    st = st.with_tax_amount(21);
                }
                if omit != "tax_category" {
                    st = st.with_tax_category(TaxCategory::new().with_id("S"));
                }
                st.validate()
            }
            "validate.tax_total" => TaxTotal::new().validate(),
            other => panic!("case {id}: unexpected op {other}"),
        };

        let err = res.expect_err(&format!("case {id}: expected validation error"));
        assert_eq!(
            err.to_string(),
            expected_msg,
            "case {id}: validation error message mismatch"
        );
    }
}

#[test]
fn write_xml_matches_php_fixtures() {
    let fixture = load_fixture("write.json");
    let cases = fixture["cases"].as_array().expect("cases array");
    assert_eq!(cases.len(), 46);
    let assets_dir = fixtures_dir().join("assets");
    let case_by_id = |id: &str| {
        cases
            .iter()
            .find(|case| case["id"] == id)
            .unwrap_or_else(|| panic!("case {id}"))
    };
    let write = |case: &Value| write_case(case["op"].as_str().expect("op"), &case["input"], &assets_dir);

    // What PHP writes and the UBL 2.1 schema refuses, or that XML 1.0 forbids: the port refuses it.
    const PAYMENT_TERMS_IN_USD: &str = "write-payment-terms-amount-usd";
    const CLASSIFIED_REASON_ONLY: &str = "write-classified-tax-exemption-reason-only";

    let refused: &[(&str, &str)] = &[
        (
            "write-character-xml-forbids",
            "cbc:Note contains a character XML 1.0 does not allow (U+000B)",
        ),
        (
            "write-attachment-invalid-base64",
            "invalid base64 data: base64 input length must be a multiple of 4",
        ),
        ("write-address-line-without-text", "Missing AddressLine Line"),
        (
            "write-contract-reference-without-id",
            "Missing ContractDocumentReference ID",
        ),
        ("write-order-reference-without-id", "Missing OrderReference ID"),
        ("write-party-tax-scheme-without-scheme", "Missing TaxScheme"),
        (
            "write-tax-category-without-scheme",
            "Missing taxcategory taxscheme",
        ),
        (
            "write-xml-escaping-and-edge-cases",
            "Missing taxcategory taxscheme",
        ),
        (
            "write-additional-item-property-without-name",
            "Missing AdditionalItemProperty Name",
        ),
        ("write-invoice-line-without-item", "Missing InvoiceLine Item"),
        (
            "write-invoice-en16931-peppol-full",
            "AccountingSupplierParty has no SupplierAssignedAccountID in UBL 2.1; the customer party has",
        ),
        (
            "write-debit-note-line-with-order-line-reference",
            "DebitNoteLine has no OrderLineReference in UBL 2.1; an invoice line and a credit note line have",
        ),
        (
            "write-debit-note-line-with-period",
            "DebitNoteLine has no InvoicePeriod in UBL 2.1; an invoice line and a credit note line have",
        ),
        // Under the delivery location too, the schema requires the line of an address line.
        (
            "write-delivery-location-line-without-text",
            "Missing AddressLine Line",
        ),
        // An identifier has no list attributes in the schema; PHP writes them.
        (
            "write-attribute-not-in-schema",
            "cbc:ID has no attribute listID in UBL 2.1",
        ),
        // A document without a line: the schema requires at least one, and PHP writes it.
        (
            "write-invoice-without-lines",
            "Invoice has no line; the UBL 2.1 schema requires at least one cac:InvoiceLine",
        ),
        (
            "write-credit-note-without-lines",
            "CreditNote has no line; the UBL 2.1 schema requires at least one cac:CreditNoteLine",
        ),
        (
            "write-debit-note-without-lines",
            "DebitNote has no line; the UBL 2.1 schema requires at least one cac:DebitNoteLine",
        ),
    ];
    for (id, message) in refused {
        let case = case_by_id(id);
        assert_eq!(
            case["expected"]["status"].as_str(),
            Some("ok"),
            "case {id}: PHP wrote the document"
        );
        assert_eq!(write(case).expect_err(id).to_string(), *message, "case {id}");
    }

    for case in cases {
        let id = case["id"].as_str().expect("case id");
        if refused.iter().any(|(refused, _)| *refused == id)
            || matches!(id, PAYMENT_TERMS_IN_USD | CLASSIFIED_REASON_ONLY)
        {
            continue;
        }
        assert_eq!(
            case["expected"]["status"].as_str(),
            Some("ok"),
            "case {id}: PHP wrote the document"
        );
        let php = case["expected"]["xml"].as_str().expect("expected xml");
        let actual = write(case).unwrap_or_else(|error| panic!("case {id}: generate failed: {error}"));
        assert!(
            same_xml(php, &actual),
            "case {id}: {}",
            first_difference(php, &actual)
        );
    }

    // The amount of the payment terms carries the currency of the call. PHP writes `EUR` there
    // whatever the currency, on an invoice whose other amounts are in USD.
    let case = case_by_id(PAYMENT_TERMS_IN_USD);
    let php = case["expected"]["xml"].as_str().expect("expected xml");
    let in_eur = "<cbc:Amount currencyID=\"EUR\">50.00</cbc:Amount>";
    assert!(php.contains(in_eur), "PHP writes the amount with EUR");
    let php = php.replace(in_eur, "<cbc:Amount currencyID=\"USD\">50.00</cbc:Amount>");
    let actual = write(case).unwrap_or_else(|error| panic!("case {PAYMENT_TERMS_IN_USD}: {error}"));
    assert!(
        same_xml(&php, &actual),
        "{PAYMENT_TERMS_IN_USD}: {}",
        first_difference(&php, &actual)
    );

    // A classified tax category writes a reason that has no code. PHP leaves the reason out.
    let case = case_by_id(CLASSIFIED_REASON_ONLY);
    let php = case["expected"]["xml"].as_str().expect("expected xml");
    let reason = "<cbc:TaxExemptionReason>Reverse charge</cbc:TaxExemptionReason>";
    assert!(!php.contains(reason), "PHP leaves the reason out");
    let actual = write(case).unwrap_or_else(|error| panic!("case {CLASSIFIED_REASON_ONLY}: {error}"));
    assert!(actual.contains(reason), "the port writes the reason");
    let without_it = actual
        .lines()
        .filter(|line| !line.contains(reason))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        same_xml(php, &without_it),
        "{CLASSIFIED_REASON_ONLY}: {}",
        first_difference(php, &without_it)
    );

    // PHP's Peppol example puts the supplier's account ID on the supplier party, where the schema has
    // no place for it, and gives the legal form's language an attribute the schema does not declare.
    // Without the first and with the second under the name of the schema (`languageID`), the port
    // writes the same document, with the references in the order of the schema, where PHP writes the
    // contract before the despatch reference.
    let full = case_by_id("write-invoice-en16931-peppol-full");
    let mut input = full["input"].clone();
    let supplier = input["document"]["accounting_supplier_party"]
        .as_object_mut()
        .expect("the supplier party");
    supplier.remove("supplier_assigned_account_id");
    supplier["party"]["legal_entity"]["company_legal_form_attributes"] =
        serde_json::json!({ "languageID": "en" });
    let php = full["expected"]["xml"].as_str().expect("expected xml");
    let php = php
        .lines()
        .filter(|line| !line.contains("<cbc:SupplierAssignedAccountID>"))
        .map(|line| line.replace(" lang=\"en\"", " languageID=\"en\""))
        .collect::<Vec<_>>()
        .join("\n");
    let actual = write_case("write.invoice", &input, &assets_dir).unwrap();
    assert!(
        same_xml(&php, &actual),
        "the full invoice: {}",
        first_difference(&php, &actual)
    );
    let references = [
        "cac:DespatchDocumentReference",
        "cac:ReceiptDocumentReference",
        "cac:OriginatorDocumentReference",
        "cac:ContractDocumentReference",
        "cac:AdditionalDocumentReference",
        "cac:ProjectReference",
    ];
    let positions: Vec<usize> = references
        .iter()
        .filter(|tag| php.contains(&format!(" <{tag}>")))
        .map(|tag| {
            actual
                .find(&format!(" <{tag}>"))
                .unwrap_or_else(|| panic!("{tag} is written"))
        })
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "the references follow the UBL 2.1 schema: {positions:?}"
    );
}

#[test]
fn read_xml_matches_php_fixtures() {
    let fixture = load_fixture("read.json");
    let cases = fixture["cases"].as_array().expect("cases array");
    assert_eq!(cases.len(), 80);
    let reader = Reader::new();

    // What PHP reads and the port refuses: a DOCTYPE, another encoding than UTF-8, more depth than
    // the limit allows, and text that is not of the type the schema gives the element, where PHP
    // reads the start of the text or rolls a date over.
    let refused: &[(&str, &str)] = &[
        ("read-doctype", "XML DOCTYPE and DTD declarations are disallowed"),
        (
            "read-declaration-latin-one",
            "unsupported XML version or encoding: only XML 1.0 in UTF-8 is read",
        ),
        (
            "read-depth-seventy",
            "safety limit exceeded: maximum XML element nesting depth (limit 64)",
        ),
        // No whitespace between the parts of the declaration: XML 1.0 requires it, libxml does not.
        (
            "read-declaration-without-space",
            "XML parse error: malformed XML declaration (byte 54)",
        ),
        (
            "read-copy-indicator-yes",
            "XML parse error: cbc:CopyIndicator is not true or false",
        ),
        (
            "read-charge-indicator-yes",
            "XML parse error: cbc:ChargeIndicator is not true or false",
        ),
        (
            "read-charge-indicator-absent",
            "XML parse error: cac:AllowanceCharge has no cbc:ChargeIndicator, which the UBL 2.1 schema requires",
        ),
        (
            "read-issue-date-impossible",
            "XML parse error: cbc:IssueDate is not a date",
        ),
        (
            "read-issue-date-unpadded",
            "XML parse error: cbc:IssueDate is not a date",
        ),
        (
            "read-issue-date-words",
            "XML parse error: cbc:IssueDate is not a date",
        ),
        (
            "read-issue-time-unpadded",
            "XML parse error: cbc:IssueTime is not a time",
        ),
        (
            "read-issue-time-midnight",
            "XML parse error: cbc:IssueTime is not a time",
        ),
        (
            "read-type-code-with-letters",
            "XML parse error: cbc:InvoiceTypeCode is not a whole number",
        ),
        (
            "read-amount-with-letters",
            "XML parse error: cbc:LineExtensionAmount is not a decimal number",
        ),
        (
            "read-amount-exponent",
            "XML parse error: cbc:LineExtensionAmount is not a decimal number",
        ),
        (
            "read-amount-comma",
            "XML parse error: cbc:LineExtensionAmount is not a decimal number",
        ),
    ];
    // What both refuse.
    let both_refuse = [
        "read-cdata-end-in-content",
        "read-undefined-entity",
        "read-declaration-not-first",
        "read-declaration-other-version",
        "read-empty-document",
        "read-space-only-document",
        "read-plain-text",
        "read-lower-case-root",
        "read-other-root",
        "read-text-after-root",
        "read-two-roots",
        "read-undeclared-prefix",
        // What XML 1.0 requires, which the reader checks itself; libxml refuses each of these.
        "read-empty-namespace-prefix",
        "read-xml-in-another-case",
        "read-xmlns-prefix-in-a-name",
        "read-no-whitespace-between-attributes",
        "read-markup-in-attribute-value",
        "read-reference-after-the-root",
        "read-forbidden-character-in-comment",
        "read-double-hyphen-in-comment",
        "read-namespace-name-with-a-space",
        "read-namespace-name-with-a-newline",
        "read-attributes-one-expanded-name",
    ];

    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let xml = case
            .get("xml")
            .and_then(Value::as_str)
            .or_else(|| case["input"]["xml"].as_str())
            .unwrap_or_else(|| panic!("case {id}: missing xml"));
        let expected = &case["expected"];

        if let Some((_, message)) = refused.iter().find(|(refused, _)| *refused == id) {
            assert_eq!(
                expected["status"].as_str(),
                Some("ok"),
                "case {id}: PHP read the document"
            );
            assert_eq!(
                reader.parse(xml).expect_err(id).to_string(),
                *message,
                "case {id}: the port refuses the document"
            );
            continue;
        }
        if both_refuse.contains(&id) {
            assert_eq!(
                expected["status"].as_str(),
                Some("error"),
                "case {id}: PHP refused the document"
            );
            assert!(
                reader.parse(xml).is_err(),
                "case {id}: the port refuses the document too"
            );
            continue;
        }

        let parsed = reader
            .parse(xml)
            .unwrap_or_else(|e| panic!("case {id}: reader failed: {e}"));

        if expected["status"].as_str() == Some("ok") {
            // Field by field, with every place left out where the port reads on purpose what PHP
            // does not read or reads wrong (see `common::masked`).
            let differences = compare_dumps(&dump_document(&parsed), &expected["document"]);
            match id {
                // PHP cuts a reason code with a fraction to a whole number; the port keeps the text.
                "read-reason-code-fraction" => {
                    assert_eq!(
                        differences,
                        ["/allowance_charges/0/allowance_charge_reason_code: port \"1.5\" against PHP 1"]
                    );
                }
                // Without an issue date in the document, PHP reads the current date and time, which
                // the fixture generator fixes; the port reads none.
                // PHP reads a charge only from the text `true`: `1` and ` true ` are allowances there.
                "read-charge-indicator-one" | "read-charge-indicator-spaces" => {
                    assert_eq!(
                        differences,
                        ["/allowance_charges/0/charge_indicator: port true against PHP false"]
                    );
                }
                "read-issue-date-empty" | "read-issue-date-absent" => {
                    assert_eq!(differences, ["/issue_date: port null against PHP \"2026-01-15\""]);
                }
                // The total in the tax currency comes first: PHP keeps it; the port keeps the total in the
                // document currency.
                "read-tax-currency-foreign-total-first" => {
                    assert_eq!(
                        differences,
                        [
                            "/tax_total/tax_amount: port 21.0 against PHP 230",
                            "/tax_total/tax_sub_totals: 1 against 0 items",
                        ]
                    );
                }
                // PHP keeps the last of two tax categories in a tax subtotal; the port keeps the first.
                "read-tax-subtotal-two-categories" => {
                    assert_eq!(
                        differences,
                        [
                            "/tax_total/tax_sub_totals/0/tax_category/id: port \"A\" against PHP \"S\"",
                            "/tax_total/tax_sub_totals/0/tax_category/percent: port 10.0 against PHP 21",
                        ]
                    );
                }
                // The account of a payment mandate under the name of the schema: PHP reads none there.
                "read-payment-mandate-payer-account" => {
                    assert_eq!(
                        differences,
                        [
                            "/payment_means/0/payment_mandate/payee_financial_account_id: port \"BE11111111111111\" against PHP null"
                        ]
                    );
                }
                _ => assert!(differences.is_empty(), "case {id}: {}", differences.join("; ")),
            }
        }

        match id {
            // PHP throws a TypeError when cac:TaxTotal is absent; the port reads the document.
            "read-invoice-simple" => {
                let UblDocument::Invoice(invoice) = parsed else {
                    panic!("case {id}: expected Invoice");
                };
                assert_eq!(invoice.id(), Some("INV-2026-0001"), "case {id}");
                assert_eq!(invoice.tax_total(), None, "case {id}");
                assert_eq!(invoice.issue_time(), None, "case {id}");
                assert_eq!(invoice.invoice_lines().map(<[_]>::len), Some(1), "case {id}");
            }
            // The second cac:TaxTotal of a document in a tax currency is in the tax currency. The
            // port keeps the first, as PHP does.
            "read-tax-currency-second-total" => {
                let UblDocument::Invoice(invoice) = parsed else {
                    panic!("case {id}: expected Invoice");
                };
                let amount = Decimal::parse("21.00").unwrap();
                assert_eq!(
                    invoice.tax_total().and_then(|total| total.tax_amount()),
                    Some(&amount),
                    "case {id}"
                );
            }
            // Two totals in the document currency: the first is the one, as in PHP.
            "read-tax-totals-one-currency" => {
                let UblDocument::Invoice(invoice) = parsed else {
                    panic!("case {id}: expected Invoice");
                };
                let amount = Decimal::parse("5.00").unwrap();
                assert_eq!(
                    invoice.tax_total().and_then(|total| total.tax_amount()),
                    Some(&amount),
                    "case {id}"
                );
            }
            // libxml refuses these and the port reads them: `xml:space` with another value than
            // default or preserve, and a processing instruction whose target begins with xml in
            // another way than xml-stylesheet and xml-model (Migrating from PHP, "Reading").
            "read-xml-space-value" | "read-instruction-target-xmlversion" => {
                let UblDocument::Invoice(invoice) = parsed else {
                    panic!("case {id}: expected Invoice");
                };
                assert_eq!(invoice.id(), Some("INV-2026-0001"), "case {id}");
                assert_eq!(invoice.invoice_lines().map(<[_]>::len), Some(1), "case {id}");
            }
            // PHP throws a TypeError for two cac:OrderReference; the port keeps the first.
            "read-order-reference-twice" => {
                let UblDocument::Invoice(invoice) = parsed else {
                    panic!("case {id}: expected Invoice");
                };
                assert_eq!(
                    invoice.order_reference().and_then(|reference| reference.id()),
                    Some("A"),
                    "case {id}"
                );
            }
            // PHP fails on a DebitNote that has cac:RequestedMonetaryTotal; the port reads it.
            "read-debit-note-simple" | "read-debit-note-with-tax" => {
                let UblDocument::DebitNote(note) = parsed else {
                    panic!("case {id}: expected DebitNote");
                };
                let payable = Decimal::parse("90.75").unwrap();
                assert_eq!(
                    note.header()
                        .legal_monetary_total()
                        .and_then(|total| total.payable_amount()),
                    Some(&payable),
                    "case {id}"
                );
                let lines = note.debit_note_lines().expect("debit note lines");
                assert_eq!(lines.len(), 1, "case {id}");
                assert_eq!(lines[0].unit_code(), Some("C62"), "case {id}");
            }
            _ => {}
        }
    }

    // What the port reads where PHP's reader drops or wraps it.
    let case = |id: &str| {
        let case = cases.iter().find(|case| case["id"] == id).expect(id);
        let xml = case
            .get("xml")
            .and_then(Value::as_str)
            .or_else(|| case["input"]["xml"].as_str())
            .expect("xml");
        (case, reader.parse(xml).expect("the document"))
    };

    let (_, parsed) = case("read-invoice-en16931-peppol-full");
    let UblDocument::Invoice(invoice) = parsed else {
        panic!("expected Invoice");
    };
    assert_eq!(invoice.copy_indicator(), Some(false), "CopyIndicator false");
    assert_eq!(
        invoice.project_reference().and_then(|reference| reference.id()),
        Some("PRJ-2026-01"),
        "ProjectReference"
    );
    assert_eq!(
        invoice
            .delivery()
            .and_then(|delivery| delivery.delivery_location())
            .and_then(|address| address.city_name()),
        Some("Testburg"),
        "DeliveryLocation is read as the address it holds"
    );
    assert_eq!(
        invoice
            .delivery()
            .and_then(|delivery| delivery.delivery_party())
            .and_then(|party| party.name()),
        Some("Beta Receiving Dock"),
        "DeliveryParty is read as the party it holds"
    );
    assert_eq!(
        invoice
            .accounting_supplier_party()
            .and_then(|party| party.accounting_contact())
            .and_then(|contact| contact.name()),
        Some("Accounts Receivable"),
        "AccountingContact is read as the contact it holds"
    );
    assert_eq!(
        invoice
            .accounting_supplier_party()
            .and_then(|party| party.party())
            .and_then(|party| party.contact())
            .and_then(|contact| contact.id()),
        Some("CONT-SUP-1"),
        "the ID of a contact"
    );
    assert_eq!(
        invoice
            .invoice_lines()
            .and_then(|lines| lines.first())
            .and_then(|line| line.item())
            .map(|item| item.additional_item_properties().len()),
        Some(2),
        "AdditionalItemProperty is read as what it holds"
    );
    assert_eq!(
        invoice
            .legal_monetary_total()
            .and_then(|total| total.payable_rounding_amount()),
        Some(&Decimal::ZERO),
        "PayableRoundingAmount is read from its own element, where PHP reads PayableAmount"
    );
    assert_eq!(invoice.additional_document_references().len(), 3);
    assert_eq!(invoice.payment_means().map(<[_]>::len), Some(2));

    let (_, parsed) = case("read-ubl20-commodity-code-and-tax-currency");
    let UblDocument::Invoice(invoice) = parsed else {
        panic!("expected Invoice");
    };
    assert_eq!(invoice.copy_indicator(), Some(true), "CopyIndicator true");
    assert_eq!(
        invoice
            .legal_monetary_total()
            .and_then(|total| total.payable_rounding_amount()),
        Some(&Decimal::parse("0.05").unwrap()),
        "PayableRoundingAmount"
    );
    assert_eq!(
        invoice
            .payee_party()
            .and_then(|payee| payee.party_legal_entity_company_scheme_id()),
        Some("0208"),
        "the scheme of the payee's company ID"
    );
    let line = invoice
        .invoice_lines()
        .and_then(|lines| lines.first())
        .expect("line 0");
    // The unit of a quantity is an attribute in UBL 2.1; PHP reads only a `cbc:UnitCode` child.
    assert_eq!(line.unit_code(), Some("H87"), "unitCode attribute");
    assert_eq!(
        line.unit_code_list_id(),
        Some("UNECERec20"),
        "unitCodeListID attribute"
    );
    let classification = line
        .item()
        .and_then(|item| item.commodity_classification())
        .expect("classification");
    assert_eq!(
        classification.item_classification_code(),
        Some("43211500"),
        "CommodityCode fallback"
    );
    assert_eq!(classification.item_classification_list_id(), Some("UNSPSC"));
    assert_eq!(classification.item_classification_list_version_id(), Some("14.0"));
}

// --- Many generated cases (see `common`) ---

fn report_line(report: &mut Option<Report>, fields: &[&str]) {
    if let Some(report) = report {
        report.line(fields);
    }
}

#[test]
fn generated_number_formatter_matches_php() {
    let Some((_, cases, fixtures)) = generated("number_formatter") else {
        return;
    };
    let mut report = Report::open();
    for case in &cases {
        let id = case["id"].as_str().unwrap_or("");
        let input = &case["input"];
        let expected = fixtures
            .get(id)
            .and_then(|fixture| fixture["expected"]["value"].as_str())
            .unwrap_or("");
        // An integer in the case is an integer in PHP too; only a float goes through `from_f64`.
        let number = match (
            input["number"].as_i64(),
            input["number"].as_u64(),
            input["number"].as_f64(),
        ) {
            (Some(integer), _, _) => Ok(Decimal::from(integer)),
            (None, Some(integer), _) => Ok(Decimal::from(integer)),
            (_, _, Some(float)) => Decimal::from_f64(float),
            _ => Err(UblError::InvalidNumber),
        };
        let verdict = match number {
            Ok(value) => {
                let actual = NumberFormatter::format(
                    &value,
                    input["decimals"].as_i64().map(|decimals| decimals as i32),
                    input["decimal_separator"].as_str().unwrap_or("."),
                    input["thousands_separator"].as_str().unwrap_or(""),
                );
                if actual == expected {
                    Verdict::same()
                } else {
                    Verdict::new(
                        "differ",
                        format!("{input} gives PHP {expected} and the port {actual}"),
                    )
                }
            }
            Err(error) => Verdict::new("port-error", format!("{error}")),
        };
        report_line(&mut report, &["number", id, verdict.name, &verdict.detail]);
    }
}

#[test]
fn generated_write_matches_php() {
    let Some((dir, cases, fixtures)) = generated("write") else {
        return;
    };
    let Some(mut report) = Report::open() else {
        return;
    };
    let _quiet = QuietPanics::new();
    let assets_dir = dir.join("fixtures").join("assets");
    let out_dir = std::env::var_os("UBL_CONFORMANCE_OUT").map(PathBuf::from);
    for case in &cases {
        let op = case["op"].as_str().unwrap_or("");
        let Some(fixture) = fixtures.get(case["id"].as_str().unwrap_or("")) else {
            continue;
        };
        if !op.starts_with("write.") {
            continue;
        }
        let verdict = compare_write(case, &fixture["expected"], &assets_dir);
        if let Some(out_dir) = &out_dir
            && let Ok(xml) = write_case(op, &case["input"], &assets_dir)
        {
            std::fs::write(
                out_dir.join(format!("{}.xml", case["id"].as_str().unwrap_or("case"))),
                xml,
            )
            .expect("write the document");
        }
        report.line(&[
            "write",
            case["id"].as_str().unwrap_or(""),
            case["notes"].as_str().unwrap_or(""),
            verdict.name,
            &verdict.detail,
        ]);
    }
}

#[test]
fn generated_read_matches_php() {
    let Some((_, cases, fixtures)) = generated("read") else {
        return;
    };
    let Some(mut report) = Report::open() else {
        return;
    };
    for case in &cases {
        let Some(fixture) = fixtures.get(case["id"].as_str().unwrap_or("")) else {
            continue;
        };
        let xml = match case["op"].as_str().unwrap_or("") {
            "read.raw_xml" => case["input"]["xml"].as_str().unwrap_or(""),
            // The document PHP wrote for the write case of the same id. PHP wrote none when its
            // generator refused the case.
            "read.from_write_case" => match fixture["xml"].as_str() {
                Some(xml) if !xml.is_empty() => xml,
                _ => continue,
            },
            _ => continue,
        };
        let verdict = compare_read(xml, &fixture["expected"]);
        report.line(&[
            "read",
            case["id"].as_str().unwrap_or(""),
            case["notes"].as_str().unwrap_or(""),
            verdict.name,
            &verdict.detail,
        ]);
    }
}
