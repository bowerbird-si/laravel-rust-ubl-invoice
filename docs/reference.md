# Reference

The configuration, the limits, the error variants and the code lists of `laravel-rust-ubl-invoice`.

## Configuration

`UblInvoiceServiceProvider` fills `UblInvoiceConfig` from the environment. To change a value in code, set the same field in `Application::configure().with_config(...)`.

| Environment variable | Field | Default | Meaning |
| --- | --- | --- | --- |
| `UBL_INVOICE_CURRENCY` | `default_currency` | `"EUR"` | The `currencyID` of the amounts that `UblInvoiceService` writes. It does not set `cbc:DocumentCurrencyCode`, which is the document's own field |
| `UBL_INVOICE_MAX_XML_BYTES` | `max_xml_bytes` | `10485760` (10 MiB) | The largest XML input `Reader` accepts |
| `UBL_INVOICE_MAX_DEPTH` | `max_depth` | `64` | The deepest nesting of elements |
| `UBL_INVOICE_MAX_ELEMENTS` | `max_elements` | `100000` | The most elements in one document |
| `UBL_INVOICE_MAX_ATTRIBUTES_PER_ELEMENT` | `max_attributes_per_element` | `64` | The most attributes on one element, namespace declarations counted |
| `UBL_INVOICE_MAX_TEXT_BYTES` | `max_text_bytes` | `10485760` (10 MiB) | The most text kept while reading: character data, CDATA and attributes, with the name and the value of a namespace declaration |
| `UBL_INVOICE_ALLOW_FILE_ATTACHMENTS` | `allow_file_attachments` | `false` | Whether the generator may read a file for an attachment |
| `UBL_INVOICE_MAX_ATTACHMENT_BYTES` | `max_attachment_bytes` | `10485760` (10 MiB) | The largest file read for an attachment |

In `laravel-rust-ubl-invoice-core`, `GeneratorConfig::new()` has `allow_file_attachments = true`, as the PHP package does, and `ReaderLimits::new()` has the limits of the table. The Laravel adapter turns file attachments off.

## Errors

`UblError` is `#[non_exhaustive]`. Match `_` for variants added later.

| Variant | When | What the message holds |
| --- | --- | --- |
| `Validation(String)` | A required field is missing in `validate()`, or the generator finds what the UBL 2.1 schema refuses | The element: `Missing TaxScheme`, `Invoice has no line; the UBL 2.1 schema requires at least one cac:InvoiceLine`, `AccountingSupplierParty has no SupplierAssignedAccountID in UBL 2.1; the customer party has` |
| `InvalidNumber` | `Decimal::from_f64` gets `NaN` or an infinity | Nothing else |
| `InvalidDecimal` | `Decimal::parse` gets text that is not an xsd:decimal | Nothing of the text |
| `InvalidDateTime(String)` | A date or a time is not valid | The reason |
| `InvalidXmlCharacter { element, code }` | A value to write holds a character XML 1.0 does not allow | The element and the code point |
| `InvalidAttributeName { element }` | An attribute name is not an XML name without a prefix, or is `xmlns` | The element |
| `DuplicateAttribute { element }` | Two attributes with one name on one element | The element |
| `UndeclaredAttribute { element, attribute }` | An attribute the UBL 2.1 schema does not declare on the element | The element and the attribute |
| `DisallowedDtd` | The document has a `<!DOCTYPE>` declaration | Nothing else |
| `LimitExceeded { kind, limit }` | A limit of `ReaderLimits` or of `GeneratorConfig` is passed | The kind of limit and the limit |
| `XmlParse(String)` | The XML is not well formed, or a date, time, number or boolean is not of its type | The reason and the byte offset; for a value that is not of its type, the element. Never the text of the document |
| `UnsupportedDocument(String)` | The root is not `Invoice`, `CreditNote` or `DebitNote` of UBL | A fixed text |
| `UnsupportedXmlDeclaration(String)` | The document declares another XML version than 1.0, or another encoding than UTF-8 | A fixed text |
| `UnexpectedDocumentKind { expected, actual }` | `parse_invoice` gets a credit note or a debit note, and so on | The two kinds |
| `FileAttachmentsDisabled` | `Attachment::with_file_path` is used while file attachments are off | Nothing else |
| `AttachmentIo(String)` | An attachment file cannot be opened or read | The path and the error of the system |
| `InvalidBase64(String)` | Base64 text cannot be decoded | The reason |

`LimitKind` is `MaxXmlBytes`, `MaxDepth`, `MaxElements`, `MaxAttributesPerElement`, `MaxNamespaceDeclarations`, `MaxTextBytes` or `MaxAttachmentBytes`. At most 256 namespace declarations are in scope at one time: `MAX_NAMESPACE_DECLARATIONS` in the core crate, not a field of `ReaderLimits`, because a document has a handful in scope, whatever their number in all, and every lookup of a name walks the declarations that are in scope.

No error of the reader holds the text of the document, and `Debug` of a `Decimal` prints no digit. `AttachmentIo` holds the path that the application gave, not one from a document.

## The schemas

The generator writes the children of every element in the order of the UBL 2.1 schemas (`UBL-Invoice-2.1.xsd`, `UBL-CreditNote-2.1.xsd`, `UBL-DebitNote-2.1.xsd` and `UBL-CommonAggregateComponents-2.1.xsd`). It refuses:

- an invoice, a credit note or a debit note without a line;
- a document reference or an order reference without ID, an address line without its line, a tax scheme missing from a party's tax scheme or from a tax category, an additional item property without a name, and an invoice line without an item;
- an attachment whose text is not base64;
- a supplier account ID on the supplier party, an invoice period or an order line reference on a debit note line, and an attribute the schema does not declare on the element.

`tests/required_children.rs` goes through the schemas once more: for every element with a required child that the port writes, it checks that the port refuses a document without it or always writes it.

The generator checks the elements and their attributes, not the range of a value. An amount of more digits than the schema's type accepts is written, as PHP writes it: `Decimal::parse("15000000000000000000000000.00")` is a valid decimal here and not under the schema.

The namespaces are those of UBL: `urn:oasis:names:specification:ubl:schema:xsd:Invoice-2` for an invoice, with `CommonBasicComponents-2` and `CommonAggregateComponents-2`.

## Code lists

Every code list of `num-num/ubl-invoice` v2.4.1 is a type with constants and an `ALL` slice.

| Type | Standard | Constants |
| --- | --- | --- |
| `InvoiceTypeCode` | UNCL1001 (`380`, `381`, `383`, `384`, `386`, `389`, `261`) | 7 |
| `UNCL5305` | Tax category codes (`S`, `Z`, `E`, `AE`, `K`, `G`, `O`, `L`, `M`, `B`) | 11 |
| `UNCL4461` | Payment means codes (`1`..`97`, `ZZZ`) | 82 |
| `UnitCode` | UNECE Recommendation 20 unit codes (`C62`, `H87`, `HUR`, ...) | 16 |
| `EASCode` | Peppol Electronic Address Scheme codes (`0002`..`9959`) | 89 |
| `ICDCode` | ISO 6523 ICD scheme codes (`0002`..`0238`) | 233 |
| `VatExemptionCode` | CEF VATEX exemption reason codes (`VATEX-EU-*`) | 57 |
| `Schema` | The UBL namespaces, in Clark notation and as URIs | 10 |
