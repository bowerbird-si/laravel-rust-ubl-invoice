//! Shared parts of the PHP parity tests: the builders that turn the JSON of a case into a document,
//! what the port read in the shape of PHP's `dumpDocument()`, and the comparisons.
//!
//! `UBL_CONFORMANCE_DIR` names a directory laid out like `conformance/`: `cases/<group>.json` in the
//! format of `conformance/cases`, and PHP's answers in `fixtures/<group>.json`. With
//! `UBL_CONFORMANCE_REPORT` set as well, the `generated_*` tests of `conformance.rs` compare every
//! case of the directory and write one line per difference to that file instead of failing.
//! `UBL_CONFORMANCE_OUT` makes the write test also store each document the port writes, for a check
//! against the UBL 2.1 XSD.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use laravel_rust_ubl_invoice_core::{
    AccountingParty, AdditionalDocumentReference, AdditionalItemProperty, Address, AddressLine,
    AllowanceCharge, Attachment, BillingReference, ClassifiedTaxCategory, CommodityClassification, Contact,
    ContractDocumentReference, Country, CreditNote, CreditNoteLine, DebitNote, DebitNoteLine, Decimal,
    Delivery, DespatchDocumentReference, FinancialInstitutionBranch, Generator, Invoice,
    InvoiceDocumentReference, InvoiceLine, InvoicePeriod, Item, LegalEntity, LegalMonetaryTotal,
    OrderLineReference, OrderReference, OriginatorDocumentReference, Party, PartyTaxScheme,
    PayeeFinancialAccount, PayeeParty, PaymentMandate, PaymentMeans, PaymentTerms, Price, ProjectReference,
    Reader, ReasonCode, ReceiptDocumentReference, SettlementPeriod, TaxCategory, TaxScheme, TaxSubTotal,
    TaxTotal, UblDate, UblDocument, UblError, UblTime,
};
use serde_json::{Value, json};

/// The directory of the committed cases and fixtures.
pub fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("conformance/fixtures")
}

pub fn load_fixture(name: &str) -> Value {
    load_json(&fixtures_dir().join(name))
}

fn load_json(path: &Path) -> Value {
    let raw =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|e| panic!("failed to parse JSON {}: {e}", path.display()))
}

/// A group of a directory named by `UBL_CONFORMANCE_DIR`: the directory, its cases, and PHP's
/// fixture for each case by id. `None` when the variable is not set.
pub fn generated(group: &str) -> Option<(PathBuf, Vec<Value>, std::collections::BTreeMap<String, Value>)> {
    let dir = PathBuf::from(std::env::var_os("UBL_CONFORMANCE_DIR")?);
    let cases = load_json(&dir.join("cases").join(format!("{group}.json")))["cases"]
        .as_array()
        .cloned()?;
    let fixtures = load_json(&dir.join("fixtures").join(format!("{group}.json")))["cases"]
        .as_array()
        .cloned()?
        .into_iter()
        .filter_map(|case| {
            let id = case["id"].as_str()?.to_owned();
            Some((id, case))
        })
        .collect();
    Some((dir, cases, fixtures))
}

/// The report file of the generated comparison (tab-separated lines).
pub struct Report(std::fs::File);

impl Report {
    /// Opens the report file to append to it; `None` without `UBL_CONFORMANCE_REPORT`.
    pub fn open() -> Option<Self> {
        let path = std::env::var_os("UBL_CONFORMANCE_REPORT")?;
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .expect("open the report");
        Some(Self(file))
    }

    /// Writes `fields` as one line; a tab or a line break inside a field becomes a space.
    pub fn line(&mut self, fields: &[&str]) {
        use std::io::Write;
        let mut line = String::new();
        for field in fields {
            if !line.is_empty() {
                line.push('\t');
            }
            line.extend(
                field
                    .chars()
                    .map(|ch| if matches!(ch, '\t' | '\n' | '\r') { ' ' } else { ch }),
            );
        }
        // One write, so that tests which append at the same time never cut each other's line.
        let _ = self.0.write_all(format!("{line}\n").as_bytes());
    }
}

/// The outcome of one case: `same`, or the name of the difference and what differs.
pub struct Verdict {
    pub name: &'static str,
    pub detail: String,
}

impl Verdict {
    pub(crate) fn same() -> Self {
        Self {
            name: "same",
            detail: String::new(),
        }
    }

    pub(crate) fn new(name: &'static str, detail: impl AsRef<str>) -> Self {
        let detail = detail.as_ref();
        Self {
            name,
            detail: detail.chars().take(240).collect(),
        }
    }
}

/// Builds the document of a write case and writes it, as PHP's generator does. A value one of the
/// port's constructors refuses (a date that does not exist, for example) cannot be built, which is
/// `Err` here, as PHP's exceptions are its errors.
pub fn write_case(op: &str, input: &Value, assets_dir: &Path) -> Result<String, UblError> {
    let document = &input["document"];
    let currency = input["currency_id"].as_str().unwrap_or("EUR");
    let written = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op {
        "write.invoice" => Generator::invoice(&build_invoice_from_json(document, assets_dir), currency),
        "write.credit_note" => {
            Generator::credit_note(&build_credit_note_from_json(document, assets_dir), currency)
        }
        "write.debit_note" => {
            Generator::debit_note(&build_debit_note_from_json(document, assets_dir), currency)
        }
        other => Err(UblError::Validation(format!("unknown write operation {other}"))),
    }));
    match written {
        Ok(result) => result,
        Err(payload) => Err(UblError::Validation(format!(
            "the port cannot build this document: {}",
            panic_message(payload.as_ref())
        ))),
    }
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> &str {
    if let Some(message) = payload.downcast_ref::<String>() {
        return message;
    }
    payload
        .downcast_ref::<&str>()
        .copied()
        .unwrap_or("a constructor refused a value")
}

