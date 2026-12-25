# Security

What the package refuses when it reads a document, what it checks when it writes one, and what your application must still do.

## Reading a document

- **No DTD and no external entity:** every `<!DOCTYPE …>` declaration is refused with `UblError::DisallowedDtd`. The reader fetches no file and no URL.
- **Entities:** only the five predefined entities and numeric character references are read. An unknown entity is `UblError::XmlParse`.
- **Well-formedness:** the declaration must come first, say XML 1.0 in UTF-8 and have the shape XML 1.0 gives it. Content outside the root, a second root, a prefix that is not declared, a prefix declared to no namespace (`xmlns:p=""`), a namespace name that is not a URI, the prefix `xmlns` in a name, a declaration that binds a reserved prefix, two attributes with one name in one namespace, an instruction whose target is `xml` in another case, an invalid character reference, a character XML 1.0 does not allow, `]]>` in character data, a `<` in an attribute value and two attributes without whitespace between them are refused. The reader checks this over the parser under it, which reads some of it; `tests/wellformedness.rs` has each case, and 19 cases in `conformance/cases/read.json` hold PHP's answer next to it.
- **Limits:** `ReaderLimits` caps the input (10 MiB), the depth (64), the elements (100,000), the attributes on one element (64, namespace declarations counted) and the text (10 MiB, the name and the value of a namespace declaration counted as every attribute is). At most 256 namespace declarations are in scope at one time, whatever their number in the document: some libraries declare a namespace again on every element. Each is checked while the document is read, before the name of an element is looked up, not after.
- **Memory:** every element in one namespace shares the one name of its declaration; none holds a copy, so the memory grows with the document and not with the number of elements in a namespace. A document of 9.6 MB, a namespace name of 9 MB included, with 100,000 elements is read in 52 MB.
- **Time:** the time to read grows with the size of the document. `reading_time_grows_with_the_document` in `tests/security.rs` compares an invoice with ten times the lines. `reading_time_grows_with_declarations` does the same for a document whose elements carry the most namespace declarations the cap allows in scope, with every name looked up through all of them: ten times the elements take less than forty times as long. Two namespaces are compared by what they are and never by the bytes of their names, however long a document makes them: `reading_time_does_not_depend_on_the_length_of_a_namespace_name` reads 200 elements with 64 attributes in two namespaces of 4 MB in under a second over the declarations alone.
- **Values:** a date, a time, a number or a boolean whose text is not of its XML Schema type is refused, for example `cbc:IssueDate is not a date`. PHP rolls such a date over to the next month and reads the start of such a number. `cbc:ChargeIndicator` is a boolean of XML Schema: `1` and `true` are a charge, and other text is refused. An allowance or charge without the indicator is refused too, as the schema requires it; PHP reads an allowance there, and from any text but `true`.
- **No document text in an error:** a parse error names the reason and the byte offset, or for a value that is not of its type the element, never the text of the document. `Debug` of a `Decimal` prints no digit. A log line with an error repeats nothing of the invoice.
- **Attachments:** the reader never takes a file path from a document. An embedded attachment stays as its base64 text until you call `decoded_bytes`.

## Writing a document

- **Escaping:** text and attribute values are escaped. A character XML 1.0 does not allow is refused instead of being written in a form no parser reads.
- **Names:** an attribute name must be an XML name without a prefix, and two attributes with one name are refused.
- **The schema:** the children of each element follow the UBL 2.1 schemas. A required element that is missing, an element the schema has no place for and an attribute the schema does not declare on the element are refused. Values are not checked: an amount may have more digits than the schema's type accepts. `tests/xsd_order.rs` checks the order of the elements of every write case against the schemas.
- **Files:** `Attachment::with_file_path` is read only when `GeneratorConfig::allow_file_attachments` is on, which it is not in the Laravel adapter, and never more than `max_attachment_bytes` (10 MiB).
- **No float:** no float reaches the output. `Decimal::from_f64` refuses `NaN` and the infinities.
- **No global state:** limits and the currency are passed to each call or held on a config struct. Two threads do not share mutable state.

Both crates set `#![forbid(unsafe_code)]` and deny `clippy::unwrap_used` and `clippy::expect_used`. Every malformed input gives a `UblError`, also under the fuzz targets in `fuzz/`.

## What your application must still do

- **Check the business rules and the arithmetic.** The package reads and writes UBL XML. Verify line totals and tax sums, look for duplicate invoice numbers, and run a validator for the rules of EN 16931 or of Peppol before you book an invoice or trigger a payment.
- **Prefer attachments in memory.** Use `Attachment::from_bytes`. If you turn `allow_file_attachments` on, give only paths from a list you control: a path that came from a request must not reach the generator.
- **Check external references.** `Attachment::external_reference` holds a URI from a document. Before you show it as a link or fetch it, check its scheme and host.
- **Set the limits for your endpoint.** Lower `UBL_INVOICE_MAX_XML_BYTES` and `UBL_INVOICE_MAX_TEXT_BYTES` where no large attachment is expected. Reading a document of 10 MiB takes a noticeable fraction of a second; the limit is the guard.

## Reporting a vulnerability

Follow [SECURITY.md](../SECURITY.md). The threat model is in [design/threat-model.md](../design/threat-model.md).
