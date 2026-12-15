#![no_main]

use laravel_rust_ubl_invoice_core::{Generator, GeneratorConfig, Reader, ReaderLimits, UblDocument};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let reader = Reader::with_limits(
        ReaderLimits::new()
            .with_max_xml_bytes(128 * 1024)
            .with_max_depth(32)
            .with_max_elements(2_048)
            .with_max_text_bytes(128 * 1024),
    );
    let generator =
        Generator::with_config(GeneratorConfig::new().with_allow_file_attachments(false));

    if let Ok(doc) = reader.parse_bytes(data) {
        let regenerated = match &doc {
            UblDocument::Invoice(inv) => generator.generate_invoice(inv, "EUR"),
            UblDocument::CreditNote(cn) => generator.generate_credit_note(cn, "EUR"),
            UblDocument::DebitNote(dn) => generator.generate_debit_note(dn, "EUR"),
            _ => return,
        };
        if let Ok(xml) = regenerated {
            let _ = reader.parse(&xml);
        }
    }
});
