# Reference

Configuration keys, reader and generator limits, error variants, and bundled OASIS/Peppol code-list constants for `laravel-rust-ubl-invoice`.

## Environment variables and `UblInvoiceConfig`

`UblInvoiceServiceProvider` populates `UblInvoiceConfig` from environment variables. Override any field in `Application::configure().with_config(...)`.

| Environment variable | Field | Default | Description |
| --- | --- | --- | --- |
| `UBL_INVOICE_CURRENCY` | `default_currency` | `"EUR"` | Default ISO 4217 currency ID used by `UblInvoiceService` |
| `UBL_INVOICE_MAX_XML_BYTES` | `max_xml_bytes` | `10485760` (10 MiB) | Maximum raw XML input size accepted by `Reader` |
| `UBL_INVOICE_MAX_DEPTH` | `max_depth` | `64` | Maximum XML element nesting depth |
| `UBL_INVOICE_MAX_ELEMENTS` | `max_elements` | `100000` | Maximum total XML elements in one document |
| `UBL_INVOICE_MAX_ATTRIBUTES_PER_ELEMENT` | `max_attributes_per_element` | `64` | Maximum attributes on a single XML element |
| `UBL_INVOICE_MAX_TEXT_BYTES` | `max_text_bytes` | `10485760` (10 MiB) | Maximum cumulative text/CDATA bytes stored while parsing |
| `UBL_INVOICE_ALLOW_FILE_ATTACHMENTS` | `allow_file_attachments` | `false` | Whether `Attachment::with_file_path` may read local files |
| `UBL_INVOICE_MAX_ATTACHMENT_BYTES` | `max_attachment_bytes` | `10485760` (10 MiB) | Maximum file size read when file attachments are enabled |

In `laravel-rust-ubl-invoice-core`, `GeneratorConfig::default()` sets `allow_file_attachments = true` for direct parity with `num-num/ubl-invoice`; the Laravel adapter sets it to `false` by default.

## Error variants (`UblError`)

`UblError` is `#[non_exhaustive]`:

| Variant | Trigger |
| --- | --- |
| `UblError::Validation(String)` | Required field missing during `validate()` or XML generation |
| `UblError::InvalidNumber` | Non-finite float (`NaN` or infinite) passed to formatter or generator |
| `UblError::InvalidDateTime(String)` | Invalid calendar date or time string |
| `UblError::DisallowedDtd` | XML input contains a `<!DOCTYPE ...>` declaration |
| `UblError::LimitExceeded { kind, limit }` | Input size, depth, element count, attribute count, text size, or attachment size exceeded |
| `UblError::XmlParse(String)` | Malformed XML, invalid UTF-8, or disallowed entity reference |
| `UblError::UnsupportedDocument(String)` | Root element is not UBL 2 `Invoice`, `CreditNote`, or `DebitNote` |
| `UblError::UnexpectedDocumentKind { expected, actual }` | Typed reader method parsed a different UBL document kind |
| `UblError::FileAttachmentsDisabled` | `Attachment::with_file_path` used while `allow_file_attachments` is `false` |
| `UblError::AttachmentIo(String)` | Attachment file could not be opened or read |
| `UblError::InvalidBase64(String)` | Malformed base64 payload in `Attachment::decoded_bytes()` |

## Bundled code lists

Every code list from `num-num/ubl-invoice` v2.4.1 is available as typed constants and an `ALL` slice:

| Type | Standard | Constants |
| --- | --- | --- |
| `InvoiceTypeCode` | UNCL1001 (`380`, `381`, `383`, `384`, `386`, `389`, `261`) | 7 |
| `UNCL5305` | UNCL5305 VAT category codes (`S`, `Z`, `E`, `AE`, `K`, `G`, `O`, `L`, `M`, `B`) | 11 |
| `UNCL4461` | UNCL4461 payment means codes (`1`..`97`, `ZZZ`) | 82 |
| `UnitCode` | UNECE Recommendation 20 unit codes (`C62`, `H87`, `HUR`, ...) | 16 |
| `EASCode` | Peppol Electronic Address Scheme codes (`0002`..`9959`) | 89 |
| `ICDCode` | ISO 6523 ICD scheme codes (`0002`..`0238`) | 233 |
| `VatExemptionCode` | CEF VATEX exemption reason codes (`VATEX-EU-*`) | 57 |
| `Schema` | OASIS UBL 2 Clark-notation and raw namespace URIs | 5 |
