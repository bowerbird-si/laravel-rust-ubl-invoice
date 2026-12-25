//! XML writer matching the output of `sabre/xml` (PHP's `XMLWriter`, one-space indent).

use crate::{Schema, UblError};

/// Minimal XML writer producing the exact byte format of `sabre/xml` (`XMLWriter` with 1-space indent).
///
/// Every name and value is checked while it is written. The first failure is kept and returned by
/// [`XmlWriter::finish`]; after a failure the other methods do nothing.
pub(crate) struct XmlWriter {
    buf: String,
    depth: usize,
    error: Option<UblError>,
}

impl XmlWriter {
    /// Creates a new XML writer starting with `<?xml version="1.0"?>\n`.
    pub(crate) fn new() -> Self {
        let mut buf = String::with_capacity(4096);
        buf.push_str("<?xml version=\"1.0\"?>\n");
        Self {
            buf,
            depth: 0,
            error: None,
        }
    }

    /// Consumes the writer and returns the serialized XML string.
    pub(crate) fn finish(self) -> Result<String, UblError> {
        match self.error {
            Some(error) => Err(error),
            None => Ok(self.buf),
        }
    }

    fn failed(&self) -> bool {
        self.error.is_some()
    }

    fn fail(&mut self, error: UblError) {
        if self.error.is_none() {
            self.error = Some(error);
        }
    }

    fn write_indent(&mut self) {
        for _ in 0..self.depth {
            self.buf.push(' ');
        }
    }

    /// Writes ` name="value"` for every attribute, after checking each name and value: an attribute
    /// the schema does not declare on the element is refused, where PHP writes it, and so is a name
    /// that is not an XML name without a prefix.
    fn write_attributes(&mut self, tag: &str, attrs: &[(&str, &str)]) {
        if attrs.is_empty() || self.failed() {
            return;
        }
        let declared = DECLARED_ATTRIBUTES
            .iter()
            .find(|(element, _)| *element == tag)
            .map_or(&[][..], |(_, declared)| *declared);
        // A name that is no XML name has its own error below.
        if let Some((attribute, _)) = attrs
            .iter()
            .find(|(name, _)| is_attribute_name(name) && !declared.contains(name))
        {
            self.fail(UblError::UndeclaredAttribute {
                element: tag.to_owned(),
                attribute: (*attribute).to_owned(),
            });
            return;
        }
        if attrs.len() > 1 {
            let mut names: Vec<&str> = attrs.iter().map(|(name, _)| *name).collect();
            names.sort_unstable();
            if names.windows(2).any(|pair| pair[0] == pair[1]) {
                self.fail(UblError::DuplicateAttribute {
                    element: tag.to_owned(),
                });
                return;
            }
        }
        for (name, value) in attrs {
            if !is_attribute_name(name) {
                self.fail(UblError::InvalidAttributeName {
                    element: tag.to_owned(),
                });
                return;
            }
            if let Some(code) = first_forbidden_char(value) {
                self.fail(UblError::InvalidXmlCharacter {
                    element: tag.to_owned(),
                    code,
                });
                return;
            }
            self.buf.push(' ');
            self.buf.push_str(name);
            self.buf.push_str("=\"");
            escape_attr(&mut self.buf, value);
            self.buf.push('"');
        }
    }

    /// Opens the root element with its namespace and the `cbc` and `cac` prefixes.
    pub(crate) fn open_root(&mut self, tag: &str, namespace: &str) {
        self.write_indent();
        self.buf.push('<');
        self.buf.push_str(tag);
        for (name, value) in [
            ("xmlns", namespace),
            ("xmlns:cbc", Schema::CBC_NS),
            ("xmlns:cac", Schema::CAC_NS),
        ] {
            self.buf.push(' ');
            self.buf.push_str(name);
            self.buf.push_str("=\"");
            self.buf.push_str(value);
            self.buf.push('"');
        }
        self.buf.push_str(">\n");
        self.depth += 1;
    }

    /// Opens an element with attributes, indented by one space per level.
    pub(crate) fn open_element(&mut self, tag: &str, attrs: &[(&str, &str)]) {
        if self.failed() {
            return;
        }
        self.write_indent();
        self.buf.push('<');
        self.buf.push_str(tag);
        self.write_attributes(tag, attrs);
        if self.failed() {
            return;
        }
        self.buf.push_str(">\n");
        self.depth += 1;
    }

