# Security

Trust boundaries, XML parser protections, resource bounds, and application responsibilities when handling untrusted UBL XML invoices.

## What this package enforces

- **No DTDs or external entities:** `Reader` rejects every `<!DOCTYPE ...>` declaration with `UblError::DisallowedDtd` and never loads external schemas, files, or URLs.
- **Strict entity resolution:** Only the five XML 1.0 predefined entities (`&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;`) and valid XML 1.0 numeric character references are expanded. Unknown entities and disallowed control characters fail with `UblError::XmlParse`.
- **Bounded resource usage:** `ReaderLimits` enforces hard caps on raw XML bytes (default 10 MiB), nesting depth (`64`), total elements (`100_000`), attributes per element (`64`), and cumulative text/CDATA bytes (default 10 MiB).
- **Safe attachment defaults:** `Reader` never sets `Attachment::file_path`. In the Laravel adapter, `UblInvoiceConfig::allow_file_attachments` defaults to `false`, and when enabled file reads are bounded by `max_attachment_bytes` (default 10 MiB) using a capped reader.
- **No unsafe code or panics on malformed input:** Both crates set `#![forbid(unsafe_code)]` and deny `clippy::unwrap_used` and `clippy::expect_used` in library code. Non-finite floats (`NaN`, `Infinity`) are rejected with `UblError::InvalidNumber`.
- **No global mutable state:** Concurrent requests with different currencies or limits do not share mutable state.

## What your application must still do

- **Validate business rules and arithmetic:** This package builds and parses UBL XML syntax and structural fields. Before booking invoices or triggering payments, verify line totals, VAT math, duplicate invoice IDs, and EN 16931 / Peppol Schematron rules.
- **Prefer in-memory attachments:** Use `Attachment::from_bytes` or `Attachment::with_base64_content` instead of `Attachment::with_file_path`. If you enable `allow_file_attachments`, restrict paths to an allowlisted directory and reject path traversal before building `Attachment`.
- **Sanitize external references:** `Attachment::external_reference` stores a URI string (`cbc:URI`). Validate the scheme and host (for example allow only `https://` to trusted hosts) before displaying clickable links or fetching referenced files.
- **Tune limits for your workload:** Lower `UBL_INVOICE_MAX_XML_BYTES` and `UBL_INVOICE_MAX_TEXT_BYTES` on public endpoints that do not accept large embedded PDFs.

## Threat model and vulnerability reporting

The full threat model lives in [design/threat-model.md](../design/threat-model.md). To report a vulnerability privately, follow [SECURITY.md](../SECURITY.md).
