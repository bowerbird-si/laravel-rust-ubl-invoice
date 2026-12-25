//! PHP parity conformance test suite against `conformance/fixtures/*.json`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use laravel_rust_ubl_invoice_core::{
    AccountingParty, AdditionalDocumentReference, AdditionalItemProperty, Address, AddressLine,
    AllowanceCharge, Attachment, BillingReference, ClassifiedTaxCategory, CommodityClassification, Contact,
    ContractDocumentReference, Country, CreditNote, CreditNoteLine, DebitNote, DebitNoteLine, Decimal,
    Delivery, DespatchDocumentReference, EASCode, FinancialInstitutionBranch, Generator, ICDCode, Invoice,
    InvoiceDocumentReference, InvoiceLine, InvoicePeriod, InvoiceTypeCode, Item, LegalEntity,
    LegalMonetaryTotal, NumberFormatter, OrderLineReference, OrderReference, OriginatorDocumentReference,
    Party, PartyTaxScheme, PayeeFinancialAccount, PayeeParty, PaymentMandate, PaymentMeans, PaymentTerms,
    Price, ProjectReference, Reader, ReasonCode, ReceiptDocumentReference, Schema, SettlementPeriod,
    TaxCategory, TaxScheme, TaxSubTotal, TaxTotal, UNCL4461, UNCL5305, UblDate, UblDocument, UblTime,
    UnitCode, VatExemptionCode,
};
use serde_json::Value;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("conformance/fixtures")
}

fn load_fixture(name: &str) -> Value {
    let path = fixtures_dir().join(name);
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read fixture {}: {e}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|e| panic!("failed to parse JSON {}: {e}", path.display()))
}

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

#[test]
fn number_formatter_matches_php_fixtures() {
    let fixture = load_fixture("number_formatter.json");
    let cases = fixture["cases"].as_array().expect("cases array");
    assert_eq!(cases.len(), 13);

    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let input = &case["input"];
        let number = Decimal::from_f64(input["number"].as_f64().expect("number")).expect("finite number");
        let decimals = input["decimals"].as_u64().map(|d| d as usize);
        let dec_sep = input["decimal_separator"].as_str().unwrap_or(".");
        let thou_sep = input["thousands_separator"].as_str().unwrap_or("");
        let expected = case["expected"]["value"].as_str().expect("expected value");

        let actual = NumberFormatter::format(&number, decimals, dec_sep, thou_sep);
        assert_eq!(actual, expected, "case {id}: formatted output mismatch");
    }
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
fn write_xml_matches_php_fixtures_byte_for_byte() {
    let fixture = load_fixture("write.json");
    let cases = fixture["cases"].as_array().expect("cases array");
    assert_eq!(cases.len(), 9);
    let assets_dir = fixtures_dir().join("assets");

    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let op = case["op"].as_str().expect("op");
        let input = &case["input"];
        let currency = input["currency_id"].as_str().unwrap_or("EUR");
        let doc_json = &input["document"];
        let expected_xml = case["expected"]["xml"]
            .as_str()
            .unwrap_or_else(|| panic!("case {id}: missing expected xml"));

        let actual_xml = match op {
            "write.invoice" => {
                let inv = build_invoice_from_json(doc_json, &assets_dir);
                Generator::invoice(&inv, currency)
                    .unwrap_or_else(|e| panic!("case {id}: generate failed: {e}"))
            }
            "write.credit_note" => {
                let cn = build_credit_note_from_json(doc_json, &assets_dir);
                Generator::credit_note(&cn, currency)
                    .unwrap_or_else(|e| panic!("case {id}: generate failed: {e}"))
            }
            "write.debit_note" => {
                let dn = build_debit_note_from_json(doc_json, &assets_dir);
                Generator::debit_note(&dn, currency)
                    .unwrap_or_else(|e| panic!("case {id}: generate failed: {e}"))
            }
            other => panic!("case {id}: unexpected op {other}"),
        };

        assert_eq!(actual_xml, expected_xml, "case {id}: XML byte-for-byte mismatch");
    }
}

#[test]
fn read_xml_matches_php_fixtures_and_roundtrips() {
    let fixture = load_fixture("read.json");
    let cases = fixture["cases"].as_array().expect("cases array");
    assert_eq!(cases.len(), 8);

    let reader = Reader::new();

    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let xml = case
            .get("xml")
            .and_then(Value::as_str)
            .or_else(|| case["input"]["xml"].as_str())
            .unwrap_or_else(|| panic!("case {id}: missing xml"));

        let parsed = reader
            .parse(xml)
            .unwrap_or_else(|e| panic!("case {id}: reader failed: {e}"));

        match id {
            "read-invoice-simple" => {
                // Diverged: PHP throws TypeError when cac:TaxTotal is absent; Rust parses cleanly.
                let UblDocument::Invoice(inv) = parsed else {
                    panic!("case {id}: expected Invoice");
                };
                assert_eq!(inv.id(), Some("INV-2026-0001"), "case {id}");
                assert_eq!(inv.tax_total(), None, "case {id}");
                assert_eq!(inv.issue_time(), None, "case {id}");
                assert_eq!(inv.invoice_lines().map(<[_]>::len), Some(1), "case {id}");
            }
            "read-debit-note-simple" | "read-debit-note-with-tax" => {
                // Diverged: PHP fails on DebitNote cac:RequestedMonetaryTotal; Rust parses cleanly.
                let UblDocument::DebitNote(dn) = parsed else {
                    panic!("case {id}: expected DebitNote");
                };
                assert!(dn.header().legal_monetary_total().is_some(), "case {id}");
                assert_eq!(
                    dn.header().legal_monetary_total().unwrap().payable_amount(),
                    Some(&Decimal::parse("90.75").unwrap()),
                    "case {id}"
                );
                let lines = dn.debit_note_lines().expect("debit note lines");
                assert_eq!(lines.len(), 1, "case {id}");
                assert_eq!(
                    lines[0].debited_quantity(),
                    Some(&Decimal::parse("3").unwrap()),
                    "case {id}"
                );
                assert_eq!(lines[0].unit_code(), Some("C62"), "case {id}");
            }
            _ => {
                let expected = &case["expected"]["document"];
                assert_eq!(
                    case["expected"]["status"].as_str(),
                    Some("ok"),
                    "case {id}: expected PHP status ok"
                );
                verify_parsed_against_php(id, &parsed, expected);
            }
        }
    }
}

