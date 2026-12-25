//! The snippets of [docs/peppol-and-en16931.md](../../../docs/peppol-and-en16931.md) and of "The
//! currency" in [docs/getting-started.md](../../../docs/getting-started.md), compiled and run: the
//! statements of each block are the statements of a function here.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use laravel_rust_ubl_invoice::{
    AccountingParty, Decimal, EASCode, Generator, Invoice, InvoiceLine, InvoiceTypeCode, Item,
    LegalMonetaryTotal, Party, PaymentMeans, TaxCategory, TaxScheme, TaxSubTotal, TaxTotal, UNCL4461,
    UNCL5305, UblDate, VatExemptionCode,
};

/// Two parties, for the snippets that are not about them.
fn parties() -> (AccountingParty, AccountingParty) {
    (
        AccountingParty::new().with_party(Party::new().with_name("S")),
        AccountingParty::new().with_party(Party::new().with_name("C")),
    )
}

/// The invoice of a snippet with everything a document needs around it.
fn completed(invoice: Invoice, parties: (AccountingParty, AccountingParty)) -> Invoice {
    let (supplier, customer) = parties;
    invoice
        .with_id("INV-1")
        .with_issue_date(UblDate::from_ymd(2026, 1, 15).unwrap())
        .with_accounting_supplier_party(supplier)
        .with_accounting_customer_party(customer)
        .with_legal_monetary_total(LegalMonetaryTotal::new().with_payable_amount(Decimal::ZERO))
        .with_invoice_lines(vec![
            InvoiceLine::new()
                .with_id("1")
                .with_line_extension_amount(Decimal::ZERO)
                .with_item(Item::new().with_name("Advisory hours")),
        ])
}

/// The XML that the generator writes for a completed invoice of a snippet, in EUR.
fn written(invoice: Invoice, parties: (AccountingParty, AccountingParty)) -> String {
    Generator::invoice(&completed(invoice, parties), "EUR").unwrap()
}

