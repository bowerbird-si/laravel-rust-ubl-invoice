//! Document references, attachments, periods, and delivery models.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT).

use std::path::{Path, PathBuf};

use crate::base64;
use crate::model::{Address, Party};
use crate::{UblDate, UblError};

/// Attachment inside [`AdditionalDocumentReference`] (`cac:Attachment`).
///
/// Supports inline base64 payloads ([`Attachment::from_bytes`] / [`Attachment::with_base64_content`]),
/// external references ([`Attachment::with_external_reference`]), and optional local file paths
/// ([`Attachment::with_file_path`]).
///
/// PHP equivalent: `NumNum\UBL\Attachment`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attachment {
    pub(crate) file_path: Option<PathBuf>,
    pub(crate) external_reference: Option<String>,
    pub(crate) base64_content: Option<String>,
    pub(crate) file_name: Option<String>,
    pub(crate) mime_type: Option<String>,
}

impl Attachment {
    /// Creates an empty [`Attachment`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an inline attachment by base64-encoding raw bytes in memory.
    ///
    /// Prefer this over [`Attachment::with_file_path`] when handling untrusted paths.
    #[must_use]
    pub fn from_bytes(bytes: &[u8], file_name: impl Into<String>, mime_type: impl Into<String>) -> Self {
        Self {
            file_path: None,
            external_reference: None,
            base64_content: Some(base64::encode(bytes)),
            file_name: Some(file_name.into()),
            mime_type: Some(mime_type.into()),
        }
    }

    /// Sets a local filesystem path to embed during XML generation.
    ///
    /// PHP equivalent: `Attachment::setFilePath()`.
    #[must_use]
    pub fn with_file_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.file_path = Some(path.into());
        self
    }

    /// Sets an external document URI (`cac:ExternalReference/cbc:URI`).
    ///
    /// PHP equivalent: `Attachment::setExternalReference()`.
    #[must_use]
    pub fn with_external_reference(mut self, uri: impl Into<String>) -> Self {
        self.external_reference = Some(uri.into());
        self
    }

    /// Sets pre-encoded base64 content together with optional file name and MIME type.
    ///
    /// PHP equivalent: `Attachment::setBase64Content($base64Content, $fileName, $mimeType)`.
    #[must_use]
    pub fn with_base64_content(
        mut self,
        base64_content: impl Into<String>,
        file_name: Option<String>,
        mime_type: Option<String>,
    ) -> Self {
        self.base64_content = Some(base64_content.into());
        self.file_name = file_name;
        self.mime_type = mime_type;
        self
    }

    /// Sets the `filename` attribute. PHP equivalent: `Attachment::setFileName()`.
    #[must_use]
    pub fn with_file_name(mut self, file_name: impl Into<String>) -> Self {
        self.file_name = Some(file_name.into());
        self
    }

    /// Sets the `mimeCode` attribute. PHP equivalent: `Attachment::setMimeType()`.
    #[must_use]
    pub fn with_mime_type(mut self, mime_type: impl Into<String>) -> Self {
        self.mime_type = Some(mime_type.into());
        self
    }

    /// Returns the configured file path. PHP equivalent: `Attachment::getFilePath()`.
    #[must_use]
    pub fn file_path(&self) -> Option<&Path> {
        self.file_path.as_deref()
    }

    /// Returns `cac:ExternalReference/cbc:URI`. PHP equivalent: `Attachment::getExternalReference()`.
    #[must_use]
    pub fn external_reference(&self) -> Option<&str> {
        self.external_reference.as_deref()
    }

    /// Returns the base64-encoded content. PHP equivalent: `Attachment::getBase64Content()`.
    #[must_use]
    pub fn base64_content(&self) -> Option<&str> {
        self.base64_content.as_deref()
    }

    /// Decodes the base64 content into raw bytes when present.
    pub fn decoded_bytes(&self) -> Result<Option<Vec<u8>>, UblError> {
        match &self.base64_content {
            Some(encoded) => base64::decode(encoded).map(Some),
            None => Ok(None),
        }
    }

    /// Returns the `filename` attribute. PHP equivalent: `Attachment::getFileName()`.
    #[must_use]
    pub fn file_name(&self) -> Option<&str> {
        self.file_name.as_deref()
    }

    /// Returns the `mimeCode` attribute. PHP equivalent: `Attachment::getMimeType()`.
    #[must_use]
    pub fn mime_type(&self) -> Option<&str> {
        self.mime_type.as_deref()
    }

    /// Validates attachment fields before XML serialization.
    ///
    /// PHP equivalent: `Attachment::validate()`.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.file_path.is_none() && self.external_reference.is_none() && self.base64_content.is_none() {
            return Err(UblError::Validation(
                "Attachment must have a filePath, an externalReference, or a fileContent".to_owned(),
            ));
        }
        if self.base64_content.is_some() && self.mime_type.is_none() {
            return Err(UblError::Validation(
                "Using base64Content, you need to define a mimeType by also using setFileMimeType".to_owned(),
            ));
        }
        if let Some(path) = &self.file_path
            && !path.exists()
        {
            return Err(UblError::Validation(
                "Attachment at filePath does not exist".to_owned(),
            ));
        }
        Ok(())
    }

    /// Determines a MIME type from file magic bytes and filename extension.
    ///
    /// PHP equivalent: `Attachment::getFilePathMimeType()` (diverged: uses magic-byte sniffing
    /// and extension mapping rather than `libmagic`).
    #[must_use]
    pub fn detect_mime_type(path: &Path, bytes: &[u8]) -> &'static str {
        if bytes.starts_with(b"%PDF-") {
            return "application/pdf";
        }
        if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            return "image/png";
        }
        if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            return "image/jpeg";
        }
        if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
            return "image/gif";
        }
        if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
            return "image/webp";
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase());
        match ext.as_deref() {
            Some("pdf") => "application/pdf",
            Some("png") => "image/png",
            Some("jpg" | "jpeg") => "image/jpeg",
            Some("gif") => "image/gif",
            Some("webp") => "image/webp",
            Some("svg") => "image/svg+xml",
            Some("xml") => "application/xml",
            Some("csv") => "text/csv",
            Some("txt") => "text/plain",
            Some("json") => "application/json",
            Some("zip") => "application/zip",
            Some("docx") => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Some("xlsx") => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Some("odt") => "application/vnd.oasis.opendocument.text",
            Some("ods") => "application/vnd.oasis.opendocument.spreadsheet",
            _ => "application/octet-stream",
        }
    }
}