fn verify_parsed_against_php(id: &str, parsed: &UblDocument, exp: &Value) {
    assert_eq!(
        parsed.kind_name(),
        exp["kind"].as_str().unwrap(),
        "case {id}: kind"
    );

    let (header, line_count, first_line): (&Invoice, usize, Option<&InvoiceLine>) = match parsed {
        UblDocument::Invoice(inv) => (
            inv,
            inv.invoice_lines().map(<[_]>::len).unwrap_or(0),
            inv.invoice_lines().and_then(|l| l.first()),
        ),
        UblDocument::CreditNote(cn) => (
            cn.header(),
            cn.credit_note_lines().map(<[_]>::len).unwrap_or(0),
            cn.credit_note_lines()
                .and_then(|l| l.first())
                .map(CreditNoteLine::as_invoice_line),
        ),
        UblDocument::DebitNote(dn) => (
            dn.header(),
            dn.debit_note_lines().map(<[_]>::len).unwrap_or(0),
            dn.debit_note_lines()
                .and_then(|l| l.first())
                .map(DebitNoteLine::as_invoice_line),
        ),
        _ => panic!("case {id}: unexpected document variant"),
    };

    assert_eq!(
        header.ubl_version_id(),
        exp["ubl_version_id"].as_str(),
        "case {id}: ubl_version_id"
    );
    assert_eq!(
        header.customization_id(),
        exp["customization_id"].as_str(),
        "case {id}: customization_id"
    );
    assert_eq!(
        header.profile_id(),
        exp["profile_id"].as_str(),
        "case {id}: profile_id"
    );
    assert_eq!(header.id(), exp["id"].as_str(), "case {id}: id");
    assert_eq!(
        header.issue_date().map(UblDate::format_ymd).as_deref(),
        exp["issue_date"].as_str(),
        "case {id}: issue_date"
    );
    assert_eq!(
        header.due_date().map(UblDate::format_ymd).as_deref(),
        exp["due_date"].as_str(),
        "case {id}: due_date"
    );
    assert_eq!(
        header.invoice_type_code().map(i64::from),
        exp["invoice_type_code"].as_i64(),
        "case {id}: invoice_type_code"
    );
    assert_eq!(header.note(), exp["note"].as_str(), "case {id}: note");
    assert_eq!(
        header.document_currency_code(),
        exp["document_currency_code"].as_str(),
        "case {id}: document_currency_code"
    );
    assert_eq!(
        header.tax_currency_code(),
        exp["tax_currency_code"].as_str(),
        "case {id}: tax_currency_code"
    );
    assert_eq!(
        header.buyer_reference(),
        exp["buyer_reference"].as_str(),
        "case {id}: buyer_reference"
    );
    assert_eq!(
        header.accounting_cost_code(),
        exp["accounting_cost_code"].as_str(),
        "case {id}: accounting_cost_code"
    );

    // Supplier & customer party names & endpoints
    assert_eq!(
        header
            .accounting_supplier_party()
            .and_then(|p| p.party())
            .and_then(Party::name),
        exp["accounting_supplier_party"]["party"]["name"].as_str(),
        "case {id}: supplier name"
    );
    assert_eq!(
        header
            .accounting_supplier_party()
            .and_then(|p| p.party())
            .and_then(Party::endpoint_id),
        exp["accounting_supplier_party"]["party"]["endpoint_id"].as_str(),
        "case {id}: supplier endpoint"
    );
    assert_eq!(
        header
            .accounting_supplier_party()
            .and_then(|p| p.party())
            .and_then(Party::endpoint_id_scheme_id),
        exp["accounting_supplier_party"]["party"]["endpoint_id_scheme_id"].as_str(),
        "case {id}: supplier endpoint scheme"
    );
    assert_eq!(
        header
            .accounting_customer_party()
            .and_then(|p| p.party())
            .and_then(Party::name),
        exp["accounting_customer_party"]["party"]["name"].as_str(),
        "case {id}: customer name"
    );

    // Monetary totals (note: payable_rounding_amount is deliberately fixed in Rust vs PHP bug)
    if let Some(lmt) = header.legal_monetary_total() {
        assert_eq!(
            php_float(lmt.line_extension_amount()),
            exp["legal_monetary_total"]["line_extension_amount"].as_f64(),
            "case {id}: line_extension_amount"
        );
        assert_eq!(
            php_float(lmt.tax_exclusive_amount()),
            exp["legal_monetary_total"]["tax_exclusive_amount"].as_f64(),
            "case {id}: tax_exclusive_amount"
        );
        assert_eq!(
            php_float(lmt.tax_inclusive_amount()),
            exp["legal_monetary_total"]["tax_inclusive_amount"].as_f64(),
            "case {id}: tax_inclusive_amount"
        );
        assert_eq!(
            php_float(lmt.payable_amount()),
            exp["legal_monetary_total"]["payable_amount"].as_f64(),
            "case {id}: payable_amount"
        );
    }

    // TaxTotal
    assert_eq!(
        php_float(header.tax_total().and_then(TaxTotal::tax_amount)),
        exp["tax_total"]["tax_amount"].as_f64(),
        "case {id}: tax_total.tax_amount"
    );

    // Lines
    let exp_lines = exp["lines"].as_array().expect("expected lines");
    assert_eq!(line_count, exp_lines.len(), "case {id}: line count");
    if let (Some(line), Some(exp_l)) = (first_line, exp_lines.first()) {
        assert_eq!(line.id(), exp_l["id"].as_str(), "case {id}: line 0 id");
        assert_eq!(
            php_float(line.invoiced_quantity()),
            exp_l["quantity"].as_f64(),
            "case {id}: line 0 quantity"
        );
        assert_eq!(
            php_float(line.line_extension_amount()),
            exp_l["line_extension_amount"].as_f64(),
            "case {id}: line 0 extension amount"
        );
        assert_eq!(
            line.item().and_then(Item::name),
            exp_l["item"]["name"].as_str(),
            "case {id}: line 0 item name"
        );
        assert_eq!(
            php_float(line.price().and_then(Price::price_amount)),
            exp_l["price"]["price_amount"].as_f64(),
            "case {id}: line 0 price amount"
        );
    }

    // Case-specific assertions for intentional Rust improvements over PHP quirks
    if id == "read-invoice-en16931-peppol-full" {
        assert_eq!(
            header.copy_indicator(),
            Some(false),
            "case {id}: CopyIndicator false"
        );
        assert_eq!(
            header.project_reference().and_then(ProjectReference::id),
            Some("PRJ-2026-01"),
            "case {id}: ProjectReference"
        );
        assert_eq!(
            header
                .delivery()
                .and_then(Delivery::delivery_location)
                .and_then(Address::city_name),
            Some("Testburg"),
            "case {id}: DeliveryLocation unwrapped"
        );
        assert_eq!(
            header
                .delivery()
                .and_then(Delivery::delivery_party)
                .and_then(Party::name),
            Some("Beta Receiving Dock"),
            "case {id}: DeliveryParty"
        );
        assert_eq!(
            header
                .accounting_supplier_party()
                .and_then(AccountingParty::accounting_contact)
                .and_then(Contact::name),
            Some("Accounts Receivable"),
            "case {id}: AccountingContact"
        );
        assert_eq!(
            header
                .accounting_supplier_party()
                .and_then(AccountingParty::party)
                .and_then(Party::contact)
                .and_then(Contact::id),
            Some("CONT-SUP-1"),
            "case {id}: Contact ID"
        );
        assert_eq!(
            first_line
                .unwrap()
                .item()
                .unwrap()
                .additional_item_properties()
                .len(),
            2,
            "case {id}: AdditionalItemProperty typed"
        );
        assert_eq!(
            header.legal_monetary_total().unwrap().payable_rounding_amount(),
            Some(&Decimal::ZERO),
            "case {id}: PayableRoundingAmount reads PayableRoundingAmount"
        );
        assert_eq!(header.additional_document_references().len(), 3, "case {id}");
        assert_eq!(header.payment_means().map(<[_]>::len), Some(2), "case {id}");
    }

    if id == "read-ubl20-commodity-code-and-tax-currency" {
        assert_eq!(
            header.copy_indicator(),
            Some(true),
            "case {id}: CopyIndicator true"
        );
        assert_eq!(
            header.legal_monetary_total().unwrap().payable_rounding_amount(),
            Some(&Decimal::parse("0.05").unwrap()),
            "case {id}: PayableRoundingAmount"
        );
        assert_eq!(
            header
                .payee_party()
                .unwrap()
                .party_legal_entity_company_scheme_id(),
            Some("0208"),
            "case {id}: PayeeParty schemeID"
        );
        let line0 = first_line.unwrap();
        assert_eq!(line0.unit_code(), Some("H87"), "case {id}: unitCode attr");
        assert_eq!(
            line0.unit_code_list_id(),
            Some("UNECERec20"),
            "case {id}: unitCodeListID attr"
        );
        let cc = line0.item().unwrap().commodity_classification().unwrap();
        assert_eq!(
            cc.item_classification_code(),
            Some("43211500"),
            "case {id}: CommodityCode fallback"
        );
        assert_eq!(cc.item_classification_list_id(), Some("UNSPSC"), "case {id}");
        assert_eq!(
            cc.item_classification_list_version_id(),
            Some("14.0"),
            "case {id}"
        );
    }
}

