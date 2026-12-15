//! OASIS UBL 2.1 XML namespace constants.
//!
//! PHP equivalent: `NumNum\UBL\Schema`.

/// OASIS UBL 2.1 XML namespace constants in Clark notation (`{uri}`) and raw URI form.
///
/// PHP equivalent: `NumNum\UBL\Schema`.
#[derive(Clone, Copy, Debug)]
pub struct Schema;

impl Schema {
    /// Invoice namespace in Clark notation (`NumNum\UBL\Schema::INVOICE`).
    pub const INVOICE: &'static str = "{urn:oasis:names:specification:ubl:schema:xsd:Invoice-2}";
    /// CreditNote namespace in Clark notation (`NumNum\UBL\Schema::CREDITNOTE`).
    pub const CREDITNOTE: &'static str = "{urn:oasis:names:specification:ubl:schema:xsd:CreditNote-2}";
    /// DebitNote namespace in Clark notation (`NumNum\UBL\Schema::DEBITNOTE`).
    pub const DEBITNOTE: &'static str = "{urn:oasis:names:specification:ubl:schema:xsd:DebitNote-2}";
    /// CommonBasicComponents-2 namespace in Clark notation (`NumNum\UBL\Schema::CBC`).
    pub const CBC: &'static str = "{urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2}";
    /// CommonAggregateComponents-2 namespace in Clark notation (`NumNum\UBL\Schema::CAC`).
    pub const CAC: &'static str =
        "{urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2}";

    /// Raw OASIS UBL 2 Invoice namespace URI.
    pub const INVOICE_NS: &'static str = "urn:oasis:names:specification:ubl:schema:xsd:Invoice-2";
    /// Raw OASIS UBL 2 CreditNote namespace URI.
    pub const CREDITNOTE_NS: &'static str = "urn:oasis:names:specification:ubl:schema:xsd:CreditNote-2";
    /// Raw OASIS UBL 2 DebitNote namespace URI.
    pub const DEBITNOTE_NS: &'static str = "urn:oasis:names:specification:ubl:schema:xsd:DebitNote-2";
    /// Raw OASIS UBL 2 CommonBasicComponents-2 namespace URI.
    pub const CBC_NS: &'static str = "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2";
    /// Raw OASIS UBL 2 CommonAggregateComponents-2 namespace URI.
    pub const CAC_NS: &'static str =
        "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2";
}