    /// Closes a previously opened element.
    pub(crate) fn close_element(&mut self, tag: &str) {
        if self.failed() {
            return;
        }
        self.depth = self.depth.saturating_sub(1);
        self.write_indent();
        self.buf.push_str("</");
        self.buf.push_str(tag);
        self.buf.push_str(">\n");
    }

    /// Writes a self-closing empty element (`<tag .../>`, matching Sabre `value => null`).
    pub(crate) fn empty_element(&mut self, tag: &str, attrs: &[(&str, &str)]) {
        if self.failed() {
            return;
        }
        self.write_indent();
        self.buf.push('<');
        self.buf.push_str(tag);
        self.write_attributes(tag, attrs);
        if self.failed() {
            return;
        }
        self.buf.push_str("/>\n");
    }

    /// Writes a leaf text element (`<tag ...>escaped</tag>`, including `<tag></tag>` for an empty value).
    pub(crate) fn text_element(&mut self, tag: &str, attrs: &[(&str, &str)], value: &str) {
        if self.failed() {
            return;
        }
        self.write_indent();
        self.buf.push('<');
        self.buf.push_str(tag);
        self.write_attributes(tag, attrs);
        if let Some(code) = first_forbidden_char(value) {
            self.fail(UblError::InvalidXmlCharacter {
                element: tag.to_owned(),
                code,
            });
            return;
        }
        if self.failed() {
            return;
        }
        self.buf.push('>');
        escape_text(&mut self.buf, value);
        self.buf.push_str("</");
        self.buf.push_str(tag);
        self.buf.push_str(">\n");
    }

    /// Writes either a text element (`Some(v)`) or a self-closing element (`None`).
    pub(crate) fn optional_text_element(&mut self, tag: &str, attrs: &[(&str, &str)], value: Option<&str>) {
        match value {
            Some(v) => self.text_element(tag, attrs, v),
            None => self.empty_element(tag, attrs),
        }
    }
}

/// Escapes XML text content as libxml2 `XMLWriter::text` does: `&`, `<`, `>`, `"`, and `\r` are escaped;
/// `'`, `\n`, and `\t` stay as they are.
fn escape_text(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\r' => out.push_str("&#13;"),
            _ => out.push(ch),
        }
    }
}

/// Escapes attribute values: `&`, `<`, `>`, `"`, a carriage return, a line feed and a tab are escaped,
/// and every other character is written as it is. The three whitespace characters must be escaped, or
/// a parser turns each of them into a space. PHP (libxml2) writes each character above U+007F as a
/// character reference (`&#xE9;` for `é`); both forms are the same attribute value.
fn escape_attr(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\r' => out.push_str("&#13;"),
            '\n' => out.push_str("&#10;"),
            '\t' => out.push_str("&#9;"),
            _ => out.push(ch),
        }
    }
}

/// The first character of `value` that XML 1.0 does not allow: a control character other than tab,
/// line feed, and carriage return, or U+FFFE or U+FFFF. PHP writes such characters unescaped, so its
/// output cannot be parsed.
fn first_forbidden_char(value: &str) -> Option<u32> {
    value
        .chars()
        .find(|ch| {
            let code = u32::from(*ch);
            (code < 0x20 && !matches!(code, 0x09 | 0x0A | 0x0D)) || code == 0xFFFE || code == 0xFFFF
        })
        .map(u32::from)
}