/// Supporting document reference (`cac:AdditionalDocumentReference`).
///
/// PHP equivalent: `NumNum\UBL\AdditionalDocumentReference`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AdditionalDocumentReference {
    pub(crate) id: Option<String>,
    pub(crate) document_type: Option<String>,
    pub(crate) document_type_code: Option<String>,
    pub(crate) document_description: Option<String>,
    pub(crate) attachment: Option<Attachment>,
}

impl AdditionalDocumentReference {
    /// Creates an empty [`AdditionalDocumentReference`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:ID`. PHP equivalent: `AdditionalDocumentReference::setId()`.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets `cbc:DocumentType`. PHP equivalent: `AdditionalDocumentReference::setDocumentType()`.
    #[must_use]
    pub fn with_document_type(mut self, value: impl Into<String>) -> Self {
        self.document_type = Some(value.into());
        self
    }

    /// Sets `cbc:DocumentTypeCode`.
    ///
    /// PHP equivalent: `AdditionalDocumentReference::setDocumentTypeCode()`.
    #[must_use]
    pub fn with_document_type_code(mut self, value: impl Into<String>) -> Self {
        self.document_type_code = Some(value.into());
        self
    }

    /// Sets `cbc:DocumentDescription`.
    ///
    /// PHP equivalent: `AdditionalDocumentReference::setDocumentDescription()`.
    #[must_use]
    pub fn with_document_description(mut self, value: impl Into<String>) -> Self {
        self.document_description = Some(value.into());
        self
    }

    /// Sets `cac:Attachment`. PHP equivalent: `AdditionalDocumentReference::setAttachment()`.
    #[must_use]
    pub fn with_attachment(mut self, attachment: Attachment) -> Self {
        self.attachment = Some(attachment);
        self
    }

    /// Returns `cbc:ID`. PHP equivalent: `AdditionalDocumentReference::getId()`.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// Returns `cbc:DocumentType`.
    ///
    /// PHP equivalent: `AdditionalDocumentReference::getDocumentType()`.
    #[must_use]
    pub fn document_type(&self) -> Option<&str> {
        self.document_type.as_deref()
    }

