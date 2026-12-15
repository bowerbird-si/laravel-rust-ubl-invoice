#![no_main]

use laravel_rust_ubl_invoice_core::{Reader, ReaderLimits};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let reader = Reader::with_limits(
        ReaderLimits::new()
            .with_max_xml_bytes(256 * 1024)
            .with_max_depth(32)
            .with_max_elements(4_096)
            .with_max_text_bytes(256 * 1024),
    );
    let _ = reader.parse_bytes(data);
});
