//! Synthetic-data scan test: fails if any file in fixtures, tests, examples, fuzz corpora, or docs
//! contains a checksum-valid IBAN, a checksum-valid Belgian enterprise/VAT number, or a non-example
//! email address.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root")
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if matches!(
            name_str.as_ref(),
            ".git" | "target" | "vendor" | "node_modules" | "composer.lock" | "Cargo.lock"
        ) {
            continue;
        }
        if path.is_dir() {
            collect_files(&path, out);
        } else if path.is_file() {
            out.push(path);
        }
    }
}

/// Returns ISO 13616 expected IBAN length for known country codes.
fn iban_country_length(country: &str) -> Option<usize> {
    match country {
        "NO" => Some(15),
        "BE" => Some(16),
        "DK" | "FO" | "FI" | "GL" | "NL" => Some(18),
        "MK" | "SI" => Some(19),
        "AT" | "BA" | "EE" | "KZ" | "XK" | "LT" | "LU" => Some(20),
        "HR" | "LV" | "LI" | "CH" => Some(21),
        "BH" | "BG" | "CR" | "GE" | "DE" | "IE" | "ME" | "RS" | "GB" => Some(22),
        "GI" | "IQ" | "IL" | "AE" => Some(23),
        "AD" | "CZ" | "MD" | "PK" | "RO" | "SA" | "SK" | "ES" | "SE" | "TN" | "VG" => Some(24),
        "PT" | "ST" => Some(25),
        "IS" | "TR" => Some(26),
        "FR" | "GR" | "IT" | "MR" | "MC" | "SM" => Some(27),
        "AL" | "AZ" | "BY" | "CY" | "DO" | "GT" | "HU" | "LB" | "PL" => Some(28),
        "BR" | "PS" | "QA" | "UA" => Some(29),
        "JO" | "KW" | "MU" => Some(30),
        "MT" | "SC" => Some(31),
        "LC" => Some(32),
        _ => None,
    }
}

fn is_checksum_valid_iban(candidate: &str) -> bool {
    let bytes = candidate.as_bytes();
    if bytes.len() < 15 || bytes.len() > 34 {
        return false;
    }
    if !bytes[0].is_ascii_uppercase()
        || !bytes[1].is_ascii_uppercase()
        || !bytes[2].is_ascii_digit()
        || !bytes[3].is_ascii_digit()
    {
        return false;
    }
    let country = &candidate[0..2];
    let Some(expected_len) = iban_country_length(country) else {
        return false;
    };
    if bytes.len() != expected_len {
        return false;
    }
    if !bytes[4..].iter().all(u8::is_ascii_alphanumeric) {
        return false;
    }

    // ISO 13616 mod-97 check: move first 4 chars to end, expand A..Z -> 10..35, compute mod 97 == 1.
    let mut rem: u32 = 0;
    for &b in bytes[4..].iter().chain(&bytes[..4]) {
        if b.is_ascii_digit() {
            rem = (rem * 10 + u32::from(b - b'0')) % 97;
        } else if b.is_ascii_uppercase() {
            let val = u32::from(b - b'A') + 10;
            rem = (rem * 100 + val) % 97;
        } else {
            return false;
        }
    }
    rem == 1
}

/// Checks whether a 10-digit Belgian enterprise number (`0XXXXXXXXX` or `1XXXXXXXXX`) passes mod-97.
fn is_checksum_valid_be_enterprise(digits: &str) -> bool {
    let b = digits.as_bytes();
    if b.len() != 10 || !b.iter().all(u8::is_ascii_digit) {
        return false;
    }
    if b[0] != b'0' && b[0] != b'1' {
        return false;
    }
    let Ok(base) = digits[..8].parse::<u64>() else {
        return false;
    };
    let Ok(check) = digits[8..10].parse::<u64>() else {
        return false;
    };
    97 - (base % 97) == check
}