// --- JSON-to-Model builders matching conformance/php/generate.php ---

/// The decimal of a JSON number or a numeric string, taken from its text so that no digit is lost.
fn json_decimal(value: &Value) -> Option<Decimal> {
    match value {
        Value::Number(number) => Decimal::parse(&number.to_string()).ok(),
        Value::String(text) => Decimal::parse(text).ok(),
        _ => None,
    }
}

/// The float PHP's `floatval()` holds for a decimal, for comparing with a fixture's number.
fn php_float(value: Option<&Decimal>) -> Option<f64> {
    value.map(|decimal| decimal.to_string().parse().unwrap_or(f64::NAN))
}

// --- JSON-to-Model builders matching conformance/php/generate.php ---

fn parse_attrs(val: &Value) -> Vec<(String, String)> {
    val.as_object()
        .map(|obj| {
            obj.iter()
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_owned()))
                .collect()
        })
        .unwrap_or_default()
}

fn build_country(d: &Value) -> Country {
    let mut c = Country::new();
    if let Some(code) = d.get("identification_code").and_then(Value::as_str) {
        c = c.with_identification_code(code);
    }
    if let Some(lid) = d.get("list_id").and_then(Value::as_str) {
        c = c.with_list_id(lid);
    }
    c
}

fn build_address(d: &Value) -> Address {
    let mut a = Address::new();
    if let Some(v) = d.get("street_name").and_then(Value::as_str) {
        a = a.with_street_name(v);
    }
    if let Some(v) = d.get("additional_street_name").and_then(Value::as_str) {
        a = a.with_additional_street_name(v);
    }
    if let Some(v) = d.get("building_number").and_then(Value::as_str) {
        a = a.with_building_number(v);
    }
    if let Some(v) = d.get("city_name").and_then(Value::as_str) {
        a = a.with_city_name(v);
    }
    if let Some(v) = d.get("postal_zone").and_then(Value::as_str) {
        a = a.with_postal_zone(v);
    }
    if let Some(v) = d.get("country_subentity").and_then(Value::as_str) {
        a = a.with_country_subentity(v);
    }
    if let Some(lines) = d.get("address_lines").and_then(Value::as_array) {
        for l in lines {
            let mut al = AddressLine::new();
            if let Some(line) = l.get("line").and_then(Value::as_str) {
                al = al.with_line(line);
            }
            a = a.add_address_line(al);
        }
    }
    if let Some(c) = d.get("country") {
        a = a.with_country(build_country(c));
    }
    a
}

