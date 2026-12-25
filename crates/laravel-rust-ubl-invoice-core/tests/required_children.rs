//! Every child that the UBL 2.1 schemas require of the elements the port writes is refused when it
//! is not set, or written. `REQUIRED_CHILDREN` comes from the schemas: every element the port writes
//! with a child of `minOccurs="1"`, and for each of those children one case here shows what the port
//! does without it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

#[allow(dead_code)]
mod common;

use common::{fixtures_dir, write_case};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// From `UBL-Invoice-2.1.xsd`, `UBL-CreditNote-2.1.xsd`, `UBL-DebitNote-2.1.xsd` and
/// `UBL-CommonAggregateComponents-2.1.xsd`.
const REQUIRED_CHILDREN: &[(&str, &[&str])] = &[
    (
        "Invoice",
        &[
            "cbc:ID",
            "cbc:IssueDate",
            "cac:AccountingSupplierParty",
            "cac:AccountingCustomerParty",
            "cac:LegalMonetaryTotal",
            "cac:InvoiceLine",
        ],
    ),
    (
        "CreditNote",
        &[
            "cbc:ID",
            "cbc:IssueDate",
            "cac:AccountingSupplierParty",
            "cac:AccountingCustomerParty",
            "cac:LegalMonetaryTotal",
            "cac:CreditNoteLine",
        ],
    ),
    (
        "DebitNote",
        &[
            "cbc:ID",
            "cbc:IssueDate",
            "cac:AccountingSupplierParty",
            "cac:AccountingCustomerParty",
            "cac:RequestedMonetaryTotal",
            "cac:DebitNoteLine",
        ],
    ),
    ("cac:AdditionalDocumentReference", &["cbc:ID"]),
    ("cac:AdditionalItemProperty", &["cbc:Name"]),
    ("cac:AddressLine", &["cbc:Line"]),
    ("cac:AllowanceCharge", &["cbc:ChargeIndicator", "cbc:Amount"]),
    ("cac:BuyersItemIdentification", &["cbc:ID"]),
    ("cac:ClassifiedTaxCategory", &["cac:TaxScheme"]),
    ("cac:ContractDocumentReference", &["cbc:ID"]),
    ("cac:CreditNoteLine", &["cbc:ID"]),
    ("cac:DebitNoteLine", &["cbc:ID", "cbc:LineExtensionAmount"]),
    ("cac:DespatchDocumentReference", &["cbc:ID"]),
    ("cac:InvoiceDocumentReference", &["cbc:ID"]),
    (
        "cac:InvoiceLine",
        &["cbc:ID", "cbc:LineExtensionAmount", "cac:Item"],
    ),
    ("cac:LegalMonetaryTotal", &["cbc:PayableAmount"]),
    ("cac:OrderLineReference", &["cbc:LineID"]),
    ("cac:OrderReference", &["cbc:ID"]),
    ("cac:OriginatorDocumentReference", &["cbc:ID"]),
    ("cac:PartyIdentification", &["cbc:ID"]),
    ("cac:PartyName", &["cbc:Name"]),
    ("cac:PartyTaxScheme", &["cac:TaxScheme"]),
    ("cac:PaymentMeans", &["cbc:PaymentMeansCode"]),
    ("cac:Price", &["cbc:PriceAmount"]),
    ("cac:ProjectReference", &["cbc:ID"]),
    ("cac:ReceiptDocumentReference", &["cbc:ID"]),
    ("cac:RequestedMonetaryTotal", &["cbc:PayableAmount"]),
    ("cac:SellersItemIdentification", &["cbc:ID"]),
    ("cac:StandardItemIdentification", &["cbc:ID"]),
    ("cac:TaxCategory", &["cac:TaxScheme"]),
    ("cac:TaxSubtotal", &["cbc:TaxAmount", "cac:TaxCategory"]),
    ("cac:TaxTotal", &["cbc:TaxAmount"]),
];

/// What the port does with a document in which the element is there and the required child is not
/// set.
#[derive(Clone)]
enum Unset {
    /// The generator refuses the document, with this message.
    Refused(String),
    /// The element is written. It holds `child`: as `<child/>` when `text` is empty, and otherwise
    /// as the one that ends with `text` in it.
    Written(&'static str, &'static str),
    /// The element itself is written only when the child has a value, so it never comes without one.
    OnlyWithValue,
}

use Unset::{OnlyWithValue, Written};

/// One required child of one element, and a document in which it is not set.
struct Case {
    parent: &'static str,
    child: &'static str,
    op: &'static str,
    document: Value,
    unset: Unset,
}

