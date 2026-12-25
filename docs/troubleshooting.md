# Troubleshooting

Find the error you got, what caused it and what to change. No error message holds the text of the document.

## The generator refuses the document

| Message | Cause | Change |
| --- | --- | --- |
| `Missing invoice id` and the other `Missing invoice …` messages | `Invoice::validate` did not get its ID, issue date, type code, supplier, customer, lines or monetary total | Set them before you call `validate()` |
| `Invalid invoice issueDate` | The issue date is not a date | Build it with `UblDate::from_ymd` |
| `Missing taxcategory id` | A `TaxCategory` or `ClassifiedTaxCategory` has neither an ID nor a percent | Set `with_id(UNCL5305::STANDARD_RATE)` or `with_percent(21)` |
| `Missing taxcategory taxscheme`, `Missing TaxScheme` | The UBL 2.1 schema requires a tax scheme under a tax category and under a party's tax scheme; PHP writes the document without one | Set `with_tax_scheme(TaxScheme::new().with_id("VAT"))` |
| `Missing taxtotal taxamount`, `Missing taxsubtotal taxableAmount`, `Missing taxsubtotal taxamount`, `Missing taxsubtotal taxcategory` | A total or a subtotal is missing an amount or its category | Set every amount, and the category of the subtotal |
| `Invoice has no line; the UBL 2.1 schema requires at least one cac:InvoiceLine`, and the same for `CreditNote` and `DebitNote` | A document without a line. The schema requires at least one in each of the three, and PHP writes it | Add a line with `with_invoice_lines`, `with_credit_note_lines` or `with_debit_note_lines` |
| `Missing InvoiceLine Item` | An invoice line has no item, which the schema requires. A credit note line and a debit note line may be without one | Set `with_item(Item::new().with_name(…))` |
| `Missing AddressLine Line` | An address line has no text, also under a delivery location. PHP writes an empty `cac:AddressLine` there | Set `with_line`, or leave the address line out |
| `Missing ContractDocumentReference ID` and the same for the order, despatch, receipt, originator and project reference | A reference without its ID | Set the ID, or leave the reference out |
| `Missing AdditionalItemProperty Name` | An additional item property without a name | Set the name |
| `Missing invoicedocumentreference originalinvoiceid`, `Missing billingreference invoicedocumentreference` | A billing reference without the invoice it names | Set `with_original_invoice_id` |
| `Missing OrderLineReference LineID` | An order line reference without its line ID | Set `with_line_id` |
| `AccountingSupplierParty has no SupplierAssignedAccountID in UBL 2.1; the customer party has` | The supplier's account ID is set on the supplier party, where the schema has no place for it. The README example of the PHP package does this | Move it to the customer party, or leave it out |
| `DebitNoteLine has no InvoicePeriod in UBL 2.1; an invoice line and a credit note line have`, and the same for `OrderLineReference` | A debit note line carries an element that the schema gives only to the other two lines | Leave it out, or move the line to an invoice or a credit note |
| `cbc:ID has no attribute listID in UBL 2.1` and the same for another element or attribute | An attribute the schema does not declare on the element. An identifier has the `scheme` attributes, a code the `list` attributes, and `cbc:CompanyLegalForm` has `languageID` | Use an attribute of the schema, such as `schemeID` or `languageID` |
| `invalid base64 data: …` | The text of an attachment is not base64. PHP writes it as it is | Pass the bytes to `Attachment::from_bytes` |
| `cbc:Note contains a character XML 1.0 does not allow (U+000B)` and the same for another element | A value holds a control character that XML 1.0 does not allow | Remove the character before you set the value |
| `cbc:ID has an attribute name that is not an XML name without a prefix`, `cbc:ID has two attributes with the same name` | A bad attribute list | Give each attribute an XML name, once |
| `non-finite numeric value cannot be written to UBL XML` | `Decimal::from_f64` got `NaN` or an infinity | Check the number before you convert it |

## The document differs from what PHP writes

| Symptom | Cause | Change |
| --- | --- | --- |
| The order of the elements differs | The port writes in the order of the UBL 2.1 schemas. PHP writes the document references of an invoice, and parts of a credit note, in another order | Nothing, if the receiver goes by the schema. See [Migrating from PHP](migrating-from-php.md) |
| An amount has other digits | PHP prints the digits of its float; the port prints the exact decimal. `format(1e23, 2)` is `99999999999999991611392.00` in PHP | Give the digits as text: `Decimal::parse("19.99")` |
| A debit note has no buyer reference, originator reference or project reference | The schema of a DebitNote has no place for them | Nothing to change; PHP writes elements the schema refuses |
| `cbc:DurationMeasure` of a settlement period is another number | The port writes the days between the two dates; PHP the days left after whole months | Nothing to change |
| An empty `cbc:BuyerReference` is missing | An empty buyer reference is left out, as PHP's `!= null` leaves it out | Give it text, or nothing |
| `cbc:DueDate` is missing on a credit note or a debit note | The schemas of the two have no due date | Give the payment date on the `PaymentMeans` |
| The amount of the payment terms has another `currencyID` | The port writes the currency of the call on every amount. PHP writes `EUR` on this one, whatever the currency of the invoice | Nothing to change |
| `cbc:TaxExemptionReason` of a classified tax category is there, or missing | The port writes `cbc:TaxExemptionReasonCode` when a code is set and `cbc:TaxExemptionReason` when a reason is set. PHP writes both only under a code, the reason as an empty element when there is none | Nothing to change |