    /// Returns `cbc:DocumentTypeCode`.
    ///
    /// PHP equivalent: `AdditionalDocumentReference::getDocumentTypeCode()`.
    #[must_use]
    pub fn document_type_code(&self) -> Option<&str> {
        self.document_type_code.as_deref()
    }

    /// Returns `cbc:DocumentDescription`.
    ///
    /// PHP equivalent: `AdditionalDocumentReference::getDocumentDescription()`.
    #[must_use]
    pub fn document_description(&self) -> Option<&str> {
        self.document_description.as_deref()
    }

    /// Returns `cac:Attachment`. PHP equivalent: `AdditionalDocumentReference::getAttachment()`.
    #[must_use]
    pub fn attachment(&self) -> Option<&Attachment> {
        self.attachment.as_ref()
    }
}

/// Reference to a preceding invoice (`cac:InvoiceDocumentReference`).
///
/// PHP equivalent: `NumNum\UBL\InvoiceDocumentReference`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InvoiceDocumentReference {
    pub(crate) original_invoice_id: Option<String>,
    pub(crate) issue_date: Option<UblDate>,
}

impl InvoiceDocumentReference {
    /// Creates an empty [`InvoiceDocumentReference`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:ID`. PHP equivalent: `InvoiceDocumentReference::setOriginalInvoiceId()`.
    #[must_use]
    pub fn with_original_invoice_id(mut self, id: impl Into<String>) -> Self {
        self.original_invoice_id = Some(id.into());
        self
    }

    /// Sets `cbc:IssueDate`. PHP equivalent: `InvoiceDocumentReference::setIssueDate()`.
    #[must_use]
    pub fn with_issue_date(mut self, date: UblDate) -> Self {
        self.issue_date = Some(date);
        self
    }

    /// Returns `cbc:ID`. PHP equivalent: `InvoiceDocumentReference::getOriginalInvoiceId()`.
    #[must_use]
    pub fn original_invoice_id(&self) -> Option<&str> {
        self.original_invoice_id.as_deref()
    }

    /// Returns `cbc:IssueDate`. PHP equivalent: `InvoiceDocumentReference::getIssueDate()`.
    #[must_use]
    pub fn issue_date(&self) -> Option<UblDate> {
        self.issue_date
    }

