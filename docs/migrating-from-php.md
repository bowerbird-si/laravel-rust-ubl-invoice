# Migrating from PHP (`num-num/ubl-invoice`)

Map PHP `num-num/ubl-invoice` v2.4.1 classes and methods to `laravel-rust-ubl-invoice` and review every deliberate difference between the two ports.

## Side-by-side comparison

PHP:

```php
$invoice = (new \NumNum\UBL\Invoice())
    ->setId('INV-2026-0001')
    ->setIssueDate(new \DateTime('2026-01-15'))
    ->setAccountingSupplierParty($supplier)
    ->setAccountingCustomerParty($customer)
    ->setLegalMonetaryTotal($totals)
    ->setInvoiceLines([$line]);

$xml = \NumNum\UBL\Generator::invoice($invoice, 'EUR');
$parsed = \NumNum\UBL\Reader::ubl()->parse($xml);
```

Rust:

```rust
use laravel_rust_ubl_invoice::{Generator, Invoice, Reader, UblDate, UblError};

fn roundtrip(
    supplier: laravel_rust_ubl_invoice::AccountingParty,
    customer: laravel_rust_ubl_invoice::AccountingParty,
    totals: laravel_rust_ubl_invoice::LegalMonetaryTotal,
    line: laravel_rust_ubl_invoice::InvoiceLine,
) -> Result<Invoice, UblError> {
    let invoice = Invoice::new()
        .with_id("INV-2026-0001")
        .with_issue_date(UblDate::from_ymd(2026, 1, 15)?)
        .with_accounting_supplier_party(supplier)
        .with_accounting_customer_party(customer)
        .with_legal_monetary_total(totals)
        .with_invoice_lines(vec![line]);

    let xml = Generator::invoice(&invoice, "EUR")?;
    Reader::new().parse_invoice(&xml)
}
```

## API mapping

| PHP (`NumNum\UBL\*`) | Rust (`laravel_rust_ubl_invoice::*`) |
| --- | --- |
| `Generator::invoice($inv, 'EUR')` | `Generator::invoice(&inv, "EUR")?` |
| `Generator::creditNote($cn, 'EUR')` | `Generator::credit_note(&cn, "EUR")?` |
| `Generator::debitNote($dn, 'EUR')` | `Generator::debit_note(&dn, "EUR")?` |
| `Reader::ubl()->parse($xml)` | `Reader::new().parse(&xml)?` (returns `UblDocument`) |
| `(new Invoice())->setId('...')` | `Invoice::new().with_id("...")` |
| `new \DateTime('2026-01-15')` | `UblDate::from_ymd(2026, 1, 15)?` |
| `(new TaxCategory())->setId('S', [])` | `TaxCategory::new().with_id("S").with_id_attributes(Vec::new())` |
| `(new PaymentMeans())->setPaymentMeansCode('58', [])` | `PaymentMeans::new().with_payment_means_code("58").with_payment_means_code_attributes(Vec::new())` |
| `NumberFormatter::format($n, 2)` | `NumberFormatter::format_default(n, Some(2))?` |
| `EASCode::ÖSTERREICHISCHE_...` | `EASCode::OESTERREICHISCHE_...` (ASCII identifier; value unchanged) |

## Deliberate differences from PHP

These differences correspond to the `diverged` rows in [parity.toml](../parity.toml):

1. **Bounded XML reader with DTD rejection (`reader.limits_and_dtd`):** `Reader::new()` returns a typed Rust reader configured with `ReaderLimits` (10 MiB input, depth 64, 100,000 elements, 64 attributes per element, 10 MiB text) and rejects `<!DOCTYPE>` declarations and unknown entities instead of exposing a `Sabre\Xml\Service`.
2. **DebitNote reading (`reader.parse_debit_note`):** `Reader` reads `cac:RequestedMonetaryTotal` (falling back to `cac:LegalMonetaryTotal`) and allows optional `cac:TaxTotal`, so generated UBL 2.1 `DebitNote` documents round-trip cleanly.
3. **Round-trip deserialization fixes (`reader.roundtrip_field_fixes`):**
   - Missing `cbc:IssueTime` remains `None` instead of being filled with the current time.
   - `<cbc:CopyIndicator>false</cbc:CopyIndicator>` parses as `Some(false)`.
   - `LegalMonetaryTotal::payable_rounding_amount()` reads `cbc:PayableRoundingAmount`.
   - Line `unitCode` and `unitCodeListID` are read from the attributes on `cbc:InvoicedQuantity` / `cbc:CreditedQuantity` / `cbc:DebitedQuantity`.
   - `Delivery::delivery_location()`, `Delivery::delivery_party()`, `AccountingParty::accounting_contact()`, `Contact::id()`, `Invoice::project_reference()`, and `Item::additional_item_properties()` are decoded into their typed structs.
4. **No Doctrine collection helper (`reader.helper`):** `ReaderHelper` is not ported; `Reader` parses streaming XML events directly into typed Rust structs.
5. **Attachments (`attachment.file_path`):** `Attachment::from_bytes` encodes raw bytes in memory without touching disk. Local file reads via `Attachment::with_file_path` are bounded by `GeneratorConfig::max_attachment_bytes` (disabled by default in the Laravel adapter) and detect MIME types from magic bytes and file extensions rather than `libmagic`.
6. **Thread safety:** Currency ID is passed per call (`Generator::invoice(&inv, "EUR")`) or stored on `UblInvoiceService` with no global mutable static state.