fn scan_content(rel: &str, content: &str, violations: &mut Vec<String>) {
    // 1. Scan alphanumeric tokens for checksum-valid IBANs and BE VAT/enterprise numbers.
    let bytes = content.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_alphanumeric() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_alphanumeric() {
                i += 1;
            }
            let token = &content[start..i];

            if is_checksum_valid_iban(token) {
                violations.push(format!("{rel}: checksum-valid IBAN `{token}`"));
            }

            if let Some(rest) = token.strip_prefix("BE")
                && rest.len() == 10
                && is_checksum_valid_be_enterprise(rest)
            {
                violations.push(format!("{rel}: checksum-valid Belgian VAT `{token}`"));
            }

            if token.len() == 10 && is_checksum_valid_be_enterprise(token) {
                violations.push(format!(
                    "{rel}: checksum-valid Belgian enterprise number `{token}`"
                ));
            }
        } else {
            i += 1;
        }
    }

    // 2. Also scan space-separated IBANs (e.g. `XX00 0000 0000 0000`) and dot-formatted BE numbers (`0000.000.000`).
    for line in content.lines() {
        let mut idx = 0;
        let lb = line.as_bytes();
        while idx + 12 <= lb.len() {
            if lb[idx].is_ascii_uppercase()
                && lb[idx + 1].is_ascii_uppercase()
                && lb[idx + 2].is_ascii_digit()
                && lb[idx + 3].is_ascii_digit()
                && (idx == 0 || !lb[idx - 1].is_ascii_alphanumeric())
            {
                let mut compact = String::new();
                let mut j = idx;
                while j < lb.len() && (lb[j].is_ascii_alphanumeric() || lb[j] == b' ') {
                    if lb[j] != b' ' {
                        compact.push(lb[j] as char);
                    }
                    j += 1;
                    if compact.len() >= 15 && is_checksum_valid_iban(&compact) {
                        violations.push(format!("{rel}: checksum-valid spaced IBAN `{compact}`"));
                        break;
                    }
                    if compact.len() > 34 {
                        break;
                    }
                }
            }
            idx += 1;
        }
    }

    // 3. Scan for non-example email addresses (skipping SPDX/license/git-author files).
    for token in content
        .split(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\'' | '(' | ')' | ',' | ';'))
    {
        let Some((local, domain)) = token.split_once('@') else {
            continue;
        };
        if local.is_empty()
            || domain.is_empty()
            || !domain.contains('.')
            || local.contains('/')
            || domain.contains('/')
            || domain.contains(':')
            || !local
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'+'))
            || !domain
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'))
        {
            continue;
        }
        let lower = domain.to_ascii_lowercase();
        let allowed = lower == "example.com"
            || lower == "example.org"
            || lower == "example.net"
            || lower == "example.test"
            || lower.ends_with(".example.com")
            || lower.ends_with(".example.test")
            || lower == "users.noreply.github.com";
        if !allowed {
            violations.push(format!("{rel}: non-example email `{token}`"));
        }
    }
}

#[test]
fn repository_contains_only_synthetic_identifiers() {
    // Sanity-check the detectors themselves on synthetically constructed valid vs invalid values.
    assert!(!is_checksum_valid_iban("BE00000000000000"));
    assert!(!is_checksum_valid_iban("NL00XXXX0000000000"));
    assert!(!is_checksum_valid_be_enterprise("0000000000"));
    assert!(!is_checksum_valid_be_enterprise("0000000001"));

    // Construct a mathematically valid IBAN & BE enterprise number dynamically so no real-looking
    // literal ever appears in source code.
    let dynamic_valid_be = format!("00000000{}", 97u32);
    assert!(is_checksum_valid_be_enterprise(&dynamic_valid_be));
    let dynamic_valid_iban = format!("BE{}000000000000", 98u32 - 44u32);
    assert!(is_checksum_valid_iban(&dynamic_valid_iban));

    let root = repo_root();
    let mut files = Vec::new();
    for subdir in ["conformance", "crates", "docs", "design", "fuzz"] {
        let p = root.join(subdir);
        if p.exists() {
            collect_files(&p, &mut files);
        }
    }
    let readme = root.join("README.md");
    if readme.exists() {
        files.push(readme);
    }

    let mut violations = Vec::new();
    for path in files {
        let rel = path
            .strip_prefix(&root)
            .unwrap_or(&path)
            .to_string_lossy()
            .into_owned();
        if rel.ends_with("/LICENSE") || rel.ends_with("/NOTICE") {
            continue;
        }
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        scan_content(&rel, &content, &mut violations);
    }

    assert!(
        violations.is_empty(),
        "synthetic data scan found real/checksum-valid identifiers:\n{}",
        violations.join("\n")
    );
}
