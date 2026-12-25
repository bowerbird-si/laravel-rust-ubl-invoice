# Peppol BIS Billing 3.0 and EN 16931

Set the identifiers, participant addresses, tax attributes and payment means that documents in these formats carry.

This page shows how to set the fields. The package writes UBL 2.1 XML and checks it against the UBL 2.1 schemas; it does not check the rules of EN 16931 or of Peppol BIS Billing 3.0. Run a validator for those before you send a document. Which codes and amounts a real invoice needs is for you to decide: nothing here is legal or tax advice.

## Identifiers

A document in one of these formats starts with a customization identifier and a profile identifier, and the type code says what it is:

```rust
use laravel_rust_ubl_invoice::{Invoice, InvoiceTypeCode};

let invoice = Invoice::new()
    .with_customization_id(
        "urn:cen.eu:en16931:2017#compliant#urn:fdc:peppol.eu:2017:poacc:billing:3.0",
    )
    .with_profile_id("urn:fdc:peppol.eu:2017:poacc:billing:01:1.0")
    .with_invoice_type_code(InvoiceTypeCode::INVOICE)
    .with_buyer_reference("BUYER-PO-2026");
```

The port writes the fields in the order of the UBL 2.1 schema and refuses what the schema refuses. The invoice example of the PHP package puts the supplier's account ID on the supplier party, which the schema has no place for: the port refuses that document with `UblError::Validation`. The customer party has the element (`AccountingParty::with_supplier_assigned_account_id`).

## Participant addresses (`EASCode`)

`Party::with_endpoint_id` takes the address and its scheme from `EASCode`. A numeric scheme is written with four digits: `0208` for the enterprise number and `9925` for the Belgian VAT number.

```rust
use laravel_rust_ubl_invoice::{EASCode, Party};

let supplier = Party::new()
    .with_endpoint_id("0000000000", EASCode::ENTERPRISE_NUMBER)
    .with_name("Acme Example BV");

let customer = Party::new()
    .with_endpoint_id("BE0000000001", EASCode::BELGIUM_VATNUMBER)
    .with_name("Beta Example NV");
```

## Attributes of the tax category and the payment means

`TaxCategory` gives its `cbc:ID` the attributes `schemeID="UNCL5305"` and `schemeName="Duty or tax or fee category"`, and `PaymentMeans` gives its `cbc:PaymentMeansCode` the attributes `listID`, `listName` and `listURI`. These are the defaults of the PHP package. A document that must not carry them takes an empty `Vec::new()`:

```rust
use laravel_rust_ubl_invoice::{Decimal, PaymentMeans, TaxCategory, TaxScheme, UNCL4461, UNCL5305};

let category = TaxCategory::new()
    .with_id(UNCL5305::STANDARD_RATE)
    .with_id_attributes(Vec::new())
    .with_percent(Decimal::from(21))
    .with_tax_scheme(TaxScheme::new().with_id("VAT"));

let payment = PaymentMeans::new()
    .with_payment_means_code(UNCL4461::SEPA_CREDIT_TRANSFER)
    .with_payment_means_code_attributes(Vec::new());
```

An attribute the UBL 2.1 schema does not declare on the element is refused, with the element and the attribute in the error. An identifier such as `cbc:ID` has the `scheme` attributes, a code such as `cbc:PaymentMeansCode` has the `list` attributes, and `cbc:CompanyLegalForm` has `languageID` and `languageLocaleID`.

## Tax category codes and exemption reasons

`UNCL5305` has the category codes, and `VatExemptionCode` has the reason codes that go with the categories that carry no tax. Set them on a `TaxCategory` or a `ClassifiedTaxCategory`:

```rust
use laravel_rust_ubl_invoice::{Decimal, TaxCategory, TaxScheme, UNCL5305, VatExemptionCode};

let category = TaxCategory::new()
    .with_id(UNCL5305::VAT_REVERSE_CHARGE)
    .with_id_attributes(Vec::new())
    .with_percent(Decimal::ZERO)
    .with_tax_exemption_reason_code(VatExemptionCode::VATEX_EU_AE)
    .with_tax_exemption_reason("Reverse charge")
    .with_tax_scheme(TaxScheme::new().with_id("VAT"));
```

Which category and which reason apply to a sale is a question for you or your adviser.

## Credit notes and debit notes

- `CreditNote` writes `cac:CreditNoteLine` with `cbc:CreditedQuantity`, the type code in `cbc:CreditNoteTypeCode` (`381` unless you set another), and no `cbc:DueDate`, which the schema of a credit note does not have. Link the credited invoice with `BillingReference` and `InvoiceDocumentReference`.
- `DebitNote` writes `cac:RequestedMonetaryTotal` and `cac:DebitNoteLine` with `cbc:DebitedQuantity`. It has no type code, due date, buyer reference, originator document reference or project reference in the schema, and the port leaves them out.

See [peppol_en16931.rs](../crates/laravel-rust-ubl-invoice/examples/peppol_en16931.rs) for a complete invoice with these identifiers, and [Migrating from PHP](migrating-from-php.md) for every difference from the PHP package.