    /// Validates that `original_invoice_id` is set.
    ///
    /// PHP equivalent: `InvoiceDocumentReference::validate()`.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.original_invoice_id.is_none() {
            return Err(UblError::Validation(
                "Missing invoicedocumentreference originalinvoiceid".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Billing reference (`cac:BillingReference`).
///
/// PHP equivalent: `NumNum\UBL\BillingReference`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BillingReference {
    pub(crate) invoice_document_reference: Option<InvoiceDocumentReference>,
}

impl BillingReference {
    /// Creates an empty [`BillingReference`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cac:InvoiceDocumentReference`.
    ///
    /// PHP equivalent: `BillingReference::setInvoiceDocumentReference()`.
    #[must_use]
    pub fn with_invoice_document_reference(mut self, reference: InvoiceDocumentReference) -> Self {
        self.invoice_document_reference = Some(reference);
        self
    }

    /// Returns `cac:InvoiceDocumentReference`.
    ///
    /// PHP equivalent: `BillingReference::getInvoiceDocumentReference()`.
    #[must_use]
    pub fn invoice_document_reference(&self) -> Option<&InvoiceDocumentReference> {
        self.invoice_document_reference.as_ref()
    }

    /// Validates that `invoice_document_reference` is set.
    ///
    /// PHP equivalent: `BillingReference::validate()`.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.invoice_document_reference.is_none() {
            return Err(UblError::Validation(
                "Missing billingreference invoicedocumentreference".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Purchase order reference (`cac:OrderReference`).
///
/// PHP equivalent: `NumNum\UBL\OrderReference`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OrderReference {
    pub(crate) id: Option<String>,
    pub(crate) sales_order_id: Option<String>,
    pub(crate) issue_date: Option<UblDate>,
}

impl OrderReference {
    /// Creates an empty [`OrderReference`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:ID`. PHP equivalent: `OrderReference::setId()`.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets `cbc:SalesOrderID`. PHP equivalent: `OrderReference::setSalesOrderId()`.
    #[must_use]
    pub fn with_sales_order_id(mut self, id: impl Into<String>) -> Self {
        self.sales_order_id = Some(id.into());
        self
    }

    /// Sets `cbc:IssueDate`. PHP equivalent: `OrderReference::setIssueDate()`.
    #[must_use]
    pub fn with_issue_date(mut self, date: UblDate) -> Self {
        self.issue_date = Some(date);
        self
    }

    /// Returns `cbc:ID`. PHP equivalent: `OrderReference::getId()`.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// Returns `cbc:SalesOrderID`. PHP equivalent: `OrderReference::getSalesOrderId()`.
    #[must_use]
    pub fn sales_order_id(&self) -> Option<&str> {
        self.sales_order_id.as_deref()
    }

    /// Returns `cbc:IssueDate`. PHP equivalent: `OrderReference::getIssueDate()`.
    #[must_use]
    pub fn issue_date(&self) -> Option<UblDate> {
        self.issue_date
    }

    /// Checks that `cbc:ID` is set, as the schema requires. PHP has no such check and writes the
    /// element without it.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.id.is_none() {
            return Err(UblError::Validation("Missing OrderReference ID".to_owned()));
        }
        Ok(())
    }
}

/// Line-level purchase order reference (`cac:OrderLineReference`).
///
/// PHP equivalent: `NumNum\UBL\OrderLineReference`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OrderLineReference {
    pub(crate) line_id: Option<String>,
}

impl OrderLineReference {
    /// Creates an empty [`OrderLineReference`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:LineID`. PHP equivalent: `OrderLineReference::setLineId()`.
    #[must_use]
    pub fn with_line_id(mut self, line_id: impl Into<String>) -> Self {
        self.line_id = Some(line_id.into());
        self
    }

    /// Returns `cbc:LineID`. PHP equivalent: `OrderLineReference::getLineId()`.
    #[must_use]
    pub fn line_id(&self) -> Option<&str> {
        self.line_id.as_deref()
    }

    /// Validates that `line_id` is set.
    ///
    /// PHP equivalent: `OrderLineReference::validate()`.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.line_id.is_none() {
            return Err(UblError::Validation(
                "Missing OrderLineReference LineID".to_owned(),
            ));
        }
        Ok(())
    }
}

macro_rules! simple_id_reference {
    ($name:ident, $tag:literal, $php:literal) => {
        #[doc = concat!("Single-ID document reference (`", $tag, "`).")]
        #[doc = ""]
        #[doc = concat!("PHP equivalent: `NumNum\\UBL\\", $php, "`.")]
        #[derive(Clone, Debug, Default, PartialEq, Eq)]
        pub struct $name {
            pub(crate) id: Option<String>,
        }

        impl $name {
            /// Creates an empty reference.
            #[must_use]
            pub fn new() -> Self {
                Self::default()
            }

            /// Sets `cbc:ID`.
            #[must_use]
            pub fn with_id(mut self, id: impl Into<String>) -> Self {
                self.id = Some(id.into());
                self
            }

            /// Returns `cbc:ID`.
            #[must_use]
            pub fn id(&self) -> Option<&str> {
                self.id.as_deref()
            }

            /// Checks that `cbc:ID` is set, as the schema requires. PHP has no such check and writes
            /// the element without it.
            pub fn validate(&self) -> Result<(), UblError> {
                if self.id.is_none() {
                    return Err(UblError::Validation(
                        concat!("Missing ", $php, " ID").to_owned(),
                    ));
                }
                Ok(())
            }
        }
    };
}

simple_id_reference!(
    ContractDocumentReference,
    "cac:ContractDocumentReference",
    "ContractDocumentReference"
);
simple_id_reference!(
    DespatchDocumentReference,
    "cac:DespatchDocumentReference",
    "DespatchDocumentReference"
);
simple_id_reference!(
    ReceiptDocumentReference,
    "cac:ReceiptDocumentReference",
    "ReceiptDocumentReference"
);
simple_id_reference!(
    OriginatorDocumentReference,
    "cac:OriginatorDocumentReference",
    "OriginatorDocumentReference"
);
simple_id_reference!(ProjectReference, "cac:ProjectReference", "ProjectReference");