/// A complete document of the kind, with one line that has an item and a price.
fn document(kind: &str) -> Value {
    let mut document = json!({
        "id": "INV-1",
        "issue_date": "2026-01-15",
        "invoice_type_code": 380,
        "document_currency_code": "EUR",
        "accounting_supplier_party": { "party": { "name": "Acme Example BV" } },
        "accounting_customer_party": { "party": { "name": "Beta Example NV" } },
        "legal_monetary_total": { "payable_amount": 1 },
    });
    let lines = match kind {
        "CreditNote" => "credit_note_lines",
        "DebitNote" => "debit_note_lines",
        _ => "invoice_lines",
    };
    document[lines] = json!([{
        "id": "1",
        "line_extension_amount": 1,
        "item": { "name": "Advisory hours" },
        "price": { "price_amount": 1 },
    }]);
    document
}

fn changed(kind: &str, change: impl FnOnce(&mut Value)) -> Value {
    let mut document = document(kind);
    change(&mut document);
    document
}

/// An invoice changed so that the element has no required child.
fn invoice(change: impl FnOnce(&mut Value)) -> Value {
    changed("Invoice", change)
}

/// The document of the kind without one field of its line.
fn line_without(kind: &'static str, field: &'static str) -> Value {
    let lines = match kind {
        "CreditNote" => "credit_note_lines",
        "DebitNote" => "debit_note_lines",
        _ => "invoice_lines",
    };
    changed(kind, move |document| {
        document[lines][0].as_object_mut().expect("a line").remove(field);
    })
}

/// A tax category with a scheme: the generator requires its ID and its scheme.
fn category() -> Value {
    json!({ "id": "S", "percent": 21, "tax_scheme": { "id": "VAT" }, "id_attributes": [] })
}

fn refused(message: &str) -> Unset {
    Unset::Refused(message.to_owned())
}

