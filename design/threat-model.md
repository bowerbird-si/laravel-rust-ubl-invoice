# Threat Model: `laravel-rust-ubl-invoice`

Inbound UBL XML invoices, credit notes, and debit notes received over Peppol access points, email,
HTTP uploads, or partner APIs are untrusted input. An attacker can send malformed or adversarial
XML payloads designed to read local files, exhaust memory or CPU, crash the parser, or cause
unintended filesystem reads during XML generation.

## Trust Boundaries

- **Untrusted input (reader):** Raw XML strings or byte slices passed to `Reader::parse`,
  `Reader::parse_bytes`, `Reader::parse_invoice`, `Reader::parse_credit_note`,
  `Reader::parse_debit_note`, `UblInvoiceService::parse*`, or `UblXmlRule`.
- **Untrusted input (writer):** Application-supplied models containing fields sourced from user
  input, particularly `Attachment::file_path` and text/attribute values serialized into XML.
- **Trusted boundary:** `ReaderLimits` and `GeneratorConfig` configured by the host application
  (or via `UblInvoiceConfig` / `UBL_INVOICE_*` environment variables).
- **Output consumers:** Downstream accounting systems, Peppol access points, databases, and logs
  consuming parsed document structs or generated XML.

## Threats and Mitigations

| Threat | Attack Vector | Mitigation Enforced by Package |
| --- | --- | --- |
| **XML External Entity (XXE) & SSRF** | `<!DOCTYPE ...>` declaring external `SYSTEM`/`PUBLIC` entities or parameter entities (`%xxe;`) referencing local files or internal URLs. | Streaming XML parser (`quick-xml`) does not resolve external entities or fetch external resources. Every `<!DOCTYPE ...>` declaration is rejected immediately with `UblError::DisallowedDtd`. |
| **Entity expansion bomb (Billion Laughs)** | Internal `<!ENTITY>` definitions expanding exponentially in memory. | DTDs are rejected (`UblError::DisallowedDtd`), and only the five XML 1.0 predefined entities (`&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;`) plus numeric character references (`&#...;`, `&#x...;`) are unescaped; any unknown entity reference fails with `UblError::XmlParse`. |
| **Memory exhaustion via oversized input** | Multi-hundred-megabyte XML upload or oversized embedded base64 attachment; a long namespace name that many elements are in. | `ReaderLimits::max_xml_bytes` (default 10 MiB) is checked before parsing begins; `ReaderLimits::max_text_bytes` (default 10 MiB) bounds the character data, CDATA and attributes of the document, the name and the value of a namespace declaration counted. Every element shares the namespace name of its declaration and holds no copy: a document of 9.6 MB with a namespace name of 9 MB and 100,000 elements is read in 52 MB. |
| **Stack overflow via deep nesting** | Pathologically nested XML elements (`<a><a><a>...`) thousands of levels deep. | `ReaderLimits::max_depth` (default 64) is enforced incrementally during iterative/bounded event parsing; exceeding it returns `UblError::LimitExceeded`. |
| **CPU / allocation DoS via element or attribute flood** | Millions of empty XML elements or thousands of attributes on a single element, and thousands of namespace declarations that every later name is looked up through. | `ReaderLimits::max_elements` (default 100,000) and `ReaderLimits::max_attributes_per_element` (default 64, namespace declarations counted) abort parsing immediately with `UblError::LimitExceeded`. At most 256 namespace declarations are in scope at one time (`MAX_NAMESPACE_DECLARATIONS`), the declarations of the open elements, so a lookup walks at most that many bindings. Both limits are checked before the name of an element is looked up. |
| **Super-linear parsing time** | A document shaped so that the time to read it grows faster than its size. | The reader makes one pass over the events and one over the tree. `reading_time_grows_with_the_document` (`tests/security.rs`) compares an invoice with ten times the lines: it must take less than forty times as long. `reading_time_grows_with_declarations` does the same for a document whose elements carry the most namespace declarations the cap allows in scope, with every name looked up through all of them. Two namespaces are compared by what they are, never by the bytes of their names: `reading_time_does_not_depend_on_the_length_of_a_namespace_name` reads elements with 64 attributes in two namespaces of 4 MB, 200 of them in under a second over the declarations alone. |
| **XML that the parser under the reader reads although XML 1.0 refuses it, or a namespace that is not the one the document writes** | `xmlns:p=""`, `<?xmL version="1.0"?>`, `<xmlns:a/>`, a declaration that binds a reserved prefix, two attributes with one name in one namespace, a `<` in an attribute value, two attributes without whitespace between them, a reference after the root element, a character XML 1.0 does not allow in a comment or an instruction, a declaration of another shape; a namespace written with a character reference (`xmlns:cac="…Components&#45;2"`) or with a space in it (`…Components-2 `), which made the reader look for lines in a namespace that nothing is in, so that an invoice was read without its lines. | The reader checks each of these over the parser (`tests/wellformedness.rs`), and the value of a namespace declaration is decoded and normalized before it is looked up and must be a URI. PHP's parser (libxml) is the reference for each: 19 cases in `conformance/cases/read.json`. What libxml refuses and the port reads is listed in Migrating from PHP. |
| **Arbitrary local file read via `Attachment::file_path`** | Untrusted caller or deserialized data setting `file_path` to `/etc/passwd` before calling `Generator`. | `Reader` never populates `Attachment::file_path` (embedded attachments are parsed into `base64_content`). `GeneratorConfig::allow_file_attachments` defaults to `false` in the Laravel adapter (`UblInvoiceConfig`) and can be disabled in core; when enabled, file reads are capped by `GeneratorConfig::max_attachment_bytes` (default 10 MiB). Applications should prefer `Attachment::from_bytes` or `Attachment::with_base64_content` and validate any path against an allowlisted directory. |
| **XML injection / malformed output** | Unescaped `<`, `>`, `&`, `"`, or a control character XML 1.0 does not allow in text or an attribute value; an attribute name that is not an XML name, a prefixed name, `xmlns`, or two attributes with one name. | Every text and attribute value is escaped. A character XML 1.0 does not allow is refused with `UblError::InvalidXmlCharacter`, so the output can always be parsed. An attribute name must be an XML name without a prefix (`UblError::InvalidAttributeName`), and a duplicate is `UblError::DuplicateAttribute`. No float reaches the writer: amounts are `Decimal`, and `Decimal::from_f64` refuses `NaN` and the infinities with `UblError::InvalidNumber`. |
| **A document the schema refuses** | A model that the generator of the PHP package writes although the UBL 2.1 schema refuses it, or an attribute the schema does not declare. | The generator writes the children of every element in the order of the schemas and refuses what they refuse (`tests/xsd_order.rs`, `write_xml_matches_php_fixtures`): a required child that is missing, an element the schema has no place for, and an attribute the schema does not declare on the element (`UblError::UndeclaredAttribute`). |
| **A typed value that is not of its type** | `cbc:IssueDate` of `2026-02-30` or `2026-2-3`, an amount of `100abc.50` or `1e3`, `cbc:CopyIndicator` of `yes`, `cbc:ChargeIndicator` of `yes` or of a no-break space and `true`, or an allowance or charge without its indicator. PHP rolls the date over to March, reads 100 and 1000, takes `yes` as true, and reads an allowance from any text but `true`. | Refused with `UblError::XmlParse` that names the element: `cbc:IssueDate is not a date`. |
| **Document text in an error or a log** | An error that repeats the text of the document lands in a log with amounts, names and account numbers. | A parse error names the reason and the byte offset, or for a value that is not of its type the element, never the text of the document. `UnsupportedDocument` names no element or namespace of the document. `Debug` of a `Decimal` prints no digit. |
| **Cross-request state leakage / data races** | Concurrent invoice generation or parsing with different currencies in a multi-threaded async web server. | Zero global mutable state: currency ID and limits are passed per call or held on immutable config structs (`Send + Sync`). |
| **Panics / memory unsafety on malformed input** | Truncated UTF-8, unclosed tags, malformed dates/numbers, duplicate or missing required tags. | `#![forbid(unsafe_code)]`, `clippy::unwrap_used = "deny"`, and `clippy::expect_used = "deny"` across all library crates. All malformed inputs return typed `Result<_, UblError>` values. |
| **Validation / business-rule bypass** | Relying solely on XML parsing for EN 16931 / Peppol semantic compliance or monetary arithmetic checks. | Documented clearly in `docs/security.md`: this package builds and parses UBL XML structures and enforces structural/resource safety limits; applications must still verify business rules (e.g. line totals match `LegalMonetaryTotal`, VAT calculations, Peppol Schematron rules) before posting invoices to ledgers. |

## Verification

- `tests/security.rs` covers DTD/XXE rejection, unknown entity rejection, oversized input,
  excessive nesting depth, element floods, attribute floods, text-size limits, invalid UTF-8,
  non-finite numbers, text that is not a decimal, disabled file attachments, and the time to read
  a document that grows with its size.
- `tests/conformance.rs` compares the reader with PHP's reader on 76 documents and the generator
  with PHP's generator on 46; `tests/wellformedness.rs` has what XML 1.0 requires and the parser
  under the reader does not check; `tests/xsd_order.rs` checks the order of the elements against the
  UBL 2.1 schemas; `tests/synthetic_data_scan.rs` finds no real identifier in the repository.
- Committed fuzz targets (`fuzz/fuzz_targets/fuzz_parse_ubl.rs` and
  `fuzz/fuzz_targets/fuzz_roundtrip.rs`) with seed corpora exercise arbitrary byte inputs against
  the reader and writer for panics, hangs, and unbounded allocations.
- Vulnerability reports follow [SECURITY.md](../SECURITY.md).