/// Invoicing period (`cac:InvoicePeriod`).
///
/// PHP equivalent: `NumNum\UBL\InvoicePeriod`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InvoicePeriod {
    pub(crate) start_date: Option<UblDate>,
    pub(crate) end_date: Option<UblDate>,
    pub(crate) description_code: Option<i32>,
}

impl InvoicePeriod {
    /// Creates an empty [`InvoicePeriod`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:StartDate`. PHP equivalent: `InvoicePeriod::setStartDate()`.
    #[must_use]
    pub fn with_start_date(mut self, date: UblDate) -> Self {
        self.start_date = Some(date);
        self
    }

    /// Sets `cbc:EndDate`. PHP equivalent: `InvoicePeriod::setEndDate()`.
    #[must_use]
    pub fn with_end_date(mut self, date: UblDate) -> Self {
        self.end_date = Some(date);
        self
    }

    /// Sets `cbc:DescriptionCode` (for example `3`, `35`, or `432`).
    ///
    /// PHP equivalent: `InvoicePeriod::setDescriptionCode()`.
    #[must_use]
    pub fn with_description_code(mut self, code: i32) -> Self {
        self.description_code = Some(code);
        self
    }

    /// Returns `cbc:StartDate`. PHP equivalent: `InvoicePeriod::getStartDate()`.
    #[must_use]
    pub fn start_date(&self) -> Option<UblDate> {
        self.start_date
    }

    /// Returns `cbc:EndDate`. PHP equivalent: `InvoicePeriod::getEndDate()`.
    #[must_use]
    pub fn end_date(&self) -> Option<UblDate> {
        self.end_date
    }

    /// Returns `cbc:DescriptionCode`. PHP equivalent: `InvoicePeriod::getDescriptionCode()`.
    #[must_use]
    pub fn description_code(&self) -> Option<i32> {
        self.description_code
    }

    /// Validates that at least `start_date`, `end_date`, or `description_code` is set.
    ///
    /// PHP equivalent: `InvoicePeriod::validate()`.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.description_code.is_none() && self.start_date.is_none() && self.end_date.is_none() {
            return Err(UblError::Validation(
                "Missing startDate or endDate or descriptionCode".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Delivery information (`cac:Delivery`).
///
/// PHP equivalent: `NumNum\UBL\Delivery`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Delivery {
    pub(crate) actual_delivery_date: Option<UblDate>,
    pub(crate) delivery_location: Option<Address>,
    pub(crate) delivery_party: Option<Party>,
}

impl Delivery {
    /// Creates an empty [`Delivery`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:ActualDeliveryDate`. PHP equivalent: `Delivery::setActualDeliveryDate()`.
    #[must_use]
    pub fn with_actual_delivery_date(mut self, date: UblDate) -> Self {
        self.actual_delivery_date = Some(date);
        self
    }

    /// Sets `cac:DeliveryLocation/cac:Address`. PHP equivalent: `Delivery::setDeliveryLocation()`.
    #[must_use]
    pub fn with_delivery_location(mut self, address: Address) -> Self {
        self.delivery_location = Some(address);
        self
    }

    /// Sets `cac:DeliveryParty`. PHP equivalent: `Delivery::setDeliveryParty()`.
    #[must_use]
    pub fn with_delivery_party(mut self, party: Party) -> Self {
        self.delivery_party = Some(party);
        self
    }

    /// Returns `cbc:ActualDeliveryDate`. PHP equivalent: `Delivery::getActualDeliveryDate()`.
    #[must_use]
    pub fn actual_delivery_date(&self) -> Option<UblDate> {
        self.actual_delivery_date
    }

    /// Returns `cac:DeliveryLocation/cac:Address`. PHP equivalent: `Delivery::getDeliveryLocation()`.
    #[must_use]
    pub fn delivery_location(&self) -> Option<&Address> {
        self.delivery_location.as_ref()
    }

    /// Returns `cac:DeliveryParty`. PHP equivalent: `Delivery::getDeliveryParty()`.
    #[must_use]
    pub fn delivery_party(&self) -> Option<&Party> {
        self.delivery_party.as_ref()
    }
}