fn build_contact(d: &Value) -> Contact {
    let mut c = Contact::new();
    if let Some(v) = d.get("id").and_then(Value::as_str) {
        c = c.with_id(v);
    }
    if let Some(v) = d.get("name").and_then(Value::as_str) {
        c = c.with_name(v);
    }
    if let Some(v) = d.get("telephone").and_then(Value::as_str) {
        c = c.with_telephone(v);
    }
    if let Some(v) = d.get("telefax").and_then(Value::as_str) {
        c = c.with_telefax(v);
    }
    if let Some(v) = d.get("electronic_mail").and_then(Value::as_str) {
        c = c.with_electronic_mail(v);
    }
    c
}

fn build_tax_scheme(d: &Value) -> TaxScheme {
    let mut ts = TaxScheme::new();
    if let Some(v) = d.get("id").and_then(Value::as_str) {
        ts = ts.with_id(v);
    }
    if let Some(v) = d.get("name").and_then(Value::as_str) {
        ts = ts.with_name(v);
    }
    if let Some(v) = d.get("tax_type_code").and_then(Value::as_str) {
        ts = ts.with_tax_type_code(v);
    }
    if let Some(v) = d.get("currency_code").and_then(Value::as_str) {
        ts = ts.with_currency_code(v);
    }
    ts
}

fn build_tax_category(d: &Value) -> TaxCategory {
    let mut tc = TaxCategory::new();
    if let Some(v) = d.get("id").and_then(Value::as_str) {
        tc = tc.with_id(v);
    }
    if let Some(attrs) = d.get("id_attributes") {
        tc = tc.with_id_attributes(parse_attrs(attrs));
    }
    if let Some(v) = d.get("name").and_then(Value::as_str) {
        tc = tc.with_name(v);
    }
    if let Some(v) = d.get("percent").and_then(json_decimal) {
        tc = tc.with_percent(v);
    }
    if let Some(ts) = d.get("tax_scheme") {
        tc = tc.with_tax_scheme(build_tax_scheme(ts));
    }
    if let Some(v) = d.get("tax_exemption_reason").and_then(Value::as_str) {
        tc = tc.with_tax_exemption_reason(v);
    }
    if let Some(v) = d.get("tax_exemption_reason_code").and_then(Value::as_str) {
        tc = tc.with_tax_exemption_reason_code(v);
    }
    tc
}

fn build_classified_tax_category(d: &Value) -> ClassifiedTaxCategory {
    let mut tc = ClassifiedTaxCategory::new();
    if let Some(v) = d.get("id").and_then(Value::as_str) {
        tc = tc.with_id(v);
    }
    if let Some(v) = d.get("name").and_then(Value::as_str) {
        tc = tc.with_name(v);
    }
    if let Some(v) = d.get("percent").and_then(json_decimal) {
        tc = tc.with_percent(v);
    }
    if let Some(v) = d.get("scheme_id").and_then(Value::as_str) {
        tc = tc.with_scheme_id(v);
    }
    if let Some(v) = d.get("scheme_name").and_then(Value::as_str) {
        tc = tc.with_scheme_name(v);
    }
    if let Some(ts) = d.get("tax_scheme") {
        tc = tc.with_tax_scheme(build_tax_scheme(ts));
    }
    if let Some(v) = d.get("tax_exemption_reason").and_then(Value::as_str) {
        tc = tc.with_tax_exemption_reason(v);
    }
    if let Some(v) = d.get("tax_exemption_reason_code").and_then(Value::as_str) {
        tc = tc.with_tax_exemption_reason_code(v);
    }
    tc
}

fn build_party(d: &Value) -> Party {
    let mut p = Party::new();
    if let (Some(ep), Some(scheme)) = (
        d.get("endpoint_id").and_then(Value::as_str),
        d.get("endpoint_id_scheme_id").and_then(Value::as_str),
    ) {
        p = p.with_endpoint_id(ep, scheme);
    }
    if let Some(v) = d.get("party_identification_id").and_then(Value::as_str) {
        p = p.with_party_identification_id(v);
    }
    if let Some(v) = d.get("party_identification_scheme_id").and_then(Value::as_str) {
        p = p.with_party_identification_scheme_id(v);
    }
    if let Some(v) = d.get("party_identification_scheme_name").and_then(Value::as_str) {
        p = p.with_party_identification_scheme_name(v);
    }
    if let Some(v) = d.get("name").and_then(Value::as_str) {
        p = p.with_name(v);
    }
    if let Some(addr) = d.get("postal_address") {
        p = p.with_postal_address(build_address(addr));
    }
    if let Some(addr) = d.get("physical_location") {
        p = p.with_physical_location(build_address(addr));
    }
    if let Some(pts_j) = d.get("party_tax_scheme") {
        let mut pts = PartyTaxScheme::new();
        if let Some(v) = pts_j.get("registration_name").and_then(Value::as_str) {
            pts = pts.with_registration_name(v);
        }
        if let Some(v) = pts_j.get("company_id").and_then(Value::as_str) {
            pts = pts.with_company_id(v);
        }
        if let Some(ts) = pts_j.get("tax_scheme") {
            pts = pts.with_tax_scheme(build_tax_scheme(ts));
        }
        p = p.with_party_tax_scheme(pts);
    }
    if let Some(le_j) = d.get("legal_entity") {
        let mut le = LegalEntity::new();
        if let Some(v) = le_j.get("registration_name").and_then(Value::as_str) {
            le = le.with_registration_name(v);
        }
        if let Some(v) = le_j.get("company_id").and_then(Value::as_str) {
            if let Some(attrs) = le_j.get("company_id_attributes") {
                le = le.with_company_id_and_attributes(v, parse_attrs(attrs));
            } else {
                le = le.with_company_id(v);
            }
        }
        if let Some(v) = le_j.get("company_legal_form").and_then(Value::as_str) {
            if let Some(attrs) = le_j.get("company_legal_form_attributes") {
                le = le.with_company_legal_form_and_attributes(v, parse_attrs(attrs));
            } else {
                le = le.with_company_legal_form(v);
            }
        }
        p = p.with_legal_entity(le);
    }
    if let Some(c) = d.get("contact") {
        p = p.with_contact(build_contact(c));
    }
    p
}