/// The documents in which each element is there without its required child.
fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    let mut add =
        |parent: &'static str, child: &'static str, op: &'static str, document: Value, unset: Unset| {
            cases.push(Case {
                parent,
                child,
                op,
                document,
                unset,
            });
        };

    // The three roots: `validate()` refuses each, and the lines are new.
    for (kind, op, lines) in [
        ("Invoice", "write.invoice", "invoice_lines"),
        ("CreditNote", "write.credit_note", "credit_note_lines"),
        ("DebitNote", "write.debit_note", "debit_note_lines"),
    ] {
        let line_tag: &'static str = match kind {
            "Invoice" => "cac:InvoiceLine",
            "CreditNote" => "cac:CreditNoteLine",
            _ => "cac:DebitNoteLine",
        };
        let monetary_tag: &'static str = if kind == "DebitNote" {
            "cac:RequestedMonetaryTotal"
        } else {
            "cac:LegalMonetaryTotal"
        };
        for child in [
            "cbc:ID",
            "cbc:IssueDate",
            "cac:AccountingSupplierParty",
            "cac:AccountingCustomerParty",
            monetary_tag,
            line_tag,
        ] {
            let document = changed(kind, |document| {
                if child == line_tag {
                    document[lines] = json!([]);
                    return;
                }
                let field = match child {
                    "cbc:ID" => "id",
                    "cbc:IssueDate" => "issue_date",
                    "cac:AccountingSupplierParty" => "accounting_supplier_party",
                    "cac:AccountingCustomerParty" => "accounting_customer_party",
                    _ => "legal_monetary_total",
                };
                document.as_object_mut().expect("a document").remove(field);
            });
            let message = if child == line_tag {
                format!("{kind} has no line; the UBL 2.1 schema requires at least one cac:{kind}Line")
            } else {
                [
                    ("cbc:ID", "Missing invoice id"),
                    ("cbc:IssueDate", "Invalid invoice issueDate"),
                    (
                        "cac:AccountingSupplierParty",
                        "Missing invoice accountingSupplierParty",
                    ),
                    (
                        "cac:AccountingCustomerParty",
                        "Missing invoice accountingCustomerParty",
                    ),
                    (monetary_tag, "Missing invoice LegalMonetaryTotal"),
                ]
                .iter()
                .find(|(tag, _)| *tag == child)
                .map_or_else(
                    || panic!("no message for {child}"),
                    |(_, message)| (*message).to_owned(),
                )
            };
            add(kind, child, op, document, Unset::Refused(message));
        }
    }

    // Written only when the child has a value.
    for parent in [
        "cac:BuyersItemIdentification",
        "cac:SellersItemIdentification",
        "cac:StandardItemIdentification",
        "cac:PartyIdentification",
    ] {
        add(parent, "cbc:ID", "write.invoice", invoice(|_| {}), OnlyWithValue);
    }
    add(
        "cac:PartyName",
        "cbc:Name",
        "write.invoice",
        invoice(|document| {
            document["accounting_supplier_party"] = json!({ "party": {} });
            document["accounting_customer_party"] = json!({ "party": {} });
        }),
        OnlyWithValue,
    );

    // Written with an empty value.
    add(
        "cac:AdditionalDocumentReference",
        "cbc:ID",
        "write.invoice",
        invoice(|document| {
            document["additional_document_references"] = json!([{ "document_type": "Terms" }]);
        }),
        Written("cbc:ID", ""),
    );
    for (parent, kind, op) in [
        ("cac:InvoiceLine", "Invoice", "write.invoice"),
        ("cac:CreditNoteLine", "CreditNote", "write.credit_note"),
        ("cac:DebitNoteLine", "DebitNote", "write.debit_note"),
    ] {
        add(
            parent,
            "cbc:ID",
            op,
            line_without(kind, "id"),
            Written("cbc:ID", ""),
        );
    }

    // Written with the value the port gives one that is not set.
    for (parent, kind, op) in [
        ("cac:InvoiceLine", "Invoice", "write.invoice"),
        ("cac:DebitNoteLine", "DebitNote", "write.debit_note"),
    ] {
        add(
            parent,
            "cbc:LineExtensionAmount",
            op,
            line_without(kind, "line_extension_amount"),
            Written("cbc:LineExtensionAmount", "0.00"),
        );
    }
    add(
        "cac:AllowanceCharge",
        "cbc:ChargeIndicator",
        "write.invoice",
        invoice(|document| {
            document["allowance_charges"] = json!([{ "amount": 5, "tax_category": category() }]);
        }),
        Written("cbc:ChargeIndicator", "false"),
    );
    add(
        "cac:AllowanceCharge",
        "cbc:Amount",
        "write.invoice",
        invoice(|document| {
            document["allowance_charges"] = json!([{ "charge_indicator": true, "tax_category": category() }]);
        }),
        Written("cbc:Amount", "0.00"),
    );
    add(
        "cac:LegalMonetaryTotal",
        "cbc:PayableAmount",
        "write.invoice",
        invoice(|document| document["legal_monetary_total"] = json!({})),
        Written("cbc:PayableAmount", "0.00"),
    );
    add(
        "cac:RequestedMonetaryTotal",
        "cbc:PayableAmount",
        "write.debit_note",
        changed("DebitNote", |document| {
            document["legal_monetary_total"] = json!({})
        }),
        Written("cbc:PayableAmount", "0.00"),
    );
    add(
        "cac:PaymentMeans",
        "cbc:PaymentMeansCode",
        "write.invoice",
        invoice(|document| document["payment_means"] = json!([{}])),
        Written("cbc:PaymentMeansCode", "1"),
    );
    add(
        "cac:Price",
        "cbc:PriceAmount",
        "write.invoice",
        invoice(|document| document["invoice_lines"][0]["price"] = json!({})),
        Written("cbc:PriceAmount", "0"),
    );

    // Refused: the schema requires the child and PHP writes the element without it.
    add(
        "cac:AdditionalItemProperty",
        "cbc:Name",
        "write.invoice",
        invoice(|document| {
            document["invoice_lines"][0]["item"]["additional_item_properties"] = json!([{ "value": "1" }]);
        }),
        refused("Missing AdditionalItemProperty Name"),
    );
    add(
        "cac:AddressLine",
        "cbc:Line",
        "write.invoice",
        invoice(|document| {
            document["accounting_supplier_party"]["party"]["postal_address"] =
                json!({ "address_lines": [{}] });
        }),
        refused("Missing AddressLine Line"),
    );
    add(
        "cac:ClassifiedTaxCategory",
        "cac:TaxScheme",
        "write.invoice",
        invoice(|document| {
            document["invoice_lines"][0]["item"]["classified_tax_category"] =
                json!({ "id": "S", "percent": 21 });
        }),
        refused("Missing taxcategory taxscheme"),
    );
    for (parent, key) in [
        ("cac:ContractDocumentReference", "contract_document_reference"),
        ("cac:DespatchDocumentReference", "despatch_document_reference"),
        ("cac:OriginatorDocumentReference", "originator_document_reference"),
        ("cac:ProjectReference", "project_reference"),
        ("cac:ReceiptDocumentReference", "receipt_document_reference"),
    ] {
        add(
            parent,
            "cbc:ID",
            "write.invoice",
            invoice(move |document| document[key] = json!({ "id": null })),
            refused(&format!("Missing {} ID", &parent[4..])),
        );
    }
    add(
        "cac:InvoiceDocumentReference",
        "cbc:ID",
        "write.invoice",
        invoice(|document| {
            document["billing_reference"] =
                json!({ "invoice_document_reference": { "issue_date": "2026-01-01" } });
        }),
        refused("Missing invoicedocumentreference originalinvoiceid"),
    );
    add(
        "cac:InvoiceLine",
        "cac:Item",
        "write.invoice",
        line_without("Invoice", "item"),
        refused("Missing InvoiceLine Item"),
    );
    add(
        "cac:OrderLineReference",
        "cbc:LineID",
        "write.invoice",
        invoice(|document| document["invoice_lines"][0]["order_line_reference"] = json!({})),
        refused("Missing OrderLineReference LineID"),
    );
    add(
        "cac:OrderReference",
        "cbc:ID",
        "write.invoice",
        invoice(|document| document["order_reference"] = json!({ "sales_order_id": "SO-1" })),
        refused("Missing OrderReference ID"),
    );
    add(
        "cac:PartyTaxScheme",
        "cac:TaxScheme",
        "write.invoice",
        invoice(|document| {
            document["accounting_supplier_party"]["party"]["party_tax_scheme"] =
                json!({ "company_id": "BE0123456789" });
        }),
        refused("Missing TaxScheme"),
    );
    add(
        "cac:TaxCategory",
        "cac:TaxScheme",
        "write.invoice",
        invoice(|document| {
            document["tax_total"] = json!({
                "tax_amount": 21,
                "tax_sub_totals": [{ "taxable_amount": 100, "tax_amount": 21, "tax_category": { "id": "S" } }],
            });
        }),
        refused("Missing taxcategory taxscheme"),
    );
    add(
        "cac:TaxSubtotal",
        "cbc:TaxAmount",
        "write.invoice",
        invoice(|document| {
            document["tax_total"] = json!({
                "tax_amount": 21,
                "tax_sub_totals": [{ "taxable_amount": 100, "tax_category": category() }],
            });
        }),
        refused("Missing taxsubtotal taxamount"),
    );
    add(
        "cac:TaxSubtotal",
        "cac:TaxCategory",
        "write.invoice",
        invoice(|document| {
            document["tax_total"] = json!({
                "tax_amount": 21,
                "tax_sub_totals": [{ "taxable_amount": 100, "tax_amount": 21 }],
            });
        }),
        refused("Missing taxsubtotal taxcategory"),
    );
    add(
        "cac:TaxTotal",
        "cbc:TaxAmount",
        "write.invoice",
        invoice(|document| document["tax_total"] = json!({})),
        refused("Missing taxtotal taxamount"),
    );
    cases
}