## The reader refuses the document

| Message | Cause | Change |
| --- | --- | --- |
| `XML DOCTYPE and DTD declarations are disallowed` | The document has a `<!DOCTYPE …>` declaration | Refuse the payload. A UBL document needs no DTD |
| `unsupported XML version or encoding: only XML 1.0 in UTF-8 is read` | The declaration says another version, or another encoding than UTF-8 | Convert the document to UTF-8 first |
| `safety limit exceeded: maximum XML element nesting depth (limit 64)` and the other limits | The document is deeper, larger or longer than `ReaderLimits` allows | Raise that one limit on the reader or with `UBL_INVOICE_MAX_…` if the document is expected |
| `XML parse error: cbc:IssueDate is not a date`, `… is not a time`, `… is not a decimal number`, `… is not true or false`, `… is not a whole number` | A typed element holds text that is not of its type: `2026-02-30`, `2026-2-3`, `1,5`, `381abc`, `yes`. PHP reads most of these | Fix the document; the error names the element |
| `XML parse error: the document uses a namespace prefix that is not declared` | A prefix without a declaration | Fix the document |
| `unsupported UBL root element: not an Invoice, a CreditNote or a DebitNote in a UBL namespace` | The root is another element, or in another namespace | Send the document to a reader for its kind |
| `XML parse error: cac:AllowanceCharge has no cbc:ChargeIndicator, which the UBL 2.1 schema requires` | An allowance or charge without its indicator. PHP reads an allowance | Fix the document |
| `expected UBL Invoice, got CreditNote` | `parse_invoice` got another kind | Call `parse` and match on `UblDocument` |
| `safety limit exceeded: maximum namespace declarations (limit 256)` | More than 256 `xmlns` declarations in scope at one time, on the open elements together. On one element they count as attributes, so more than 64 there is the attribute limit | A document needs a handful. Refuse the payload |
| `XML parse error: the document holds a reference to an entity that is not defined (byte N)`, `… the document holds a character reference that is not valid (byte N)` | The document uses `&name;` for a name XML does not define, or a character reference of another form, such as `&#+65;` | Fix the document; the offset is where the reference ends |
| `XML parse error: the document declares a namespace prefix with an empty namespace name, which XML forbids`, `… the document declares a namespace name that is not a URI`, `… a processing instruction has the reserved target xml, in another case`, `… the document uses the namespace prefix xmlns, which is reserved`, `… the document binds a reserved namespace prefix`, `… the document has two attributes with one name in one namespace, which XML forbids`, `… malformed attribute: no whitespace before an attribute`, `… an attribute value with a < in it`, `… malformed XML declaration`, `… the document has a name that is not an XML name`, `… the document holds a character that XML 1.0 does not allow (byte N)` | The XML is not well-formed, or binds a name that is reserved: a prefix declared to no namespace, a namespace name with a space or a line break in it, an instruction named like the declaration but in another case, the prefix `xmlns` in a name, a declaration that binds `xml` or `xmlns` to another namespace, one attribute name written with two prefixes, no whitespace between two attributes, a `<` in an attribute value, a comment with two hyphens in it or with a character XML 1.0 does not allow, or a declaration of another shape. PHP's parser refuses each of these too, except a declaration without whitespace between its parts, which it reads | Fix the document |

A document without `cbc:TaxTotal` is read here; PHP throws a `TypeError` for it. A document without an issue date has `issue_date() == None`; PHP returns the current date and time.

Where the schema has an element once and a document has it more than once, the reader keeps the first, as PHP does, except for `cac:TaxTotal`. A document in a tax currency has two, and nothing in UBL says which comes first: `tax_total()` is the first whose amount is in the document currency, and otherwise the first. PHP throws a `TypeError` for two `cac:OrderReference` and keeps the last of two `cac:TaxCategory` in a tax subtotal; the port keeps the first.

## Attachments

| Symptom | Cause | Change |
| --- | --- | --- |
| `file-path attachments are disabled; use Attachment::from_bytes or enable allow_file_attachments` | `Attachment::with_file_path` is used while `allow_file_attachments` is off, which is the default in the Laravel adapter | Pass the bytes with `Attachment::from_bytes`, or set `UBL_INVOICE_ALLOW_FILE_ATTACHMENTS=true` for paths you control |
| `safety limit exceeded: maximum attachment file size (limit …)` | The file is larger than `max_attachment_bytes` | Raise `UBL_INVOICE_MAX_ATTACHMENT_BYTES`, or embed a smaller file |
| `Attachment at filePath does not exist` | `validate()` finds no file at the path of the attachment | Check the path, or pass the bytes with `Attachment::from_bytes` |
| `attachment I/O error: …` | The file passed `validate()` but could not be opened or read after that | Check that the application may read the file |