fn build_accounting_party(d: &Value) -> AccountingParty {
    let mut ap = AccountingParty::new();
    if let Some(v) = d.get("supplier_assigned_account_id").and_then(Value::as_str) {
        ap = ap.with_supplier_assigned_account_id(v);
    }
    if let Some(p) = d.get("party") {
        ap = ap.with_party(build_party(p));
    }
    if let Some(c) = d.get("accounting_contact") {
        ap = ap.with_accounting_contact(build_contact(c));
    }
    ap
}

fn build_allowance_charge(d: &Value) -> AllowanceCharge {
    let mut ac = AllowanceCharge::new().with_charge_indicator(
        d.get("charge_indicator")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    );
    if let Some(code) = d.get("allowance_charge_reason_code") {
        if let Some(n) = code.as_i64() {
            ac = ac.with_allowance_charge_reason_code(ReasonCode::Numeric(n));
        } else if let Some(s) = code.as_str() {
            ac = ac.with_allowance_charge_reason_code(ReasonCode::Text(s.to_owned()));
        }
    }
    if let Some(v) = d.get("allowance_charge_reason").and_then(Value::as_str) {
        ac = ac.with_allowance_charge_reason(v);
    }
    if let Some(v) = d.get("multiplier_factor_numeric").and_then(json_decimal) {
        ac = ac.with_multiplier_factor_numeric(v);
    }
    if let Some(v) = d.get("base_amount").and_then(json_decimal) {
        ac = ac.with_base_amount(v);
    }
    if let Some(v) = d.get("amount").and_then(json_decimal) {
        ac = ac.with_amount(v);
    }
    if let Some(tc) = d.get("tax_category") {
        ac = ac.with_tax_category(build_tax_category(tc));
    }
    ac
}

fn build_tax_total(d: &Value) -> TaxTotal {
    let mut tt = TaxTotal::new();
    if let Some(v) = d.get("tax_amount").and_then(json_decimal) {
        tt = tt.with_tax_amount(v);
    }
    if let Some(subs) = d.get("tax_sub_totals").and_then(Value::as_array) {
        for s in subs {
            let mut st = TaxSubTotal::new();
            if let Some(v) = s.get("taxable_amount").and_then(json_decimal) {
                st = st.with_taxable_amount(v);
            }
            if let Some(v) = s.get("tax_amount").and_then(json_decimal) {
                st = st.with_tax_amount(v);
            }
            if let Some(v) = s.get("percent").and_then(json_decimal) {
                st = st.with_percent(v);
            }
            if let Some(tc) = s.get("tax_category") {
                st = st.with_tax_category(build_tax_category(tc));
            }
            tt = tt.add_tax_sub_total(st);
        }
    }
    tt
}

