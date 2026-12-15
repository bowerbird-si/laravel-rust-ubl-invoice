# Troubleshooting

Diagnose common validation failures, Peppol/EN 16931 attribute issues, reader limit rejections, and attachment errors.

## Common errors and fixes

| Symptom | Cause | Fix |
| --- | --- | --- |
| `UblError::Validation("Missing invoice ...")` | One of the required invoice fields (`id`, `issue_date`, `invoice_type_code`, `accounting_supplier_party`, `accounting_customer_party`, `invoice_lines`, `legal_monetary_total`) was not set before calling `Generator`. | Set all seven required fields on `Invoice` (or `CreditNote` / `DebitNote`). |
| `UblError::Validation("Missing taxcategory id")` | `TaxCategory` or `ClassifiedTaxCategory` has neither an explicit `with_id(...)` nor `with_percent(...)` to infer `"S"`/`"Z"`. | Set `.with_id(UNCL5305::STANDARD_RATE)` or `.with_percent(21.0)`. |
| Peppol / EN 16931 validator rejects `schemeID="UNCL5305"` or `listID="UN/ECE 4461"` | `TaxCategory` and `PaymentMeans` include default UBL 2.0/2.1 attributes for compatibility with `num-num/ubl-invoice`. | Call `.with_id_attributes(Vec::new())` on `TaxCategory` and `.with_payment_means_code_attributes(Vec::new())` on `PaymentMeans`. |
| `UblError::FileAttachmentsDisabled` | Using `Attachment::with_file_path` through `UblInvoiceService` where `allow_file_attachments` defaults to `false`. | Pass bytes in memory with `Attachment::from_bytes(bytes, filename, mime)` or opt in via `UBL_INVOICE_ALLOW_FILE_ATTACHMENTS=true` only for allowlisted directories. |
| `UblError::DisallowedDtd` | Inbound XML contains a `<!DOCTYPE ...>` declaration. | Reject the payload; valid UBL 2.1 documents do not require a DTD. |
| `UblError::LimitExceeded { kind, limit }` | An inbound document exceeds a `ReaderLimits` bound (such as 10 MiB for a large embedded PDF). | Raise the specific bound on `ReaderLimits` or via `UBL_INVOICE_MAX_XML_BYTES` / `UBL_INVOICE_MAX_TEXT_BYTES` if large PDFs are expected. |
| `UblError::UnexpectedDocumentKind` | Called `parse_invoice` on a `CreditNote` or `DebitNote` XML payload. | Call `Reader::parse` and match on `UblDocument::Invoice`, `CreditNote`, or `DebitNote`. |
| `cbc:DueDate` missing in generated `CreditNote` or `DebitNote` | UBL 2.1 `CreditNote` and `DebitNote` schemas do not define `cbc:DueDate`; the generator omits it intentionally. | Use `PaymentMeans::with_payment_due_date` or `PaymentTerms::with_note` when needed. |