/// Whether the element `parent` holds `child`: as `<child/>` when `text` is empty, and otherwise
/// as the one that ends with `text` in it. The port writes one element a line, a space deeper than
/// its parent.
fn holds_child(xml: &str, parent: &str, child: &str, text: &str) -> bool {
    let opening = format!("<{parent}>");
    let lines: Vec<&str> = xml.lines().collect();
    let Some(start) = lines.iter().position(|line| line.trim_end().ends_with(&opening)) else {
        return false;
    };
    let indent = |line: &str| line.len() - line.trim_start().len();
    lines[start + 1..]
        .iter()
        .take_while(|line| indent(line) > indent(lines[start]))
        .any(|line| {
            let line = line.trim();
            (text.is_empty() && line == format!("<{child}/>"))
                || (line.starts_with(&format!("<{child}")) && line.ends_with(&format!(">{text}</{child}>")))
        })
}

#[test]
fn every_required_child_is_refused_or_written() {
    let assets = fixtures_dir().join("assets");
    let cases = cases();
    // The cases are the table: every required child of every element once.
    let table: BTreeSet<(&str, &str)> = REQUIRED_CHILDREN
        .iter()
        .flat_map(|(parent, children)| children.iter().map(move |child| (*parent, *child)))
        .collect();
    let covered: BTreeSet<(&str, &str)> = cases.iter().map(|case| (case.parent, case.child)).collect();
    assert_eq!(covered, table);

    let mut wrong = Vec::new();
    for case in &cases {
        let written = write_case(case.op, &json!({ "document": case.document }), &assets);
        match (&case.unset, written) {
            (Unset::Refused(message), Err(error)) if error.to_string() == *message => {}
            (Unset::Written(child, text), Ok(xml)) if holds_child(&xml, case.parent, child, text) => {}
            (Unset::OnlyWithValue, Ok(xml)) if !xml.contains(&format!("<{}", case.parent)) => {}
            (_, other) => wrong.push(format!(
                "{} without {}: {}",
                case.parent,
                case.child,
                other.map_or_else(
                    |error| format!("refused: {error}"),
                    |xml| xml
                        .lines()
                        .skip_while(|line| !line.contains(&format!("<{}", case.parent)))
                        .take(14)
                        .collect::<Vec<_>>()
                        .join(" / ")
                )
            )),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