fn build_line(d: &Value) -> InvoiceLine {
    let mut line = InvoiceLine::new();
    if let Some(v) = d.get("id").and_then(Value::as_str) {
        line = line.with_id(v);
    }
    if let Some(v) = d.get("note").and_then(Value::as_str) {
        line = line.with_note(v);
    }
    if let Some(v) = d
        .get("invoiced_quantity")
        .or_else(|| d.get("credited_quantity"))
        .or_else(|| d.get("debited_quantity"))
        .and_then(json_decimal)
    {
        line = line.with_invoiced_quantity(v);
    }
    if let Some(v) = d.get("unit_code").and_then(Value::as_str) {
        line = line.with_unit_code(v);
    }
    if let Some(v) = d.get("unit_code_list_id").and_then(Value::as_str) {
        line = line.with_unit_code_list_id(v);
    }
    if let Some(v) = d.get("line_extension_amount").and_then(json_decimal) {
        line = line.with_line_extension_amount(v);
    }
    if let Some(v) = d.get("accounting_cost_code").and_then(Value::as_str) {
        line = line.with_accounting_cost_code(v);
    }
    if let Some(v) = d.get("accounting_cost").and_then(Value::as_str) {
        line = line.with_accounting_cost(v);
    }
    if let Some(ip_j) = d.get("invoice_period") {
        let mut ip = InvoicePeriod::new();
        if let Some(s) = ip_j.get("start_date").and_then(Value::as_str) {
            ip = ip.with_start_date(UblDate::parse(s).unwrap());
        }
        if let Some(s) = ip_j.get("end_date").and_then(Value::as_str) {
            ip = ip.with_end_date(UblDate::parse(s).unwrap());
        }
        if let Some(c) = ip_j.get("description_code").and_then(Value::as_i64) {
            ip = ip.with_description_code(c as i32);
        }
        line = line.with_invoice_period(ip);
    }
    if let Some(olr_j) = d.get("order_line_reference") {
        let mut olr = OrderLineReference::new();
        if let Some(v) = olr_j.get("line_id").and_then(Value::as_str) {
            olr = olr.with_line_id(v);
        }
        line = line.with_order_line_reference(olr);
    }
    if let Some(acs) = d.get("allowance_charges").and_then(Value::as_array) {
        line = line.with_allowance_charges(acs.iter().map(build_allowance_charge).collect());
    }
    if let Some(tt) = d.get("tax_total") {
        line = line.with_tax_total(build_tax_total(tt));
    }
    if let Some(it) = d.get("item") {
        let mut item = Item::new();
        if let Some(v) = it.get("description").and_then(Value::as_str) {
            item = item.with_description(v);
        }
        if let Some(v) = it.get("name").and_then(Value::as_str) {
            item = item.with_name(v);
        }
        if let Some(v) = it.get("buyers_item_identification").and_then(Value::as_str) {
            item = item.with_buyers_item_identification(v);
        }
        if let Some(v) = it.get("sellers_item_identification").and_then(Value::as_str) {
            item = item.with_sellers_item_identification(v);
        }
        if let Some(v) = it.get("standard_item_identification").and_then(Value::as_str) {
            if let Some(attrs) = it.get("standard_item_identification_attributes") {
                item = item.with_standard_item_identification_and_attributes(v, parse_attrs(attrs));
            } else {
                item = item.with_standard_item_identification(v);
            }
        }
        if let Some(c) = it.get("origin_country") {
            item = item.with_origin_country(build_country(c));
        }
        if let Some(cc_j) = it.get("commodity_classification") {
            let mut cc = CommodityClassification::new();
            if let Some(v) = cc_j.get("item_classification_code").and_then(Value::as_str) {
                cc = cc.with_item_classification_code(v);
            }
            if let Some(v) = cc_j.get("item_classification_list_id").and_then(Value::as_str) {
                cc = cc.with_item_classification_list_id(v);
            }
            if let Some(v) = cc_j
                .get("item_classification_list_version_id")
                .and_then(Value::as_str)
            {
                cc = cc.with_item_classification_list_version_id(v);
            }
            item = item.with_commodity_classification(cc);
        }
        if let Some(ctc) = it.get("classified_tax_category") {
            item = item.with_classified_tax_category(build_classified_tax_category(ctc));
        }
        if let Some(props) = it.get("additional_item_properties").and_then(Value::as_array) {
            for pr in props {
                let mut p = AdditionalItemProperty::new();
                if let Some(v) = pr.get("name").and_then(Value::as_str) {
                    p = p.with_name(v);
                }
                if let Some(v) = pr.get("value").and_then(Value::as_str) {
                    p = p.with_value(v);
                }
                item = item.add_additional_item_property(p);
            }
        }
        line = line.with_item(item);
    }
    if let Some(pr) = d.get("price") {
        let mut price = Price::new();
        if let Some(v) = pr.get("price_amount").and_then(json_decimal) {
            price = price.with_price_amount(v);
        }
        if let Some(v) = pr.get("base_quantity").and_then(json_decimal) {
            price = price.with_base_quantity(v);
        }
        if let Some(v) = pr.get("unit_code").and_then(Value::as_str) {
            price = price.with_unit_code(v);
        }
        if let Some(v) = pr.get("unit_code_list_id").and_then(Value::as_str) {
            price = price.with_unit_code_list_id(v);
        }
        if let Some(ac) = pr.get("allowance_charge") {
            price = price.with_allowance_charge(build_allowance_charge(ac));
        }
        line = line.with_price(price);
    }
    line
}

