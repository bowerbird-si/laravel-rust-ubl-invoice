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
| **Memory exhaustion via oversized input** | Multi-hundred-megabyte XML upload or oversized embedded base64 attachment. | `ReaderLimits::max_xml_bytes` (default 10 MiB) is checked before parsing begins; `ReaderLimits::max_text_bytes` (default 10 MiB) bounds individual text/CDATA nodes and cumulative text allocation. |
| **Stack overflow via deep nesting** | Pathologically nested XML elements (`<a><a><a>...`) thousands of levels deep. | `ReaderLimits::max_depth` (default 64) is enforced incrementally during iterative/bounded event parsing; exceeding it returns `UblError::LimitExceeded`. |
| **CPU / allocation DoS via element or attribute flood** | Millions of empty XML elements or thousands of attributes on a single element. | `ReaderLimits::max_elements` (default 100,000) and `ReaderLimits::max_attributes_per_element` (default 64) abort parsing immediately with `UblError::LimitExceeded`. |
| **Arbitrary local file read via `Attachment::file_path`** | Untrusted caller or deserialized data setting `file_path` to `/etc/passwd` before calling `Generator`. | `Reader` never populates `Attachment::file_path` (embedded attachments are parsed into `base64_content`). `GeneratorConfig::allow_file_attachments` defaults to `false` in the Laravel adapter (`UblInvoiceConfig`) and can be disabled in core; when enabled, file reads are capped by `GeneratorConfig::max_attachment_bytes` (default 10 MiB). Applications should prefer `Attachment::from_bytes` or `Attachment::with_base64_content` and validate any path against an allowlisted directory. |
| **XML injection / malformed output** | Unescaped `<`, `>`, `&`, `"`, or invalid control characters in text or attributes during generation. | All element text and attribute values are escaped according to XML 1.0 rules. Non-finite floating-point numbers (`NaN`, `Infinity`) are rejected with `UblError::InvalidNumber` rather than written as invalid UBL decimals. |
| **Cross-request state leakage / data races** | Concurrent invoice generation or parsing with different currencies in a multi-threaded async web server. | Zero global mutable state: currency ID and limits are passed per call or held on immutable config structs (`Send + Sync`). |
| **Panics / memory unsafety on malformed input** | Truncated UTF-8, unclosed tags, malformed dates/numbers, duplicate or missing required tags. | `#![forbid(unsafe_code)]`, `clippy::unwrap_used = "deny"`, and `clippy::expect_used = "deny"` across all library crates. All malformed inputs return typed `Result<_, UblError>` values. |
| **Validation / business-rule bypass** | Relying solely on XML parsing for EN 16931 / Peppol semantic compliance or monetary arithmetic checks. | Documented clearly in `docs/security.md`: this package builds and parses UBL XML structures and enforces structural/resource safety limits; applications must still verify business rules (e.g. line totals match `LegalMonetaryTotal`, VAT calculations, Peppol Schematron rules) before posting invoices to ledgers. |

## Verification

- Unit and integration tests cover DTD/XXE rejection, unknown entity rejection, oversized input,
  excessive nesting depth, element floods, attribute floods, text-size limits, invalid UTF-8,
  non-finite numbers, and disabled file attachments.
- Committed fuzz targets (`fuzz/fuzz_targets/fuzz_parse_ubl.rs` and
  `fuzz/fuzz_targets/fuzz_roundtrip.rs`) with seed corpora exercise arbitrary byte inputs against
  the reader and writer for panics, hangs, and unbounded allocations.
- Vulnerability reports follow [SECURITY.md](../SECURITY.md).