/// The attributes the UBL 2.1 schema declares on each element the port writes with attributes. An
/// element that is not here has none: `cbc:ID` is an identifier, `cbc:PaymentMeansCode` a code, and
/// the amounts carry their currency.
const DECLARED_ATTRIBUTES: &[(&str, &[&str])] = &[
    (
        "cbc:EmbeddedDocumentBinaryObject",
        &[
            "characterSetCode",
            "encodingCode",
            "filename",
            "format",
            "mimeCode",
            "uri",
        ],
    ),
    (
        "cbc:EndpointID",
        &[
            "schemeAgencyID",
            "schemeAgencyName",
            "schemeDataURI",
            "schemeID",
            "schemeName",
            "schemeURI",
            "schemeVersionID",
        ],
    ),
    (
        "cbc:ID",
        &[
            "schemeAgencyID",
            "schemeAgencyName",
            "schemeDataURI",
            "schemeID",
            "schemeName",
            "schemeURI",
            "schemeVersionID",
        ],
    ),
    (
        "cbc:IdentificationCode",
        &[
            "languageID",
            "listAgencyID",
            "listAgencyName",
            "listID",
            "listName",
            "listSchemeURI",
            "listURI",
            "listVersionID",
            "name",
        ],
    ),
    (
        "cbc:CompanyID",
        &[
            "schemeAgencyID",
            "schemeAgencyName",
            "schemeDataURI",
            "schemeID",
            "schemeName",
            "schemeURI",
            "schemeVersionID",
        ],
    ),
    ("cbc:CompanyLegalForm", &["languageID", "languageLocaleID"]),
    (
        "cbc:PaymentMeansCode",
        &[
            "languageID",
            "listAgencyID",
            "listAgencyName",
            "listID",
            "listName",
            "listSchemeURI",
            "listURI",
            "listVersionID",
            "name",
        ],
    ),
    (
        "cbc:ItemClassificationCode",
        &[
            "languageID",
            "listAgencyID",
            "listAgencyName",
            "listID",
            "listName",
            "listSchemeURI",
            "listURI",
            "listVersionID",
            "name",
        ],
    ),
    ("cbc:Amount", &["currencyCodeListVersionID", "currencyID"]),
    ("cbc:BaseAmount", &["currencyCodeListVersionID", "currencyID"]),
    ("cbc:TaxAmount", &["currencyCodeListVersionID", "currencyID"]),
    ("cbc:TaxableAmount", &["currencyCodeListVersionID", "currencyID"]),
    ("cbc:PrepaidAmount", &["currencyCodeListVersionID", "currencyID"]),
    ("cbc:PayableAmount", &["currencyCodeListVersionID", "currencyID"]),
    (
        "cbc:TaxExclusiveAmount",
        &["currencyCodeListVersionID", "currencyID"],
    ),
    (
        "cbc:TaxInclusiveAmount",
        &["currencyCodeListVersionID", "currencyID"],
    ),
    (
        "cbc:AllowanceTotalAmount",
        &["currencyCodeListVersionID", "currencyID"],
    ),
    (
        "cbc:ChargeTotalAmount",
        &["currencyCodeListVersionID", "currencyID"],
    ),
    (
        "cbc:PayableRoundingAmount",
        &["currencyCodeListVersionID", "currencyID"],
    ),
    (
        "cbc:InvoicedQuantity",
        &[
            "unitCode",
            "unitCodeListAgencyID",
            "unitCodeListAgencyName",
            "unitCodeListID",
        ],
    ),
    (
        "cbc:CreditedQuantity",
        &[
            "unitCode",
            "unitCodeListAgencyID",
            "unitCodeListAgencyName",
            "unitCodeListID",
        ],
    ),
    (
        "cbc:DebitedQuantity",
        &[
            "unitCode",
            "unitCodeListAgencyID",
            "unitCodeListAgencyName",
            "unitCodeListID",
        ],
    ),
    (
        "cbc:LineExtensionAmount",
        &["currencyCodeListVersionID", "currencyID"],
    ),
    ("cbc:PriceAmount", &["currencyCodeListVersionID", "currencyID"]),
    (
        "cbc:BaseQuantity",
        &[
            "unitCode",
            "unitCodeListAgencyID",
            "unitCodeListAgencyName",
            "unitCodeListID",
        ],
    ),
    ("cbc:DurationMeasure", &["unitCode", "unitCodeListVersionID"]),
];

/// Whether `name` is an XML name without a prefix, and not `xmlns`. PHP throws a `ValueError` for names
/// such as `sch eme`, `a<b`, or `1a`; it accepts a prefix or non-ASCII letters, which this refuses.
fn is_attribute_name(name: &str) -> bool {
    if name == "xmlns" {
        return false;
    }
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !is_name_start_char(first) {
        return false;
    }
    chars.all(is_name_char)
}

/// Whether `ch` may start an XML name (the `NameStartChar` production).
pub(crate) fn is_name_start_char(ch: char) -> bool {
    matches!(u32::from(ch),
        0x41..=0x5A | 0x5F | 0x61..=0x7A | 0xC0..=0xD6 | 0xD8..=0xF6 | 0xF8..=0x2FF
        | 0x370..=0x37D | 0x37F..=0x1FFF | 0x200C..=0x200D | 0x2070..=0x218F
        | 0x2C00..=0x2FEF | 0x3001..=0xD7FF | 0xF900..=0xFDCF | 0xFDF0..=0xFFFD
        | 0x10000..=0xEFFFF)
}

/// Whether `ch` may follow the first character of an XML name (the `NameChar` production).
pub(crate) fn is_name_char(ch: char) -> bool {
    is_name_start_char(ch)
        || matches!(u32::from(ch), 0x2D | 0x2E | 0x30..=0x39 | 0xB7 | 0x300..=0x36F | 0x203F..=0x2040)
}