fn build_invoice_from_json(d: &Value, assets_dir: &std::path::Path) -> Invoice {
    let mut inv = Invoice::new();
    if let Some(v) = d.get("ubl_version_id").and_then(Value::as_str) {
        inv = inv.with_ubl_version_id(v);
    }
    if let Some(v) = d.get("customization_id").and_then(Value::as_str) {
        inv = inv.with_customization_id(v);
    }
    if let Some(v) = d.get("profile_id").and_then(Value::as_str) {
        inv = inv.with_profile_id(v);
    }
    if let Some(v) = d.get("id").and_then(Value::as_str) {
        inv = inv.with_id(v);
    }
    if let Some(v) = d.get("copy_indicator").and_then(Value::as_bool) {
        inv = inv.with_copy_indicator(v);
    }
    if let Some(v) = d.get("issue_date").and_then(Value::as_str) {
        inv = inv.with_issue_date(UblDate::parse(v).unwrap());
    }
    if let Some(v) = d.get("issue_time").and_then(Value::as_str) {
        inv = inv.with_issue_time(UblTime::parse(v).unwrap());
    }
    if let Some(v) = d.get("due_date").and_then(Value::as_str) {
        inv = inv.with_due_date(UblDate::parse(v).unwrap());
    }
    if let Some(v) = d.get("invoice_type_code").and_then(Value::as_i64) {
        inv = inv.with_invoice_type_code(v as i32);
    }
    if let Some(v) = d.get("note").and_then(Value::as_str) {
        inv = inv.with_note(v);
    }
    if let Some(v) = d.get("tax_point_date").and_then(Value::as_str) {
        inv = inv.with_tax_point_date(UblDate::parse(v).unwrap());
    }
    if let Some(v) = d.get("document_currency_code").and_then(Value::as_str) {
        inv = inv.with_document_currency_code(v);
    }
    if let Some(v) = d.get("tax_currency_code").and_then(Value::as_str) {
        inv = inv.with_tax_currency_code(v);
    }
    if let Some(v) = d.get("accounting_cost_code").and_then(Value::as_str) {
        inv = inv.with_accounting_cost_code(v);
    }
    if let Some(v) = d.get("buyer_reference").and_then(Value::as_str) {
        inv = inv.with_buyer_reference(v);
    }
    if let Some(ip_j) = d.get("invoice_period") {
        let mut ip = InvoicePeriod::new();
        if let Some(s) = ip_j.get("start_date").and_then(Value::as_str) {
            ip = ip.with_start_date(UblDate::parse(s).unwrap());
        }
        if let Some(s) = ip_j.get("end_date").and_then(Value::as_str) {
            ip = ip.with_end_date(UblDate::parse(s).unwrap());
        }
        if let Some(c) = ip_j.get("description_code").and_then(Value::as_i64) {
            ip = ip.with_description_code(c as i32);
        }
        inv = inv.with_invoice_period(ip);
    }
    if let Some(or_j) = d.get("order_reference") {
        let mut or = OrderReference::new();
        if let Some(v) = or_j.get("id").and_then(Value::as_str) {
            or = or.with_id(v);
        }
        if let Some(v) = or_j.get("sales_order_id").and_then(Value::as_str) {
            or = or.with_sales_order_id(v);
        }
        if let Some(v) = or_j.get("issue_date").and_then(Value::as_str) {
            or = or.with_issue_date(UblDate::parse(v).unwrap());
        }
        inv = inv.with_order_reference(or);
    }
    if let Some(br_j) = d.get("billing_reference") {
        let mut br = BillingReference::new();
        if let Some(idr_j) = br_j.get("invoice_document_reference") {
            let mut idr = InvoiceDocumentReference::new();
            if let Some(v) = idr_j.get("original_invoice_id").and_then(Value::as_str) {
                idr = idr.with_original_invoice_id(v);
            }
            if let Some(v) = idr_j.get("issue_date").and_then(Value::as_str) {
                idr = idr.with_issue_date(UblDate::parse(v).unwrap());
            }
            br = br.with_invoice_document_reference(idr);
        }
        inv = inv.with_billing_reference(br);
    }
    if let Some(v) = d
        .get("contract_document_reference")
        .and_then(|o| o.get("id"))
        .and_then(Value::as_str)
    {
        inv = inv.with_contract_document_reference(ContractDocumentReference::new().with_id(v));
    }
    if let Some(v) = d
        .get("despatch_document_reference")
        .and_then(|o| o.get("id"))
        .and_then(Value::as_str)
    {
        inv = inv.with_despatch_document_reference(DespatchDocumentReference::new().with_id(v));
    }
    if let Some(v) = d
        .get("receipt_document_reference")
        .and_then(|o| o.get("id"))
        .and_then(Value::as_str)
    {
        inv = inv.with_receipt_document_reference(ReceiptDocumentReference::new().with_id(v));
    }
    if let Some(v) = d
        .get("originator_document_reference")
        .and_then(|o| o.get("id"))
        .and_then(Value::as_str)
    {
        inv = inv.with_originator_document_reference(OriginatorDocumentReference::new().with_id(v));
    }
    if let Some(v) = d
        .get("project_reference")
        .and_then(|o| o.get("id"))
        .and_then(Value::as_str)
    {
        inv = inv.with_project_reference(ProjectReference::new().with_id(v));
    }
    if let Some(adrs) = d.get("additional_document_references").and_then(Value::as_array) {
        for r in adrs {
            let mut adr = AdditionalDocumentReference::new();
            if let Some(v) = r.get("id").and_then(Value::as_str) {
                adr = adr.with_id(v);
            }
            if let Some(v) = r.get("document_type_code").and_then(Value::as_str) {
                adr = adr.with_document_type_code(v);
            }
            if let Some(v) = r.get("document_type").and_then(Value::as_str) {
                adr = adr.with_document_type(v);
            }
            if let Some(v) = r.get("document_description").and_then(Value::as_str) {
                adr = adr.with_document_description(v);
            }
            if let Some(att_j) = r.get("attachment") {
                let mut att = Attachment::new();
                if let Some(f) = att_j.get("synthetic_pdf_file").and_then(Value::as_str) {
                    att = att.with_file_path(assets_dir.join(f));
                }
                if let Some(b64) = att_j.get("base64_content").and_then(Value::as_str) {
                    att = att.with_base64_content(
                        b64,
                        att_j.get("file_name").and_then(Value::as_str).map(str::to_owned),
                        att_j.get("mime_type").and_then(Value::as_str).map(str::to_owned),
                    );
                }
                if let Some(ext) = att_j.get("external_reference").and_then(Value::as_str) {
                    att = att.with_external_reference(ext);
                }
                adr = adr.with_attachment(att);
            }
            inv = inv.add_additional_document_reference(adr);
        }
    }
    if let Some(ap) = d.get("accounting_supplier_party") {
        inv = inv.with_accounting_supplier_party(build_accounting_party(ap));
    }
    if let Some(ap) = d.get("accounting_customer_party") {
        inv = inv.with_accounting_customer_party(build_accounting_party(ap));
    }
    if let Some(pp_j) = d.get("payee_party") {
        let mut pp = PayeeParty::new();
        if let Some(v) = pp_j.get("party_identification_id").and_then(Value::as_str) {
            pp = pp.with_party_identification_id(v);
        }
        if let Some(v) = pp_j.get("party_identification_scheme_id").and_then(Value::as_str) {
            pp = pp.with_party_identification_scheme_id(v);
        }
        if let Some(v) = pp_j.get("party_name").and_then(Value::as_str) {
            pp = pp.with_party_name(v);
        }
        if let Some(v) = pp_j.get("party_legal_entity_company_id").and_then(Value::as_str) {
            pp = pp.with_party_legal_entity_company_id(v);
        }
        if let Some(v) = pp_j
            .get("party_legal_entity_company_scheme_id")
            .and_then(Value::as_str)
        {
            pp = pp.with_party_legal_entity_company_scheme_id(v);
        }
        inv = inv.with_payee_party(pp);
    }
    if let Some(del_j) = d.get("delivery") {
        let mut del = Delivery::new();
        if let Some(v) = del_j.get("actual_delivery_date").and_then(Value::as_str) {
            del = del.with_actual_delivery_date(UblDate::parse(v).unwrap());
        }
        if let Some(loc) = del_j.get("delivery_location") {
            del = del.with_delivery_location(build_address(loc));
        }
        if let Some(party) = del_j.get("delivery_party") {
            del = del.with_delivery_party(build_party(party));
        }
        inv = inv.with_delivery(del);
    }
    if let Some(pms) = d.get("payment_means").and_then(Value::as_array) {
        let mut list = Vec::new();
        for pm_j in pms {
            let mut pm = PaymentMeans::new();
            if let Some(v) = pm_j.get("payment_means_code").and_then(Value::as_str) {
                pm = pm.with_payment_means_code(v);
            }
            if let Some(attrs) = pm_j.get("payment_means_code_attributes") {
                pm = pm.with_payment_means_code_attributes(parse_attrs(attrs));
            }
            if let Some(v) = pm_j.get("payment_due_date").and_then(Value::as_str) {
                pm = pm.with_payment_due_date(UblDate::parse(v).unwrap());
            }
            if let Some(v) = pm_j.get("instruction_id").and_then(Value::as_str) {
                pm = pm.with_instruction_id(v);
            }
            if let Some(v) = pm_j.get("instruction_note").and_then(Value::as_str) {
                pm = pm.with_instruction_note(v);
            }
            if let Some(v) = pm_j.get("payment_id").and_then(Value::as_str) {
                pm = pm.with_payment_id(v);
            }
            if let Some(pfa_j) = pm_j.get("payee_financial_account") {
                let mut pfa = PayeeFinancialAccount::new();
                if let Some(v) = pfa_j.get("id").and_then(Value::as_str) {
                    pfa = pfa.with_id(v);
                }
                if let Some(v) = pfa_j.get("name").and_then(Value::as_str) {
                    pfa = pfa.with_name(v);
                }
                if let Some(fib) = pfa_j
                    .get("financial_institution_branch")
                    .and_then(|o| o.get("id"))
                    .and_then(Value::as_str)
                {
                    pfa =
                        pfa.with_financial_institution_branch(FinancialInstitutionBranch::new().with_id(fib));
                }
                pm = pm.with_payee_financial_account(pfa);
            }
            if let Some(m_j) = pm_j.get("payment_mandate") {
                let mut m = PaymentMandate::new();
                if let Some(v) = m_j.get("id").and_then(Value::as_str) {
                    m = m.with_id(v);
                }
                if let Some(pfa_j) = m_j.get("payee_financial_account") {
                    let mut pfa = PayeeFinancialAccount::new();
                    if let Some(v) = pfa_j.get("id").and_then(Value::as_str) {
                        pfa = pfa.with_id(v);
                    }
                    m = m.with_payee_financial_account(pfa);
                }
                pm = pm.with_payment_mandate(m);
            }
            list.push(pm);
        }
        inv = inv.with_payment_means(list);
    }
    if let Some(pt_j) = d.get("payment_terms") {
        let mut pt = PaymentTerms::new();
        if let Some(v) = pt_j.get("note").and_then(Value::as_str) {
            pt = pt.with_note(v);
        }
        if let Some(v) = pt_j.get("settlement_discount_percent").and_then(json_decimal) {
            pt = pt.with_settlement_discount_percent(v);
        }
        if let Some(v) = pt_j.get("amount").and_then(json_decimal) {
            pt = pt.with_amount(v);
        }
        if let Some(sp_j) = pt_j.get("settlement_period") {
            let mut sp = SettlementPeriod::new();
            if let Some(v) = sp_j.get("start_date").and_then(Value::as_str) {
                sp = sp.with_start_date(UblDate::parse(v).unwrap());
            }
            if let Some(v) = sp_j.get("end_date").and_then(Value::as_str) {
                sp = sp.with_end_date(UblDate::parse(v).unwrap());
            }
            pt = pt.with_settlement_period(sp);
        }
        inv = inv.with_payment_terms(pt);
    }
    if let Some(acs) = d.get("allowance_charges").and_then(Value::as_array) {
        inv = inv.with_allowance_charges(acs.iter().map(build_allowance_charge).collect());
    }
    if let Some(tt) = d.get("tax_total") {
        inv = inv.with_tax_total(build_tax_total(tt));
    }
    if let Some(lmt_j) = d.get("legal_monetary_total") {
        let mut lmt = LegalMonetaryTotal::new();
        if let Some(v) = lmt_j.get("line_extension_amount").and_then(json_decimal) {
            lmt = lmt.with_line_extension_amount(v);
        }
        if let Some(v) = lmt_j.get("tax_exclusive_amount").and_then(json_decimal) {
            lmt = lmt.with_tax_exclusive_amount(v);
        }
        if let Some(v) = lmt_j.get("tax_inclusive_amount").and_then(json_decimal) {
            lmt = lmt.with_tax_inclusive_amount(v);
        }
        if let Some(v) = lmt_j.get("allowance_total_amount").and_then(json_decimal) {
            lmt = lmt.with_allowance_total_amount(v);
        }
        if let Some(v) = lmt_j.get("charge_total_amount").and_then(json_decimal) {
            lmt = lmt.with_charge_total_amount(v);
        }
        if let Some(v) = lmt_j.get("prepaid_amount").and_then(json_decimal) {
            lmt = lmt.with_prepaid_amount(v);
        }
        if let Some(v) = lmt_j.get("payable_rounding_amount").and_then(json_decimal) {
            lmt = lmt.with_payable_rounding_amount(v);
        }
        if let Some(v) = lmt_j.get("payable_amount").and_then(json_decimal) {
            lmt = lmt.with_payable_amount(v);
        }
        inv = inv.with_legal_monetary_total(lmt);
    }
    if let Some(lines) = d.get("invoice_lines").and_then(Value::as_array) {
        inv = inv.with_invoice_lines(lines.iter().map(build_line).collect());
    }
    inv
}

fn build_credit_note_from_json(d: &Value, assets_dir: &std::path::Path) -> CreditNote {
    let header = build_invoice_from_json(d, assets_dir);
    let lines = d
        .get("credit_note_lines")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|l| CreditNoteLine::from_invoice_line(build_line(l)))
                .collect()
        })
        .unwrap_or_default();
    CreditNote::from_invoice(header, lines)
}

fn build_debit_note_from_json(d: &Value, assets_dir: &std::path::Path) -> DebitNote {
    let header = build_invoice_from_json(d, assets_dir);
    let lines = d
        .get("debit_note_lines")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|l| DebitNoteLine::from_invoice_line(build_line(l)))
                .collect()
        })
        .unwrap_or_default();
    DebitNote::from_invoice(header, lines)
}