/// Silences the panic message of a constructor the write builders refuse, for one test.
type PanicHook = Box<dyn Fn(&std::panic::PanicHookInfo<'_>) + Send + Sync + 'static>;

pub struct QuietPanics(Option<PanicHook>);

impl QuietPanics {
    pub fn new() -> Self {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        Self(Some(previous))
    }
}

impl Default for QuietPanics {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for QuietPanics {
    fn drop(&mut self) {
        if let Some(previous) = self.0.take() {
            std::panic::set_hook(previous);
        }
    }
}

/// Compares what the port writes for a case with PHP's answer.
pub fn compare_write(case: &Value, expected: &Value, assets_dir: &Path) -> Verdict {
    let op = case["op"].as_str().unwrap_or("");
    let actual = write_case(op, &case["input"], assets_dir);
    let php_message = expected["message"].as_str().unwrap_or("");
    let php_exception = expected["exception"].as_str().unwrap_or("");
    match (expected["status"].as_str(), actual) {
        (Some("ok"), Ok(xml)) => {
            let php_xml = expected["xml"].as_str().unwrap_or("");
            let differences = residual_differences(php_xml, &xml);
            if differences.is_empty() {
                Verdict::same()
            } else if differences.iter().all(|(php, port)| number_only(php, port)) {
                // PHP prints the digits of its binary float here; the port prints the decimal.
                let (php, port) = &differences[0];
                Verdict::new("float", format!("PHP {php} | the port {port}"))
            } else {
                Verdict::new("differ", first_difference(php_xml, &xml))
            }
        }
        (Some("ok"), Err(error)) => Verdict::new("port-error", format!("{error}")),
        (_, Err(error)) => {
            if php_message == error.to_string() {
                Verdict::same()
            } else {
                Verdict::new(
                    "both-error",
                    format!("{php_exception}: {php_message} | port: {error}"),
                )
            }
        }
        (_, Ok(_)) => Verdict::new("php-error", format!("{php_exception}: {php_message}")),
    }
}

/// Whether two documents are the same XML once the documented divergences are set aside; see
/// [`residual_differences`].
pub fn same_xml(php: &str, port: &str) -> bool {
    residual_differences(php, port).is_empty()
}

/// The lines that differ between PHP's document and the port's, once the documented divergences are
/// set aside:
///
/// - PHP writes a character above U+007F in an attribute as a reference (`&#xE9;`); the port writes
///   the character.
/// - The port writes the children of the root in the order of the UBL 2.1 schema, where PHP writes
///   the document references and, on a DebitNote, the allowances and charges in another order. So
///   the blocks of the root's children are sorted by tag on both sides.
/// - A DebitNote has no buyer reference, no originator reference and no project reference in the
///   schema, and a CreditNote no project reference; PHP writes them.
/// - The account of a payment mandate is `cac:PayerFinancialAccount` in the port and in the schema;
///   PHP writes the element of the payee's account, which the schema has no place for.
/// - On a credit note line and a debit note line the tax total comes before the allowances and
///   charges in the schema and in the port; PHP writes the order of an invoice line.
/// - `cbc:DurationMeasure` of a settlement period holds the days between the two dates in the port,
///   and the days left after whole months of PHP's interval in PHP.
/// - A classified tax category writes `cbc:TaxExemptionReason` when it has a reason. PHP writes it
///   as an empty element when there is a code and no reason, and leaves a reason out without a code.
/// - The amount of the payment terms carries the currency of the call; PHP writes `EUR` there.
///
/// Lines are paired in order, so a value that differs is one pair.
pub fn residual_differences(php: &str, port: &str) -> Vec<(String, String)> {
    let php = decode_high_references(php);
    let php = drop_schema_less_references(&php);
    let php = rename_mandate_account(&php);
    let php = classified_reasons_as_php(&php);
    let php = move_line_tax_total_up(&php);
    let php = payment_terms_currency(&php);
    let php = root_children_by_tag(&php);
    let port = payment_terms_currency(port);
    let port = classified_reasons_as_php(&port);
    let port = root_children_by_tag(&port);
    php.into_iter()
        .zip(port.into_iter().chain(std::iter::repeat(String::new())))
        .filter(|(php, port)| {
            php != port && !(php.contains("<cbc:DurationMeasure") && port.contains("<cbc:DurationMeasure"))
        })
        .collect()
}

/// PHP's document with the account of a payment mandate under the name the schema has for it.
fn rename_mandate_account(xml: &str) -> String {
    if !xml.contains("<cac:PaymentMandate") {
        return xml.to_owned();
    }
    let mut lines = Vec::new();
    let mut indent: Option<usize> = None;
    for line in xml.lines() {
        let leading = line.len() - line.trim_start().len();
        let opens = indent.is_none() && line.trim_start().starts_with("<cac:PaymentMandate");
        let line = if opens || indent.is_some() {
            line.replace("cac:PayeeFinancialAccount", "cac:PayerFinancialAccount")
        } else {
            line.to_owned()
        };
        if opens {
            indent = (!line.ends_with("/>")).then_some(leading);
        } else if indent == Some(leading) && line.trim_start().starts_with("</cac:PaymentMandate>") {
            indent = None;
        }
        lines.push(line);
    }
    lines.join("\n")
}

/// PHP's document with the tax total of a credit note line or a debit note line before the
/// allowances and charges of the line, as the schema has it and the port writes it.
/// The document with the exemption reason of every classified tax category that has no code left
/// out, and with the empty one PHP writes under a code left out. The port writes a reason when it
/// has one and nothing when it has none; PHP writes one only under a code.
fn classified_reasons_as_php(xml: &str) -> String {
    // The indent of the classified tax category being read, and whether it has a code.
    let mut indent: Option<usize> = None;
    let mut has_code = false;
    xml.lines()
        .filter(|line| {
            let leading = line.len() - line.trim_start().len();
            let trimmed = line.trim_start();
            if let Some(open) = indent {
                if leading == open && trimmed.starts_with("</cac:ClassifiedTaxCategory>") {
                    indent = None;
                } else {
                    has_code |= trimmed.starts_with("<cbc:TaxExemptionReasonCode");
                    if trimmed == "<cbc:TaxExemptionReason/>"
                        || (!has_code && trimmed.starts_with("<cbc:TaxExemptionReason>"))
                    {
                        return false;
                    }
                }
            } else if trimmed.starts_with("<cac:ClassifiedTaxCategory") {
                indent = Some(leading);
                has_code = false;
            }
            true
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The document with the currency of the payment terms amount left out on both sides. The port
/// writes the currency of the call, PHP always `EUR`.
fn payment_terms_currency(xml: &str) -> String {
    let mut in_terms = false;
    xml.lines()
        .map(|line| {
            let trimmed = line.trim_start();
            if trimmed.starts_with("<cac:PaymentTerms") {
                in_terms = true;
            } else if trimmed.starts_with("</cac:PaymentTerms>") {
                in_terms = false;
            }
            let currency = if in_terms && trimmed.starts_with("<cbc:Amount ") {
                currency_attribute(line)
            } else {
                None
            };
            match currency {
                Some((from, to)) => format!("{}currencyID=\"X\"{}", &line[..from], &line[to + 1..]),
                None => line.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Where the value of the `currencyID` attribute of a line starts and ends.
fn currency_attribute(line: &str) -> Option<(usize, usize)> {
    let from = line.find("currencyID=\"")? + "currencyID=\"".len();
    let to = from + line[from..].find('"')?;
    Some((from, to))
}

fn move_line_tax_total_up(xml: &str) -> String {
    let mut lines: Vec<String> = xml.lines().map(str::to_owned).collect();
    let mut index = 0;
    while index < lines.len() {
        // A child of the root starts with one space and closes a line element; its children start
        // with two.
        let closes_line = ["</cac:CreditNoteLine>", "</cac:DebitNoteLine>"]
            .iter()
            .any(|closing| lines[index] == format!(" {closing}"));
        if !closes_line {
            index += 1;
            continue;
        }
        let start = (0..index)
            .rev()
            .find(|&earlier| lines[earlier].starts_with(" <cac:"))
            .unwrap_or(0);
        let allowance = (start + 1..index).find(|&later| lines[later] == "  <cac:AllowanceCharge>");
        let total = allowance
            .and_then(|allowance| (allowance + 1..index).find(|&later| lines[later] == "  <cac:TaxTotal>"));
        if let Some(total) = total
            && let Some(allowance) = allowance
        {
            let total_end = (total + 1..index)
                .find(|&later| lines[later] == "  </cac:TaxTotal>")
                .map_or(index, |closing| closing + 1);
            let block: Vec<String> = lines.drain(total..total_end).collect();
            lines.splice(allowance..allowance, block);
        }
        index += 1;
    }
    lines.join("\n")
}

/// Whether two lines are the same element with the same attributes and another number, which is
/// where PHP prints its binary float.
pub fn number_only(php: &str, port: &str) -> bool {
    match (split_number_line(php), split_number_line(port)) {
        (Some((php_head, php_number, php_tail)), Some((port_head, port_number, port_tail))) => {
            php_head == port_head
                && php_tail == port_tail
                && php_number != port_number
                && numeric(php_number)
                && numeric(port_number)
        }
        _ => false,
    }
}

/// An element on one line, with an attribute-free value: what comes up to `>`, the text, and the
/// closing tag.
fn split_number_line(line: &str) -> Option<(&str, &str, &str)> {
    let open = line.find('>')?;
    let close = line[open..].rfind("</")? + open;
    Some((&line[..=open], &line[open + 1..close], &line[close..]))
}

fn numeric(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'.' | b'-' | b'E' | b'+'))
        && text.bytes().any(|byte| byte.is_ascii_digit())
}

/// The lines outside the children of the root, and the blocks of the children sorted stably by tag.
fn root_children_by_tag(xml: &str) -> Vec<String> {
    let lines: Vec<&str> = xml.lines().collect();
    let mut outside = Vec::new();
    let mut blocks: Vec<(String, String)> = Vec::new();
    let mut current: Option<(String, String)> = None;
    for (index, line) in lines.iter().enumerate() {
        let opens_child = line.starts_with(" <");
        if opens_child || index == 0 || index + 1 == lines.len() {
            if let Some(block) = current.take() {
                blocks.push(block);
            }
            if opens_child {
                let tag = line
                    .trim_start_matches(' ')
                    .trim_start_matches('<')
                    .split([' ', '>'])
                    .next()
                    .unwrap_or("")
                    .to_owned();
                current = Some((tag, (*line).to_owned()));
            } else {
                outside.push((*line).to_owned());
            }
        } else if let Some(block) = current.as_mut() {
            block.1.push('\n');
            block.1.push_str(line);
        } else {
            outside.push((*line).to_owned());
        }
    }
    blocks.extend(current);
    blocks.sort_by(|a, b| a.0.cmp(&b.0));
    let mut lines = outside;
    for (_, block) in blocks {
        lines.extend(block.split('\n').map(str::to_owned));
    }
    lines
}

/// The references the UBL 2.1 schema has no place for, which PHP writes anyway: the buyer, originator
/// and project references of a DebitNote, and the project reference of a CreditNote.
fn drop_schema_less_references(xml: &str) -> String {
    let dropped: &[&str] = if xml.contains("<DebitNote") {
        &["cac:OriginatorDocumentReference", "cac:ProjectReference"]
    } else if xml.contains("<CreditNote") {
        &["cac:ProjectReference"]
    } else {
        return xml.to_owned();
    };
    let mut kept = Vec::new();
    let mut skipping = String::new();
    for line in xml.lines() {
        if !skipping.is_empty() {
            if line == skipping {
                skipping.clear();
            }
            continue;
        }
        let tag = line.trim_start_matches(' ').trim_start_matches('<');
        if let Some(name) = dropped.iter().find(|name| tag.starts_with(**name)) {
            if !line.ends_with("/>") {
                skipping = format!(" </{name}>");
            }
            continue;
        }
        if xml.contains("<DebitNote")
            && line.starts_with(" <cbc:BuyerReference")
            && line.ends_with("</cbc:BuyerReference>")
        {
            continue;
        }
        kept.push(line);
    }
    kept.join("\n")
}

/// PHP's document with every character reference above U+007F replaced by the character.
fn decode_high_references(xml: &str) -> String {
    let bytes = xml.as_bytes();
    let mut out = String::with_capacity(xml.len());
    let mut copied = 0;
    let mut position = 0;
    while let Some(offset) = xml[position..].find("&#") {
        let start = position + offset;
        let hex = bytes.get(start + 2) == Some(&b'x');
        let digits_start = start + 2 + usize::from(hex);
        let Some(length) = bytes[digits_start..].iter().position(|byte| *byte == b';') else {
            break;
        };
        let digits = &bytes[digits_start..digits_start + length];
        let code = if hex {
            std::str::from_utf8(digits)
                .ok()
                .and_then(|digits| u32::from_str_radix(digits, 16).ok())
        } else if digits.iter().all(u8::is_ascii_digit) {
            std::str::from_utf8(digits)
                .ok()
                .and_then(|digits| digits.parse().ok())
        } else {
            None
        };
        if let Some(ch) = code.filter(|code| *code > 0x7F).and_then(char::from_u32) {
            out.push_str(&xml[copied..start]);
            out.push(ch);
            copied = digits_start + length + 1;
        }
        position = digits_start + length;
    }
    out.push_str(&xml[copied..]);
    out
}

/// The first line where two documents differ.
pub fn first_difference(php: &str, port: &str) -> String {
    let differences = residual_differences(php, port);
    match differences.first() {
        Some((php, port)) => format!("PHP {} | the port {}", short(php), short(port)),
        None => format!(
            "PHP has {} lines, the port has {}",
            php.lines().count(),
            port.lines().count()
        ),
    }
}

fn short(line: &str) -> String {
    let mut shown: String = line.chars().take(90).collect();
    if line.chars().count() > 90 {
        shown.push('…');
    }
    shown
}

/// Compares what the port reads from a document with PHP's answer.
pub fn compare_read(xml: &str, expected: &Value) -> Verdict {
    let php_message = expected["message"].as_str().unwrap_or("");
    let php_exception = expected["exception"].as_str().unwrap_or("");
    match (Reader::new().parse(xml), expected["status"].as_str()) {
        (Ok(document), Some("ok")) => {
            let mut differences = compare_dumps(&dump_document(&document), &expected["document"]);
            // PHP reads the current date and time for a document without an issue date; the port reads
            // none.
            if !has_issue_date(xml) {
                differences.retain(|difference| !difference.starts_with("/issue_date:"));
            }
            // An empty CDATA section gives PHP the empty string, where an empty element gives it
            // nothing; the port reads none for both.
            differences.retain(|difference| {
                !(difference.starts_with("/note:") && difference.ends_with("port null against PHP \"\""))
            });
            // PHP reads a charge only from the text `true`; the port takes `1` and ` true ` too.
            differences.retain(|difference| {
                !(difference.contains("/charge_indicator: port true against PHP false"))
            });
            if differences.is_empty() {
                Verdict::same()
            } else {
                Verdict::new(
                    "differ",
                    differences.iter().take(4).cloned().collect::<Vec<_>>().join("; "),
                )
            }
        }
        (Ok(_), _) => Verdict::new("php-error", format!("{php_exception}: {php_message}")),
        (Err(error), Some("ok")) => Verdict::new("port-error", format!("{error}")),
        (Err(error), _) => Verdict::new(
            "both-error",
            format!("{php_exception}: {php_message} | port: {error}"),
        ),
    }
}

/// The differences between what the port read and what PHP read, path by path, outside the places
/// where the port reads on purpose what PHP does not read or reads wrong.
pub fn compare_dumps(port: &Value, php: &Value) -> Vec<String> {
    let mut differences = Vec::new();
    diff_values("", port, php, &mut differences);
    differences
}

fn diff_values(path: &str, port: &Value, php: &Value, differences: &mut Vec<String>) {
    if masked(path, port, php) {
        return;
    }
    match (port, php) {
        (Value::Object(port), Value::Object(php)) => {
            for (key, php_value) in php {
                match port.get(key) {
                    Some(port_value) => {
                        diff_values(&format!("{path}/{key}"), port_value, php_value, differences)
                    }
                    None => differences.push(format!("{path}/{key}: PHP has it, the port's dump does not")),
                }
            }
            for key in port.keys().filter(|key| !php.contains_key(*key)) {
                differences.push(format!("{path}/{key}: the port's dump has it, PHP does not"));
            }
        }
        (Value::Array(port), Value::Array(php)) => {
            if port.len() != php.len() {
                differences.push(format!("{path}: {} against {} items", port.len(), php.len()));
                return;
            }
            for (index, (port_item, php_item)) in port.iter().zip(php).enumerate() {
                diff_values(&format!("{path}/{index}"), port_item, php_item, differences);
            }
        }
        // PHP's JSON writes a float without a fraction as an integer (`15` for `15.0`).
        (Value::Number(port), Value::Number(php)) => {
            if port.as_f64() != php.as_f64() {
                differences.push(format!("{path}: port {port} against PHP {php}"));
            }
        }
        // PHP keeps an empty list for an element without attributes, or nothing; the port keeps nothing.
        _ if path.ends_with("/company_id_attributes") => {
            let php_empty = php.is_null() || php.as_array().is_some_and(Vec::is_empty);
            let port_empty = port.is_null() || port.as_object().is_some_and(serde_json::Map::is_empty);
            if !(php_empty && port_empty) {
                differences.push(format!("{path}: port {port} against PHP {php}"));
            }
        }
        _ => {
            if port != php {
                differences.push(format!("{path}: port {port} against PHP {php}"));
            }
        }
    }
}

/// Whether a path is left out of the comparison.
fn masked(path: &str, port: &Value, php: &Value) -> bool {
    let last = path.rsplit('/').next().unwrap_or(path);
    match last {
        // PHP fills the issue time with the clock when its test ran; the port leaves it out.
        "issue_time" => return php == "10:30:00" && port.is_null(),
        // PHP reads `false` for anything but the text `true`, and its monetary total repeats the
        // payable amount as the rounding amount. The port reads the element.
        "copy_indicator" | "payable_rounding_amount" => return true,
        // PHP's `keyValue()` keeps the value of a child only, so it reads the list of a country, the
        // accounting contact of a party and the project reference of a document never, and the ID of
        // a contact only where it looks for it. The port reads them.
        "project_reference" => return true,
        "list_id" if path.ends_with("/country/list_id") => return php.is_null(),
        "accounting_contact" => return php.is_null(),
        _ => {}
    }
    if path.starts_with("/delivery/") || path.ends_with("/contact/id") {
        return true;
    }
    // The unit of a line quantity is an attribute in UBL 2.1; PHP reads only a `cbc:UnitCode` child,
    // and only `cac:InvoicedQuantity`, also on a credit note or a debit note line.
    if last == "unit_code" || last == "unit_code_list_id" {
        return php.is_null();
    }
    last == "quantity" && path.starts_with("/lines/") && php.is_null()
}

// --- What the port read, in the shape of PHP's `dumpDocument()` ---

/// Adds one field to the dump: `None` becomes null, as in PHP's dump.
macro_rules! put {
    ($dump:ident, $key:literal, $value:expr) => {
        $dump.insert($key.to_owned(), json!($value))
    };
}

/// Whether the document has an `IssueDate` element with text in it, under any prefix or none.
fn has_issue_date(xml: &str) -> bool {
    let mut rest = xml;
    while let Some(start) = rest.find('<') {
        let Some(length) = rest[start..].find('>') else {
            return false;
        };
        let tag = &rest[start + 1..start + length];
        rest = &rest[start + length + 1..];
        // An opening tag only: `cbc:IssueDate`, under any prefix or none.
        let opens = tag
            .split_whitespace()
            .next()
            .is_some_and(|name| !name.starts_with('/') && name.rsplit(':').next() == Some("IssueDate"));
        if opens
            && !tag.ends_with('/')
            && let Some(text_end) = rest.find("</")
            && !rest[..text_end].trim().is_empty()
        {
            return true;
        }
    }
    false
}

/// The document as PHP's `dumpDocument()` describes it.
pub fn dump_document(document: &UblDocument) -> Value {
    let (header, lines): (&Invoice, Vec<&InvoiceLine>) = match document {
        UblDocument::Invoice(invoice) => (invoice, invoice.invoice_lines().unwrap_or(&[]).iter().collect()),
        UblDocument::CreditNote(note) => (
            note.header(),
            note.credit_note_lines()
                .unwrap_or(&[])
                .iter()
                .map(CreditNoteLine::as_invoice_line)
                .collect(),
        ),
        UblDocument::DebitNote(note) => (
            note.header(),
            note.debit_note_lines()
                .unwrap_or(&[])
                .iter()
                .map(DebitNoteLine::as_invoice_line)
                .collect(),
        ),
        other => panic!("unexpected document kind {}", other.kind_name()),
    };
    let mut dump = serde_json::Map::new();
    put!(dump, "kind", document.kind_name());
    put!(dump, "ubl_version_id", s(header.ubl_version_id()));
    put!(dump, "customization_id", s(header.customization_id()));
    put!(dump, "profile_id", s(header.profile_id()));
    put!(dump, "id", s(header.id()));
    put!(dump, "copy_indicator", header.copy_indicator());
    put!(dump, "issue_date", date(header.issue_date()));
    put!(
        dump,
        "issue_time",
        s(header.issue_time().map(|time| time.format_hms()).as_deref())
    );
    put!(dump, "due_date", date(header.due_date()));
    put!(
        dump,
        "invoice_type_code",
        header.invoice_type_code().map(i64::from)
    );
    put!(dump, "note", s(header.note()));
    put!(dump, "tax_point_date", date(header.tax_point_date()));
    put!(dump, "document_currency_code", s(header.document_currency_code()));
    put!(dump, "tax_currency_code", s(header.tax_currency_code()));
    put!(dump, "accounting_cost_code", s(header.accounting_cost_code()));
    put!(dump, "buyer_reference", s(header.buyer_reference()));
    put!(dump, "invoice_period", header.invoice_period().map(dump_period));
    put!(
        dump,
        "order_reference",
        header.order_reference().map(|reference| {
            json!({
                "id": s(reference.id()),
                "sales_order_id": s(reference.sales_order_id()),
                "issue_date": date(reference.issue_date()),
            })
        })
    );
    put!(
        dump,
        "billing_reference",
        header.billing_reference().map(|reference| {
            json!({
                "invoice_document_reference": reference.invoice_document_reference().map(|document| json!({
                    "original_invoice_id": s(document.original_invoice_id()),
                    "issue_date": date(document.issue_date()),
                })),
            })
        })
    );
    put!(
        dump,
        "contract_document_reference",
        s(header
            .contract_document_reference()
            .and_then(|reference| reference.id()))
    );
    put!(
        dump,
        "despatch_document_reference",
        s(header
            .despatch_document_reference()
            .and_then(|reference| reference.id()))
    );
    put!(
        dump,
        "receipt_document_reference",
        s(header
            .receipt_document_reference()
            .and_then(|reference| reference.id()))
    );
    put!(
        dump,
        "originator_document_reference",
        s(header
            .originator_document_reference()
            .and_then(|reference| reference.id()))
    );
    put!(
        dump,
        "project_reference",
        s(header.project_reference().and_then(|reference| reference.id()))
    );
    put!(
        dump,
        "additional_document_references",
        header
            .additional_document_references()
            .iter()
            .map(|reference| {
                json!({
                    "id": s(reference.id()),
                    "document_type_code": s(reference.document_type_code()),
                    "document_type": s(reference.document_type()),
                    "document_description": s(reference.document_description()),
                    "attachment": reference.attachment().map(|attachment| json!({
                        "base64_content": s(attachment.base64_content()),
                        "file_name": s(attachment.file_name()),
                        "mime_type": s(attachment.mime_type()),
                        "external_reference": s(attachment.external_reference()),
                    })),
                })
            })
            .collect::<Vec<_>>()
    );
    put!(
        dump,
        "accounting_supplier_party",
        header.accounting_supplier_party().map(dump_accounting_party)
    );
    put!(
        dump,
        "accounting_customer_party",
        header.accounting_customer_party().map(dump_accounting_party)
    );
    put!(
        dump,
        "payee_party",
        header.payee_party().map(|payee| {
            json!({
                "party_identification_id": s(payee.party_identification_id()),
                "party_identification_scheme_id": s(payee.party_identification_scheme_id()),
                "party_name": s(payee.party_name()),
                "party_legal_entity_company_id": s(payee.party_legal_entity_company_id()),
                "party_legal_entity_company_scheme_id": s(payee.party_legal_entity_company_scheme_id()),
            })
        })
    );
    put!(
        dump,
        "delivery",
        header.delivery().map(|delivery| {
            json!({
                "actual_delivery_date": date(delivery.actual_delivery_date()),
                "delivery_location_is_address": delivery.delivery_location().is_some(),
                "delivery_party_is_party": delivery.delivery_party().is_some(),
            })
        })
    );
    put!(
        dump,
        "payment_means",
        header
            .payment_means()
            .unwrap_or(&[])
            .iter()
            .map(|means| {
                json!({
                    "payment_means_code": s(means.payment_means_code()),
                    "payment_due_date": date(means.payment_due_date()),
                    "instruction_id": s(means.instruction_id()),
                    "instruction_note": s(means.instruction_note()),
                    "payment_id": s(means.payment_id()),
                    "payee_financial_account": means.payee_financial_account().map(|account| json!({
                        "id": s(account.id()),
                        "name": s(account.name()),
                        "financial_institution_branch_id": s(account.financial_institution_branch().and_then(|branch| branch.id())),
                    })),
                    "payment_mandate": means.payment_mandate().map(|mandate| json!({
                        "id": s(mandate.id()),
                        "payee_financial_account_id": s(mandate.payee_financial_account().and_then(|account| account.id())),
                    })),
                })
            })
            .collect::<Vec<_>>()
    );
    put!(
        dump,
        "payment_terms",
        header.payment_terms().map(|terms| {
            json!({
                "note": s(terms.note()),
                "settlement_discount_percent": number(terms.settlement_discount_percent()),
                "amount": number(terms.amount()),
                "settlement_period": terms.settlement_period().map(|period| json!({
                    "start_date": date(period.start_date()),
                    "end_date": date(period.end_date()),
                })),
            })
        })
    );
    put!(
        dump,
        "allowance_charges",
        header
            .allowance_charges()
            .unwrap_or(&[])
            .iter()
            .map(dump_allowance_charge)
            .collect::<Vec<_>>()
    );
    put!(dump, "tax_total", header.tax_total().map(dump_tax_total));
    put!(
        dump,
        "legal_monetary_total",
        header.legal_monetary_total().map(|total| {
            json!({
                "line_extension_amount": number(total.line_extension_amount()),
                "tax_exclusive_amount": number(total.tax_exclusive_amount()),
                "tax_inclusive_amount": number(total.tax_inclusive_amount()),
                "allowance_total_amount": number(total.allowance_total_amount()),
                "charge_total_amount": number(total.charge_total_amount()),
                "prepaid_amount": number(total.prepaid_amount()),
                "payable_rounding_amount": number(total.payable_rounding_amount()),
                "payable_amount": number(total.payable_amount()),
            })
        })
    );
    put!(
        dump,
        "lines",
        lines.iter().map(|line| dump_line(line)).collect::<Vec<_>>()
    );
    Value::Object(dump)
}

fn s(value: Option<&str>) -> Value {
    value.map_or(Value::Null, |value| Value::String(value.to_owned()))
}

fn date(value: Option<UblDate>) -> Value {
    s(value.map(|date| date.format_ymd()).as_deref())
}

/// The number PHP's `floatval()` holds for a decimal; an infinity as the fixtures record it.
fn number(value: Option<&Decimal>) -> Value {
    let Some(value) = value else {
        return Value::Null;
    };
    match value.to_string().parse::<f64>() {
        Ok(parsed) if parsed.is_finite() => Value::from(parsed),
        Ok(parsed) => Value::String(if parsed > 0.0 { "INF" } else { "-INF" }.to_owned()),
        Err(_) => Value::Null,
    }
}

fn dump_period(period: &InvoicePeriod) -> Value {
    json!({
        "start_date": date(period.start_date()),
        "end_date": date(period.end_date()),
        "description_code": period.description_code().map(i64::from),
    })
}

fn dump_accounting_party(party: &AccountingParty) -> Value {
    json!({
        "supplier_assigned_account_id": s(party.supplier_assigned_account_id()),
        "party": party.party().map(dump_party),
        "accounting_contact": party.accounting_contact().map(dump_contact),
    })
}

fn dump_party(party: &Party) -> Value {
    json!({
        "endpoint_id": s(party.endpoint_id()),
        "endpoint_id_scheme_id": s(party.endpoint_id_scheme_id()),
        "party_identification_id": s(party.party_identification_id()),
        "party_identification_scheme_id": s(party.party_identification_scheme_id()),
        "party_identification_scheme_name": s(party.party_identification_scheme_name()),
        "name": s(party.name()),
        "postal_address": party.postal_address().map(dump_address),
        "physical_location": party.physical_location().map(dump_address),
        "party_tax_scheme": party.party_tax_scheme().map(|scheme| json!({
            "registration_name": s(scheme.registration_name()),
            "company_id": s(scheme.company_id()),
            "tax_scheme": scheme.tax_scheme().map(dump_tax_scheme),
        })),
        "legal_entity": party.legal_entity().map(|entity| json!({
            "registration_name": s(entity.registration_name()),
            "company_id": s(entity.company_id()),
            "company_id_attributes": entity.company_id_attributes().map(attributes),
        })),
        "contact": party.contact().map(dump_contact),
    })
}

/// PHP keeps the attributes of an element as a map from name to value.
fn attributes(list: &[(String, String)]) -> Value {
    Value::Object(
        list.iter()
            .map(|(name, value)| (name.clone(), Value::String(value.clone())))
            .collect(),
    )
}

fn dump_address(address: &Address) -> Value {
    json!({
        "street_name": s(address.street_name()),
        "additional_street_name": s(address.additional_street_name()),
        "building_number": s(address.building_number()),
        "city_name": s(address.city_name()),
        "postal_zone": s(address.postal_zone()),
        "country_subentity": s(address.country_subentity()),
        "address_lines": address.address_lines().iter().map(|line| s(line.line())).collect::<Vec<_>>(),
        "country": address.country().map(|country| json!({
            "identification_code": s(country.identification_code()),
            "list_id": s(country.list_id()),
        })),
    })
}

fn dump_contact(contact: &Contact) -> Value {
    json!({
        // PHP's reader leaves the ID of a contact out.
        "id": Value::Null,
        "name": s(contact.name()),
        "telephone": s(contact.telephone()),
        "telefax": s(contact.telefax()),
        "electronic_mail": s(contact.electronic_mail()),
    })
}

fn dump_tax_scheme(scheme: &TaxScheme) -> Value {
    json!({
        "id": s(scheme.id()),
        "name": s(scheme.name()),
        "tax_type_code": s(scheme.tax_type_code()),
        "currency_code": s(scheme.currency_code()),
    })
}

fn dump_tax_category(category: &TaxCategory) -> Value {
    json!({
        "id": s(category.id()),
        "name": s(category.name()),
        "percent": number(category.percent()),
        "tax_exemption_reason": s(category.tax_exemption_reason()),
        "tax_exemption_reason_code": s(category.tax_exemption_reason_code()),
        "tax_scheme": category.tax_scheme().map(dump_tax_scheme),
    })
}

fn dump_allowance_charge(charge: &AllowanceCharge) -> Value {
    json!({
        "charge_indicator": charge.is_charge_indicator(),
        "allowance_charge_reason_code": charge.allowance_charge_reason_code().map(|code| match code {
            ReasonCode::Numeric(code) => Value::from(*code),
            _ => Value::String(code.to_string()),
        }),
        "allowance_charge_reason": s(charge.allowance_charge_reason()),
        "multiplier_factor_numeric": number(charge.multiplier_factor_numeric()),
        "base_amount": number(charge.base_amount()),
        "amount": number(charge.amount()),
        "tax_category": charge.tax_category().map(dump_tax_category),
    })
}

fn dump_tax_total(total: &TaxTotal) -> Value {
    json!({
        "tax_amount": number(total.tax_amount()),
        "tax_sub_totals": total.tax_sub_totals().iter().map(|sub_total| json!({
            "taxable_amount": number(sub_total.taxable_amount()),
            "tax_amount": number(sub_total.tax_amount()),
            "percent": number(sub_total.percent()),
            "tax_category": sub_total.tax_category().map(dump_tax_category),
        })).collect::<Vec<_>>(),
    })
}

fn dump_line(line: &InvoiceLine) -> Value {
    json!({
        "id": s(line.id()),
        "note": s(line.note()),
        "quantity": number(line.invoiced_quantity()),
        "unit_code": s(line.unit_code()),
        "unit_code_list_id": s(line.unit_code_list_id()),
        "line_extension_amount": number(line.line_extension_amount()),
        "accounting_cost_code": s(line.accounting_cost_code()),
        "accounting_cost": s(line.accounting_cost()),
        "invoice_period": line.invoice_period().map(dump_period),
        "order_line_reference": s(line.order_line_reference().and_then(|reference| reference.line_id())),
        "allowance_charges": line.allowance_charges().iter().map(dump_allowance_charge).collect::<Vec<_>>(),
        "tax_total": line.tax_total().map(dump_tax_total),
        "item": line.item().map(|item| json!({
            "description": s(item.description()),
            "name": s(item.name()),
            "buyers_item_identification": s(item.buyers_item_identification()),
            "sellers_item_identification": s(item.sellers_item_identification()),
            "standard_item_identification": s(item.standard_item_identification()),
            "origin_country": s(item.origin_country().and_then(|country| country.identification_code())),
            "commodity_classification": item.commodity_classification().map(|classification| json!({
                "item_classification_code": s(classification.item_classification_code()),
                "item_classification_list_id": s(classification.item_classification_list_id()),
                "item_classification_list_version_id": s(classification.item_classification_list_version_id()),
            })),
            "classified_tax_category": item.classified_tax_category().map(|category| json!({
                "id": s(category.id()),
                "name": s(category.name()),
                "percent": number(category.percent()),
                "scheme_id": s(category.scheme_id()),
                "scheme_name": s(category.scheme_name()),
                "tax_exemption_reason": s(category.tax_exemption_reason()),
                "tax_exemption_reason_code": s(category.tax_exemption_reason_code()),
                "tax_scheme": category.tax_scheme().map(dump_tax_scheme),
            })),
            "additional_item_properties_count": item.additional_item_properties().len(),
        })),
        "price": line.price().map(|price| json!({
            "price_amount": number(price.price_amount()),
            "base_quantity": number(price.base_quantity()),
            "unit_code": s(price.unit_code()),
            "unit_code_list_id": s(price.unit_code_list_id()),
            "allowance_charge": price.allowance_charge().map(dump_allowance_charge),
        })),
    })
}

// --- JSON-to-Model builders matching conformance/php/generate.php ---

/// The decimal of a JSON number or a numeric string, taken from its text so that no digit is lost.
pub fn json_decimal(value: &Value) -> Option<Decimal> {
    match value {
        // A number PHP reads as a float comes from that float; an integer keeps its digits.
        Value::Number(number) => number
            .as_i64()
            .map(Decimal::from)
            .or_else(|| number.as_u64().map(Decimal::from))
            .or_else(|| Decimal::parse(&number.to_string()).ok())
            .or_else(|| Decimal::from_f64(number.as_f64()?).ok()),
        Value::String(text) => Decimal::parse(text).ok(),
        _ => None,
    }
}

// --- JSON-to-Model builders matching conformance/php/generate.php ---

/// The time PHP's parser reads from a case. It also takes `7:5:3` and `24:00:00`, which the port's
/// `UblTime::parse` refuses, so the port gets the same clock time through `from_hms`.
fn php_time(value: &Value) -> Option<UblTime> {
    let text = value.as_str()?;
    if let Ok(time) = UblTime::parse(text) {
        return Some(time);
    }
    let mut numbers = text.trim().split(':');
    let mut next = || numbers.next()?.trim().parse::<u8>().ok();
    let hour = next()?;
    let minute = next().unwrap_or(0);
    let second = next().unwrap_or(0);
    if numbers.next().is_some() {
        return None;
    }
    UblTime::from_hms(hour % 24, minute, second).ok()
}

/// The whole number PHP's `(int)` cast reads from a JSON value: a number, or the start of a numeric
/// string (`"386"` is 386 and `"abc"` is 0).
pub fn json_int(value: &Value) -> Option<i64> {
    match value {
        Value::Number(number) => number
            .as_i64()
            .or_else(|| number.as_f64().map(|float| float as i64)),
        Value::String(text) => {
            let trimmed =
                text.trim_matches(|ch| matches!(ch, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}'));
            Some(if let Ok(float) = trimmed.parse::<f64>() {
                float as i64
            } else {
                let leading: String = trimmed
                    .chars()
                    .take_while(|ch| ch.is_ascii_digit() || matches!(ch, '+' | '-'))
                    .collect();
                leading.parse().unwrap_or(0)
            })
        }
        _ => None,
    }
}

pub fn parse_attrs(val: &Value) -> Vec<(String, String)> {
    val.as_object()
        .map(|obj| {
            obj.iter()
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_owned()))
                .collect()
        })
        .unwrap_or_default()
}

pub fn build_country(d: &Value) -> Country {
    let mut c = Country::new();
    if let Some(code) = d.get("identification_code").and_then(Value::as_str) {
        c = c.with_identification_code(code);
    }
    if let Some(lid) = d.get("list_id").and_then(Value::as_str) {
        c = c.with_list_id(lid);
    }
    c
}

pub fn build_address(d: &Value) -> Address {
    let mut a = Address::new();
    if let Some(v) = d.get("street_name").and_then(Value::as_str) {
        a = a.with_street_name(v);
    }
    if let Some(v) = d.get("additional_street_name").and_then(Value::as_str) {
        a = a.with_additional_street_name(v);
    }
    if let Some(v) = d.get("building_number").and_then(Value::as_str) {
        a = a.with_building_number(v);
    }
    if let Some(v) = d.get("city_name").and_then(Value::as_str) {
        a = a.with_city_name(v);
    }
    if let Some(v) = d.get("postal_zone").and_then(Value::as_str) {
        a = a.with_postal_zone(v);
    }
    if let Some(v) = d.get("country_subentity").and_then(Value::as_str) {
        a = a.with_country_subentity(v);
    }
    if let Some(lines) = d.get("address_lines").and_then(Value::as_array) {
        for l in lines {
            let mut al = AddressLine::new();
            if let Some(line) = l.get("line").and_then(Value::as_str) {
                al = al.with_line(line);
            }
            a = a.add_address_line(al);
        }
    }
    if let Some(c) = d.get("country") {
        a = a.with_country(build_country(c));
    }
    a
}

pub fn build_contact(d: &Value) -> Contact {
    let mut c = Contact::new();
    if let Some(v) = d.get("id").and_then(Value::as_str) {
        c = c.with_id(v);
    }
    if let Some(v) = d.get("name").and_then(Value::as_str) {
        c = c.with_name(v);
    }
    if let Some(v) = d.get("telephone").and_then(Value::as_str) {
        c = c.with_telephone(v);
    }
    if let Some(v) = d.get("telefax").and_then(Value::as_str) {
        c = c.with_telefax(v);
    }
    if let Some(v) = d.get("electronic_mail").and_then(Value::as_str) {
        c = c.with_electronic_mail(v);
    }
    c
}

pub fn build_tax_scheme(d: &Value) -> TaxScheme {
    let mut ts = TaxScheme::new();
    if let Some(v) = d.get("id").and_then(Value::as_str) {
        ts = ts.with_id(v);
    }
    if let Some(v) = d.get("name").and_then(Value::as_str) {
        ts = ts.with_name(v);
    }
    if let Some(v) = d.get("tax_type_code").and_then(Value::as_str) {
        ts = ts.with_tax_type_code(v);
    }
    if let Some(v) = d.get("currency_code").and_then(Value::as_str) {
        ts = ts.with_currency_code(v);
    }
    ts
}

pub fn build_tax_category(d: &Value) -> TaxCategory {
    let mut tc = TaxCategory::new();
    if let Some(v) = d.get("id").and_then(Value::as_str) {
        tc = tc.with_id(v);
    }
    if let Some(attrs) = d.get("id_attributes").filter(|value| !value.is_null()) {
        tc = tc.with_id_attributes(parse_attrs(attrs));
    }
    if let Some(v) = d.get("name").and_then(Value::as_str) {
        tc = tc.with_name(v);
    }
    if let Some(v) = d.get("percent").and_then(json_decimal) {
        tc = tc.with_percent(v);
    }
    if let Some(ts) = d.get("tax_scheme") {
        tc = tc.with_tax_scheme(build_tax_scheme(ts));
    }
    if let Some(v) = d.get("tax_exemption_reason").and_then(Value::as_str) {
        tc = tc.with_tax_exemption_reason(v);
    }
    if let Some(v) = d.get("tax_exemption_reason_code").and_then(Value::as_str) {
        tc = tc.with_tax_exemption_reason_code(v);
    }
    tc
}

pub fn build_classified_tax_category(d: &Value) -> ClassifiedTaxCategory {
    let mut tc = ClassifiedTaxCategory::new();
    if let Some(v) = d.get("id").and_then(Value::as_str) {
        tc = tc.with_id(v);
    }
    if let Some(v) = d.get("name").and_then(Value::as_str) {
        tc = tc.with_name(v);
    }
    if let Some(v) = d.get("percent").and_then(json_decimal) {
        tc = tc.with_percent(v);
    }
    if let Some(v) = d.get("scheme_id").and_then(Value::as_str) {
        tc = tc.with_scheme_id(v);
    }
    if let Some(v) = d.get("scheme_name").and_then(Value::as_str) {
        tc = tc.with_scheme_name(v);
    }
    if let Some(ts) = d.get("tax_scheme") {
        tc = tc.with_tax_scheme(build_tax_scheme(ts));
    }
    if let Some(v) = d.get("tax_exemption_reason").and_then(Value::as_str) {
        tc = tc.with_tax_exemption_reason(v);
    }
    if let Some(v) = d.get("tax_exemption_reason_code").and_then(Value::as_str) {
        tc = tc.with_tax_exemption_reason_code(v);
    }
    tc
}

pub fn build_party(d: &Value) -> Party {
    let mut p = Party::new();
    if let (Some(ep), Some(scheme)) = (
        d.get("endpoint_id").and_then(Value::as_str),
        d.get("endpoint_id_scheme_id").and_then(Value::as_str),
    ) {
        p = p.with_endpoint_id(ep, scheme);
    }
    if let Some(v) = d.get("party_identification_id").and_then(Value::as_str) {
        p = p.with_party_identification_id(v);
    }
    if let Some(v) = d.get("party_identification_scheme_id").and_then(Value::as_str) {
        p = p.with_party_identification_scheme_id(v);
    }
    if let Some(v) = d.get("party_identification_scheme_name").and_then(Value::as_str) {
        p = p.with_party_identification_scheme_name(v);
    }
    if let Some(v) = d.get("name").and_then(Value::as_str) {
        p = p.with_name(v);
    }
    if let Some(addr) = d.get("postal_address") {
        p = p.with_postal_address(build_address(addr));
    }
    if let Some(addr) = d.get("physical_location") {
        p = p.with_physical_location(build_address(addr));
    }
    if let Some(pts_j) = d.get("party_tax_scheme") {
        let mut pts = PartyTaxScheme::new();
        if let Some(v) = pts_j.get("registration_name").and_then(Value::as_str) {
            pts = pts.with_registration_name(v);
        }
        if let Some(v) = pts_j.get("company_id").and_then(Value::as_str) {
            pts = pts.with_company_id(v);
        }
        if let Some(ts) = pts_j.get("tax_scheme") {
            pts = pts.with_tax_scheme(build_tax_scheme(ts));
        }
        p = p.with_party_tax_scheme(pts);
    }
    if let Some(le_j) = d.get("legal_entity") {
        let mut le = LegalEntity::new();
        if let Some(v) = le_j.get("registration_name").and_then(Value::as_str) {
            le = le.with_registration_name(v);
        }
        if let Some(v) = le_j.get("company_id").and_then(Value::as_str) {
            if let Some(attrs) = le_j.get("company_id_attributes").filter(|value| !value.is_null()) {
                le = le.with_company_id_and_attributes(v, parse_attrs(attrs));
            } else {
                le = le.with_company_id(v);
            }
        }
        if let Some(v) = le_j.get("company_legal_form").and_then(Value::as_str) {
            if let Some(attrs) = le_j
                .get("company_legal_form_attributes")
                .filter(|value| !value.is_null())
            {
                le = le.with_company_legal_form_and_attributes(v, parse_attrs(attrs));
            } else {
                le = le.with_company_legal_form(v);
            }
        }
        p = p.with_legal_entity(le);
    }
    if let Some(c) = d.get("contact") {
        p = p.with_contact(build_contact(c));
    }
    p
}

pub fn build_accounting_party(d: &Value) -> AccountingParty {
    let mut ap = AccountingParty::new();
    if let Some(v) = d.get("supplier_assigned_account_id").and_then(Value::as_str) {
        ap = ap.with_supplier_assigned_account_id(v);
    }
    if let Some(p) = d.get("party") {
        ap = ap.with_party(build_party(p));
    }
    if let Some(c) = d.get("accounting_contact") {
        ap = ap.with_accounting_contact(build_contact(c));
    }
    ap
}

pub fn build_allowance_charge(d: &Value) -> AllowanceCharge {
    let mut ac = AllowanceCharge::new().with_charge_indicator(
        d.get("charge_indicator")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    );
    if let Some(code) = d.get("allowance_charge_reason_code") {
        if let Some(n) = code.as_i64() {
            ac = ac.with_allowance_charge_reason_code(ReasonCode::Numeric(n));
        } else if let Some(s) = code.as_str() {
            ac = ac.with_allowance_charge_reason_code(ReasonCode::Text(s.to_owned()));
        }
    }
    if let Some(v) = d.get("allowance_charge_reason").and_then(Value::as_str) {
        ac = ac.with_allowance_charge_reason(v);
    }
    if let Some(v) = d.get("multiplier_factor_numeric").and_then(json_decimal) {
        ac = ac.with_multiplier_factor_numeric(v);
    }
    if let Some(v) = d.get("base_amount").and_then(json_decimal) {
        ac = ac.with_base_amount(v);
    }
    if let Some(v) = d.get("amount").and_then(json_decimal) {
        ac = ac.with_amount(v);
    }
    if let Some(tc) = d.get("tax_category") {
        ac = ac.with_tax_category(build_tax_category(tc));
    }
    ac
}

pub fn build_tax_total(d: &Value) -> TaxTotal {
    let mut tt = TaxTotal::new();
    if let Some(v) = d.get("tax_amount").and_then(json_decimal) {
        tt = tt.with_tax_amount(v);
    }
    if let Some(subs) = d.get("tax_sub_totals").and_then(Value::as_array) {
        for s in subs {
            let mut st = TaxSubTotal::new();
            if let Some(v) = s.get("taxable_amount").and_then(json_decimal) {
                st = st.with_taxable_amount(v);
            }
            if let Some(v) = s.get("tax_amount").and_then(json_decimal) {
                st = st.with_tax_amount(v);
            }
            if let Some(v) = s.get("percent").and_then(json_decimal) {
                st = st.with_percent(v);
            }
            if let Some(tc) = s.get("tax_category") {
                st = st.with_tax_category(build_tax_category(tc));
            }
            tt = tt.add_tax_sub_total(st);
        }
    }
    tt
}

pub fn build_line(d: &Value) -> InvoiceLine {
    let mut line = InvoiceLine::new();
    if let Some(v) = d.get("id").and_then(Value::as_str) {
        line = line.with_id(v);
    }
    if let Some(v) = d.get("note").and_then(Value::as_str) {
        line = line.with_note(v);
    }
    if let Some(v) = d
        .get("invoiced_quantity")
        .or_else(|| d.get("credited_quantity"))
        .or_else(|| d.get("debited_quantity"))
        .and_then(json_decimal)
    {
        line = line.with_invoiced_quantity(v);
    }
    if let Some(v) = d.get("unit_code").and_then(Value::as_str) {
        line = line.with_unit_code(v);
    }
    if let Some(v) = d.get("unit_code_list_id").and_then(Value::as_str) {
        line = line.with_unit_code_list_id(v);
    }
    if let Some(v) = d.get("line_extension_amount").and_then(json_decimal) {
        line = line.with_line_extension_amount(v);
    }
    if let Some(v) = d.get("accounting_cost_code").and_then(Value::as_str) {
        line = line.with_accounting_cost_code(v);
    }
    if let Some(v) = d.get("accounting_cost").and_then(Value::as_str) {
        line = line.with_accounting_cost(v);
    }
    if let Some(ip_j) = d.get("invoice_period") {
        let mut ip = InvoicePeriod::new();
        if let Some(s) = ip_j.get("start_date").and_then(Value::as_str) {
            ip = ip.with_start_date(UblDate::parse(s).unwrap());
        }
        if let Some(s) = ip_j.get("end_date").and_then(Value::as_str) {
            ip = ip.with_end_date(UblDate::parse(s).unwrap());
        }
        if let Some(c) = ip_j.get("description_code").and_then(json_int) {
            ip = ip.with_description_code(c as i32);
        }
        line = line.with_invoice_period(ip);
    }
    if let Some(olr_j) = d.get("order_line_reference") {
        let mut olr = OrderLineReference::new();
        if let Some(v) = olr_j.get("line_id").and_then(Value::as_str) {
            olr = olr.with_line_id(v);
        }
        line = line.with_order_line_reference(olr);
    }
    if let Some(acs) = d.get("allowance_charges").and_then(Value::as_array) {
        line = line.with_allowance_charges(acs.iter().map(build_allowance_charge).collect());
    }
    if let Some(tt) = d.get("tax_total") {
        line = line.with_tax_total(build_tax_total(tt));
    }
    if let Some(it) = d.get("item") {
        let mut item = Item::new();
        if let Some(v) = it.get("description").and_then(Value::as_str) {
            item = item.with_description(v);
        }
        if let Some(v) = it.get("name").and_then(Value::as_str) {
            item = item.with_name(v);
        }
        if let Some(v) = it.get("buyers_item_identification").and_then(Value::as_str) {
            item = item.with_buyers_item_identification(v);
        }
        if let Some(v) = it.get("sellers_item_identification").and_then(Value::as_str) {
            item = item.with_sellers_item_identification(v);
        }
        if let Some(v) = it.get("standard_item_identification").and_then(Value::as_str) {
            if let Some(attrs) = it
                .get("standard_item_identification_attributes")
                .filter(|value| !value.is_null())
            {
                item = item.with_standard_item_identification_and_attributes(v, parse_attrs(attrs));
            } else {
                item = item.with_standard_item_identification(v);
            }
        }
        if let Some(c) = it.get("origin_country") {
            item = item.with_origin_country(build_country(c));
        }
        if let Some(cc_j) = it.get("commodity_classification") {
            let mut cc = CommodityClassification::new();
            if let Some(v) = cc_j.get("item_classification_code").and_then(Value::as_str) {
                cc = cc.with_item_classification_code(v);
            }
            if let Some(v) = cc_j.get("item_classification_list_id").and_then(Value::as_str) {
                cc = cc.with_item_classification_list_id(v);
            }
            if let Some(v) = cc_j
                .get("item_classification_list_version_id")
                .and_then(Value::as_str)
            {
                cc = cc.with_item_classification_list_version_id(v);
            }
            item = item.with_commodity_classification(cc);
        }
        if let Some(ctc) = it.get("classified_tax_category") {
            item = item.with_classified_tax_category(build_classified_tax_category(ctc));
        }
        if let Some(props) = it.get("additional_item_properties").and_then(Value::as_array) {
            for pr in props {
                let mut p = AdditionalItemProperty::new();
                if let Some(v) = pr.get("name").and_then(Value::as_str) {
                    p = p.with_name(v);
                }
                if let Some(v) = pr.get("value").and_then(Value::as_str) {
                    p = p.with_value(v);
                }
                item = item.add_additional_item_property(p);
            }
        }
        line = line.with_item(item);
    }
    if let Some(pr) = d.get("price") {
        let mut price = Price::new();
        if let Some(v) = pr.get("price_amount").and_then(json_decimal) {
            price = price.with_price_amount(v);
        }
        if let Some(v) = pr.get("base_quantity").and_then(json_decimal) {
            price = price.with_base_quantity(v);
        }
        if let Some(v) = pr.get("unit_code").and_then(Value::as_str) {
            price = price.with_unit_code(v);
        }
        if let Some(v) = pr.get("unit_code_list_id").and_then(Value::as_str) {
            price = price.with_unit_code_list_id(v);
        }
        if let Some(ac) = pr.get("allowance_charge") {
            price = price.with_allowance_charge(build_allowance_charge(ac));
        }
        line = line.with_price(price);
    }
    line
}

pub fn build_invoice_from_json(d: &Value, assets_dir: &std::path::Path) -> Invoice {
    let mut inv = Invoice::new();
    if let Some(v) = d.get("ubl_version_id").and_then(Value::as_str) {
        inv = inv.with_ubl_version_id(v);
    }
    if let Some(v) = d.get("customization_id").and_then(Value::as_str) {
        inv = inv.with_customization_id(v);
    }
    if let Some(v) = d.get("profile_id").and_then(Value::as_str) {
        inv = inv.with_profile_id(v);
    }
    if let Some(v) = d.get("id").and_then(Value::as_str) {
        inv = inv.with_id(v);
    }
    if let Some(v) = d.get("copy_indicator").and_then(Value::as_bool) {
        inv = inv.with_copy_indicator(v);
    }
    if let Some(v) = d.get("issue_date").and_then(Value::as_str) {
        inv = inv.with_issue_date(UblDate::parse(v).unwrap());
    }
    if let Some(v) = d.get("issue_time").and_then(php_time) {
        inv = inv.with_issue_time(v);
    }
    if let Some(v) = d.get("due_date").and_then(Value::as_str) {
        inv = inv.with_due_date(UblDate::parse(v).unwrap());
    }
    if let Some(v) = d.get("invoice_type_code").and_then(json_int) {
        inv = inv.with_invoice_type_code(v as i32);
    }
    if let Some(v) = d.get("note").and_then(Value::as_str) {
        inv = inv.with_note(v);
    }
    if let Some(v) = d.get("tax_point_date").and_then(Value::as_str) {
        inv = inv.with_tax_point_date(UblDate::parse(v).unwrap());
    }
    if let Some(v) = d.get("document_currency_code").and_then(Value::as_str) {
        inv = inv.with_document_currency_code(v);
    }
    if let Some(v) = d.get("tax_currency_code").and_then(Value::as_str) {
        inv = inv.with_tax_currency_code(v);
    }
    if let Some(v) = d.get("accounting_cost_code").and_then(Value::as_str) {
        inv = inv.with_accounting_cost_code(v);
    }
    if let Some(v) = d.get("buyer_reference").and_then(Value::as_str) {
        inv = inv.with_buyer_reference(v);
    }
    if let Some(ip_j) = d.get("invoice_period") {
        let mut ip = InvoicePeriod::new();
        if let Some(s) = ip_j.get("start_date").and_then(Value::as_str) {
            ip = ip.with_start_date(UblDate::parse(s).unwrap());
        }
        if let Some(s) = ip_j.get("end_date").and_then(Value::as_str) {
            ip = ip.with_end_date(UblDate::parse(s).unwrap());
        }
        if let Some(c) = ip_j.get("description_code").and_then(json_int) {
            ip = ip.with_description_code(c as i32);
        }
        inv = inv.with_invoice_period(ip);
    }
    if let Some(or_j) = d.get("order_reference") {
        let mut or = OrderReference::new();
        if let Some(v) = or_j.get("id").and_then(Value::as_str) {
            or = or.with_id(v);
        }
        if let Some(v) = or_j.get("sales_order_id").and_then(Value::as_str) {
            or = or.with_sales_order_id(v);
        }
        if let Some(v) = or_j.get("issue_date").and_then(Value::as_str) {
            or = or.with_issue_date(UblDate::parse(v).unwrap());
        }
        inv = inv.with_order_reference(or);
    }
    if let Some(br_j) = d.get("billing_reference") {
        let mut br = BillingReference::new();
        if let Some(idr_j) = br_j.get("invoice_document_reference") {
            let mut idr = InvoiceDocumentReference::new();
            if let Some(v) = idr_j.get("original_invoice_id").and_then(Value::as_str) {
                idr = idr.with_original_invoice_id(v);
            }
            if let Some(v) = idr_j.get("issue_date").and_then(Value::as_str) {
                idr = idr.with_issue_date(UblDate::parse(v).unwrap());
            }
            br = br.with_invoice_document_reference(idr);
        }
        inv = inv.with_billing_reference(br);
    }
    // A reference is written when its object is given, with its ID when it has one, as PHP writes it.
    macro_rules! reference {
        ($key:literal, $reference:ident, $with:ident) => {
            if let Some(reference) = d.get($key).filter(|value| value.is_object()) {
                let mut built = $reference::new();
                if let Some(id) = reference.get("id").and_then(Value::as_str) {
                    built = built.with_id(id);
                }
                inv = inv.$with(built);
            }
        };
    }
    reference!(
        "contract_document_reference",
        ContractDocumentReference,
        with_contract_document_reference
    );
    reference!(
        "despatch_document_reference",
        DespatchDocumentReference,
        with_despatch_document_reference
    );
    reference!(
        "receipt_document_reference",
        ReceiptDocumentReference,
        with_receipt_document_reference
    );
    reference!(
        "originator_document_reference",
        OriginatorDocumentReference,
        with_originator_document_reference
    );
    reference!("project_reference", ProjectReference, with_project_reference);
    if let Some(adrs) = d.get("additional_document_references").and_then(Value::as_array) {
        for r in adrs {
            let mut adr = AdditionalDocumentReference::new();
            if let Some(v) = r.get("id").and_then(Value::as_str) {
                adr = adr.with_id(v);
            }
            if let Some(v) = r.get("document_type_code").and_then(Value::as_str) {
                adr = adr.with_document_type_code(v);
            }
            if let Some(v) = r.get("document_type").and_then(Value::as_str) {
                adr = adr.with_document_type(v);
            }
            if let Some(v) = r.get("document_description").and_then(Value::as_str) {
                adr = adr.with_document_description(v);
            }
            if let Some(att_j) = r.get("attachment") {
                let mut att = Attachment::new();
                if let Some(f) = att_j.get("synthetic_pdf_file").and_then(Value::as_str) {
                    att = att.with_file_path(assets_dir.join(f));
                }
                if let Some(b64) = att_j.get("base64_content").and_then(Value::as_str) {
                    att = att.with_base64_content(
                        b64,
                        att_j.get("file_name").and_then(Value::as_str).map(str::to_owned),
                        att_j.get("mime_type").and_then(Value::as_str).map(str::to_owned),
                    );
                }
                if let Some(ext) = att_j.get("external_reference").and_then(Value::as_str) {
                    att = att.with_external_reference(ext);
                }
                adr = adr.with_attachment(att);
            }
            inv = inv.add_additional_document_reference(adr);
        }
    }
    if let Some(ap) = d.get("accounting_supplier_party") {
        inv = inv.with_accounting_supplier_party(build_accounting_party(ap));
    }
    if let Some(ap) = d.get("accounting_customer_party") {
        inv = inv.with_accounting_customer_party(build_accounting_party(ap));
    }
    if let Some(pp_j) = d.get("payee_party") {
        let mut pp = PayeeParty::new();
        if let Some(v) = pp_j.get("party_identification_id").and_then(Value::as_str) {
            pp = pp.with_party_identification_id(v);
        }
        if let Some(v) = pp_j.get("party_identification_scheme_id").and_then(Value::as_str) {
            pp = pp.with_party_identification_scheme_id(v);
        }
        if let Some(v) = pp_j.get("party_name").and_then(Value::as_str) {
            pp = pp.with_party_name(v);
        }
        if let Some(v) = pp_j.get("party_legal_entity_company_id").and_then(Value::as_str) {
            pp = pp.with_party_legal_entity_company_id(v);
        }
        if let Some(v) = pp_j
            .get("party_legal_entity_company_scheme_id")
            .and_then(Value::as_str)
        {
            pp = pp.with_party_legal_entity_company_scheme_id(v);
        }
        inv = inv.with_payee_party(pp);
    }
    if let Some(del_j) = d.get("delivery") {
        let mut del = Delivery::new();
        if let Some(v) = del_j.get("actual_delivery_date").and_then(Value::as_str) {
            del = del.with_actual_delivery_date(UblDate::parse(v).unwrap());
        }
        if let Some(loc) = del_j.get("delivery_location") {
            del = del.with_delivery_location(build_address(loc));
        }
        if let Some(party) = del_j.get("delivery_party") {
            del = del.with_delivery_party(build_party(party));
        }
        inv = inv.with_delivery(del);
    }
    if let Some(pms) = d.get("payment_means").and_then(Value::as_array) {
        let mut list = Vec::new();
        for pm_j in pms {
            let mut pm = PaymentMeans::new();
            if let Some(v) = pm_j.get("payment_means_code").and_then(Value::as_str) {
                pm = pm.with_payment_means_code(v);
            }
            if let Some(attrs) = pm_j
                .get("payment_means_code_attributes")
                .filter(|value| !value.is_null())
            {
                pm = pm.with_payment_means_code_attributes(parse_attrs(attrs));
            }
            if let Some(v) = pm_j.get("payment_due_date").and_then(Value::as_str) {
                pm = pm.with_payment_due_date(UblDate::parse(v).unwrap());
            }
            if let Some(v) = pm_j.get("instruction_id").and_then(Value::as_str) {
                pm = pm.with_instruction_id(v);
            }
            if let Some(v) = pm_j.get("instruction_note").and_then(Value::as_str) {
                pm = pm.with_instruction_note(v);
            }
            if let Some(v) = pm_j.get("payment_id").and_then(Value::as_str) {
                pm = pm.with_payment_id(v);
            }
            if let Some(pfa_j) = pm_j.get("payee_financial_account") {
                let mut pfa = PayeeFinancialAccount::new();
                if let Some(v) = pfa_j.get("id").and_then(Value::as_str) {
                    pfa = pfa.with_id(v);
                }
                if let Some(v) = pfa_j.get("name").and_then(Value::as_str) {
                    pfa = pfa.with_name(v);
                }
                if let Some(fib) = pfa_j
                    .get("financial_institution_branch")
                    .and_then(|o| o.get("id"))
                    .and_then(Value::as_str)
                {
                    pfa =
                        pfa.with_financial_institution_branch(FinancialInstitutionBranch::new().with_id(fib));
                }
                pm = pm.with_payee_financial_account(pfa);
            }
            if let Some(m_j) = pm_j.get("payment_mandate") {
                let mut m = PaymentMandate::new();
                if let Some(v) = m_j.get("id").and_then(Value::as_str) {
                    m = m.with_id(v);
                }
                if let Some(pfa_j) = m_j.get("payee_financial_account") {
                    let mut pfa = PayeeFinancialAccount::new();
                    if let Some(v) = pfa_j.get("id").and_then(Value::as_str) {
                        pfa = pfa.with_id(v);
                    }
                    m = m.with_payee_financial_account(pfa);
                }
                pm = pm.with_payment_mandate(m);
            }
            list.push(pm);
        }
        inv = inv.with_payment_means(list);
    }
    if let Some(pt_j) = d.get("payment_terms") {
        let mut pt = PaymentTerms::new();
        if let Some(v) = pt_j.get("note").and_then(Value::as_str) {
            pt = pt.with_note(v);
        }
        if let Some(v) = pt_j.get("settlement_discount_percent").and_then(json_decimal) {
            pt = pt.with_settlement_discount_percent(v);
        }
        if let Some(v) = pt_j.get("amount").and_then(json_decimal) {
            pt = pt.with_amount(v);
        }
        if let Some(sp_j) = pt_j.get("settlement_period") {
            let mut sp = SettlementPeriod::new();
            if let Some(v) = sp_j.get("start_date").and_then(Value::as_str) {
                sp = sp.with_start_date(UblDate::parse(v).unwrap());
            }
            if let Some(v) = sp_j.get("end_date").and_then(Value::as_str) {
                sp = sp.with_end_date(UblDate::parse(v).unwrap());
            }
            pt = pt.with_settlement_period(sp);
        }
        inv = inv.with_payment_terms(pt);
    }
    if let Some(acs) = d.get("allowance_charges").and_then(Value::as_array) {
        inv = inv.with_allowance_charges(acs.iter().map(build_allowance_charge).collect());
    }
    if let Some(tt) = d.get("tax_total") {
        inv = inv.with_tax_total(build_tax_total(tt));
    }
    if let Some(lmt_j) = d.get("legal_monetary_total") {
        let mut lmt = LegalMonetaryTotal::new();
        if let Some(v) = lmt_j.get("line_extension_amount").and_then(json_decimal) {
            lmt = lmt.with_line_extension_amount(v);
        }
        if let Some(v) = lmt_j.get("tax_exclusive_amount").and_then(json_decimal) {
            lmt = lmt.with_tax_exclusive_amount(v);
        }
        if let Some(v) = lmt_j.get("tax_inclusive_amount").and_then(json_decimal) {
            lmt = lmt.with_tax_inclusive_amount(v);
        }
        if let Some(v) = lmt_j.get("allowance_total_amount").and_then(json_decimal) {
            lmt = lmt.with_allowance_total_amount(v);
        }
        if let Some(v) = lmt_j.get("charge_total_amount").and_then(json_decimal) {
            lmt = lmt.with_charge_total_amount(v);
        }
        if let Some(v) = lmt_j.get("prepaid_amount").and_then(json_decimal) {
            lmt = lmt.with_prepaid_amount(v);
        }
        if let Some(v) = lmt_j.get("payable_rounding_amount").and_then(json_decimal) {
            lmt = lmt.with_payable_rounding_amount(v);
        }
        if let Some(v) = lmt_j.get("payable_amount").and_then(json_decimal) {
            lmt = lmt.with_payable_amount(v);
        }
        inv = inv.with_legal_monetary_total(lmt);
    }
    if let Some(lines) = d.get("invoice_lines").and_then(Value::as_array) {
        inv = inv.with_invoice_lines(lines.iter().map(build_line).collect());
    }
    inv
}

pub fn build_credit_note_from_json(d: &Value, assets_dir: &std::path::Path) -> CreditNote {
    let header = build_invoice_from_json(d, assets_dir);
    let lines = d
        .get("credit_note_lines")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|l| CreditNoteLine::from_invoice_line(build_line(l)))
                .collect()
        })
        .unwrap_or_default();
    let mut note = CreditNote::from_invoice(header.clone(), lines);
    // PHP's generator takes the type code of the case as it is. `from_invoice` gives a header that
    // still has the code of an invoice the code of a credit note, so the case's code is set again.
    if let Some(code) = header.invoice_type_code()
        && note.header().invoice_type_code() != Some(code)
    {
        *note.header_mut() = note.header().clone().with_invoice_type_code(code);
    }
    note
}

pub fn build_debit_note_from_json(d: &Value, assets_dir: &std::path::Path) -> DebitNote {
    let header = build_invoice_from_json(d, assets_dir);
    let lines = d
        .get("debit_note_lines")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|l| DebitNoteLine::from_invoice_line(build_line(l)))
                .collect()
        })
        .unwrap_or_default();
    let mut note = DebitNote::from_invoice(header.clone(), lines);
    if let Some(code) = header.invoice_type_code()
        && note.header().invoice_type_code() != Some(code)
    {
        *note.header_mut() = note.header().clone().with_invoice_type_code(code);
    }
    note
}