/// "The currency" of [docs/getting-started.md](../../../docs/getting-started.md): the statements
/// of its block, on an invoice that is complete.
#[test]
fn the_currency_snippet() {
    use laravel_rust_ubl_invoice::{Generator, Invoice, UblError};

    /// Writes an invoice in USD: its amounts and its document currency say so.
    pub fn invoice_in_usd(invoice: Invoice) -> Result<String, UblError> {
        let invoice = invoice.with_document_currency_code("USD");
        Generator::invoice(&invoice, "USD")
    }

    let xml = invoice_in_usd(completed(Invoice::new(), parties())).unwrap();
    assert!(xml.contains("<cbc:DocumentCurrencyCode>USD</cbc:DocumentCurrencyCode>"));
    assert!(xml.contains(r#"<cbc:PayableAmount currencyID="USD">0.00</cbc:PayableAmount>"#));
    assert!(!xml.contains(r#"currencyID="EUR""#), "{xml}");

    // The currency argument alone does not set the document currency: EUR there, USD on the amounts.
    let xml = Generator::invoice(&completed(Invoice::new(), parties()), "USD").unwrap();
    assert!(xml.contains("<cbc:DocumentCurrencyCode>EUR</cbc:DocumentCurrencyCode>"));
    assert!(xml.contains(r#"<cbc:PayableAmount currencyID="USD">0.00</cbc:PayableAmount>"#));
}

/// The invoice of a snippet with a tax total around its tax category. The generator requires the
/// amounts of a subtotal.
fn with_tax_total(invoice: Invoice, category: TaxCategory, tax: Decimal) -> String {
    let subtotal = TaxSubTotal::new()
        .with_taxable_amount(Decimal::from(100))
        .with_tax_amount(tax.clone())
        .with_tax_category(category);
    written(
        invoice.with_tax_total(TaxTotal::new().with_tax_amount(tax).add_tax_sub_total(subtotal)),
        parties(),
    )
}

#[test]
fn identifiers_snippet() {
    let invoice = Invoice::new()
        .with_customization_id("urn:cen.eu:en16931:2017#compliant#urn:fdc:peppol.eu:2017:poacc:billing:3.0")
        .with_profile_id("urn:fdc:peppol.eu:2017:poacc:billing:01:1.0")
        .with_invoice_type_code(InvoiceTypeCode::INVOICE)
        .with_buyer_reference("BUYER-PO-2026");

    // In the order of the schema: customization, profile, ID, type code, buyer reference.
    let xml = written(invoice, parties());
    let positions = [
        xml.find("urn:cen.eu:en16931:2017#compliant#urn:fdc:peppol.eu:2017:poacc:billing:3.0"),
        xml.find("urn:fdc:peppol.eu:2017:poacc:billing:01:1.0"),
        xml.find("<cbc:ID>INV-1</cbc:ID>"),
        xml.find("<cbc:InvoiceTypeCode>380</cbc:InvoiceTypeCode>"),
        xml.find("<cbc:BuyerReference>BUYER-PO-2026</cbc:BuyerReference>"),
    ];
    assert!(
        positions
            .windows(2)
            .all(|pair| pair[0].unwrap() < pair[1].unwrap()),
        "{xml}"
    );
}

#[test]
fn participant_addresses_snippet() {
    let supplier = Party::new()
        .with_endpoint_id("0000000000", EASCode::ENTERPRISE_NUMBER)
        .with_name("Acme Example BV");

    let customer = Party::new()
        .with_endpoint_id("BE0000000001", EASCode::BELGIUM_VATNUMBER)
        .with_name("Beta Example NV");

    let xml = written(
        Invoice::new(),
        (
            AccountingParty::new().with_party(supplier),
            AccountingParty::new().with_party(customer),
        ),
    );
    // A numeric scheme is written with four digits.
    assert!(
        xml.contains(r#"<cbc:EndpointID schemeID="0208">0000000000</cbc:EndpointID>"#),
        "{xml}"
    );
    assert!(xml.contains(r#"<cbc:EndpointID schemeID="9925">BE0000000001</cbc:EndpointID>"#));
}

#[test]
fn attributes_snippet() {
    let category = TaxCategory::new()
        .with_id(UNCL5305::STANDARD_RATE)
        .with_id_attributes(Vec::new())
        .with_percent(Decimal::from(21))
        .with_tax_scheme(TaxScheme::new().with_id("VAT"));

    let payment = PaymentMeans::new()
        .with_payment_means_code(UNCL4461::SEPA_CREDIT_TRANSFER)
        .with_payment_means_code_attributes(Vec::new());

    // No attribute on either.
    let xml = with_tax_total(
        Invoice::new().with_payment_means(vec![payment]),
        category,
        Decimal::from(21),
    );
    assert!(xml.contains("<cbc:ID>S</cbc:ID>"), "{xml}");
    assert!(
        xml.contains(&format!(
            "<cbc:PaymentMeansCode>{}</cbc:PaymentMeansCode>",
            UNCL4461::SEPA_CREDIT_TRANSFER
        )),
        "{xml}"
    );
}

#[test]
fn the_defaults_of_the_php_package_carry_the_attributes() {
    let category = TaxCategory::new()
        .with_percent(Decimal::from(21))
        .with_tax_scheme(TaxScheme::new().with_id("VAT"));
    let payment = PaymentMeans::new().with_payment_means_code(UNCL4461::SEPA_CREDIT_TRANSFER);
    let xml = with_tax_total(
        Invoice::new().with_payment_means(vec![payment]),
        category,
        Decimal::from(21),
    );
    assert!(
        xml.contains(r#"<cbc:ID schemeID="UNCL5305" schemeName="Duty or tax or fee category">"#),
        "{xml}"
    );
    assert!(xml.contains(r#"<cbc:PaymentMeansCode listID="UN/ECE 4461" listName="Payment Means""#));
}

#[test]
fn exemption_snippet() {
    let category = TaxCategory::new()
        .with_id(UNCL5305::VAT_REVERSE_CHARGE)
        .with_id_attributes(Vec::new())
        .with_percent(Decimal::ZERO)
        .with_tax_exemption_reason_code(VatExemptionCode::VATEX_EU_AE)
        .with_tax_exemption_reason("Reverse charge")
        .with_tax_scheme(TaxScheme::new().with_id("VAT"));

    // The category code, a percent of zero, and the reason code and its text, in the order of the
    // schema.
    let xml = with_tax_total(Invoice::new(), category, Decimal::ZERO);
    let positions = [
        xml.find("<cbc:ID>AE</cbc:ID>"),
        xml.find("<cbc:Percent>0.00</cbc:Percent>"),
        xml.find("<cbc:TaxExemptionReasonCode>VATEX-EU-AE</cbc:TaxExemptionReasonCode>"),
        xml.find("<cbc:TaxExemptionReason>Reverse charge</cbc:TaxExemptionReason>"),
    ];
    assert!(
        positions
            .windows(2)
            .all(|pair| pair[0].unwrap() < pair[1].unwrap()),
        "{xml}"
    );
}
