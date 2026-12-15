# Peppol BIS Billing 3.0 and EN 16931

Configure customization IDs, Peppol participant endpoints, VAT category attributes, exemption codes, and payment means for European e-invoicing.

## Profile headers

EN 16931 and Peppol BIS Billing 3.0 documents require explicit customization and profile identifiers on `Invoice` or `CreditNote`:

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

## Participant endpoints (`EASCode`)

Attach electronic addresses with `Party::with_endpoint_id(endpoint_id, scheme_id)` using constants from `EASCode`. Numeric scheme identifiers are zero-padded to four digits during serialization (for example `"0208"` for Belgian enterprise numbers and `"9925"` for Belgian VAT identifiers):

```rust
use laravel_rust_ubl_invoice::{EASCode, Party};

let supplier = Party::new()
    .with_endpoint_id("0000000000", EASCode::ENTERPRISE_NUMBER)
    .with_name("Acme Example BV");

let customer = Party::new()
    .with_endpoint_id("BE0000000001", EASCode::BELGIUM_VATNUMBER)
    .with_name("Beta Example NV");
```

## Omitting legacy UBL 2.0 attributes

By default, `TaxCategory` emits `schemeID="UNCL5305"` and `schemeName="Duty or tax or fee category"` on `cbc:ID`, and `PaymentMeans` emits `listID`/`listName`/`listURI` on `cbc:PaymentMeansCode` for compatibility with UBL 2.0/2.1 defaults.

EN 16931 and Peppol BIS Billing 3.0 reject those legacy attributes. Pass an empty `Vec::new()` to omit them:

```rust
use laravel_rust_ubl_invoice::{PaymentMeans, TaxCategory, TaxScheme, UNCL4461, UNCL5305};

let category = TaxCategory::new()
    .with_id(UNCL5305::STANDARD_RATE)
    .with_id_attributes(Vec::new())
    .with_percent(21.0)
    .with_tax_scheme(TaxScheme::new().with_id("VAT"));

let payment = PaymentMeans::new()
    .with_payment_means_code(UNCL4461::SEPA_CREDIT_TRANSFER)
    .with_payment_means_code_attributes(Vec::new());
```

## VAT exemptions and reverse charge

Use `UNCL5305` category codes together with `VatExemptionCode` constants on `TaxCategory` or `ClassifiedTaxCategory`:

```rust
use laravel_rust_ubl_invoice::{TaxCategory, TaxScheme, UNCL5305, VatExemptionCode};

let reverse_charge = TaxCategory::new()
    .with_id(UNCL5305::VAT_REVERSE_CHARGE)
    .with_id_attributes(Vec::new())
    .with_percent(0.0)
    .with_tax_exemption_reason_code(VatExemptionCode::VATEX_EU_AE)
    .with_tax_exemption_reason("Reverse charge")
    .with_tax_scheme(TaxScheme::new().with_id("VAT"));
```

## Credit notes and debit notes

- `CreditNote` defaults its type code to `InvoiceTypeCode::CREDIT_NOTE` (`381`), supports self-billing credit notes (`InvoiceTypeCode::SELF_BILLING_CREDIT_NOTE`, `261`), serializes lines as `cac:CreditNoteLine` with `cbc:CreditedQuantity`, and omits `cbc:DueDate`. Link the credited invoice through `BillingReference` and `InvoiceDocumentReference`.
- `DebitNote` serializes monetary totals as `cac:RequestedMonetaryTotal`, lines as `cac:DebitNoteLine` with `cbc:DebitedQuantity`, and omits `*TypeCode` and `cbc:DueDate`.

See [peppol_en16931.rs](../crates/laravel-rust-ubl-invoice/examples/peppol_en16931.rs) for a complete runnable Peppol BIS Billing 3.0 invoice.
