//! Rust port of num-num/ubl-invoice: build and read OASIS UBL 2.1, EN 16931 and Peppol BIS Billing 3.0 invoices, credit notes and debit notes.
//!
//! Upstream: <https://github.com/num-num/ubl-invoice>
//!
//! ```
//! assert_eq!(laravel_rust_ubl_invoice::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_ubl_invoice::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
