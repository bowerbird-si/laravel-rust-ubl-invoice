//! Laravel for Rust service provider registering [`crate::UblInvoiceConfig`] and
//! [`crate::UblInvoiceService`].

use laravel::config::{Config as LaravelConfig, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::{UblInvoiceConfig, UblInvoiceService};

/// Registers [`UblInvoiceConfig`] from `UBL_INVOICE_*` environment variables and binds a
/// singleton [`UblInvoiceService`] and [`laravel_rust_ubl_invoice_core::Reader`] in the container.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_ubl_invoice::UblInvoiceServiceProvider;
///
/// let _builder = Application::configure().with_providers(|providers| {
///     providers.add(UblInvoiceServiceProvider);
/// });
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct UblInvoiceServiceProvider;

impl ServiceProvider for UblInvoiceServiceProvider {
    fn config(&self, config: &mut LaravelConfig, env: &Env) {
        let mut section = UblInvoiceConfig::default();
        if let Some(v) = env.get::<String>("UBL_INVOICE_CURRENCY") {
            section.default_currency = v;
        }
        if let Some(v) = env.get::<usize>("UBL_INVOICE_MAX_XML_BYTES") {
            section.max_xml_bytes = v;
        }
        if let Some(v) = env.get::<usize>("UBL_INVOICE_MAX_DEPTH") {
            section.max_depth = v;
        }
        if let Some(v) = env.get::<usize>("UBL_INVOICE_MAX_ELEMENTS") {
            section.max_elements = v;
        }
        if let Some(v) = env.get::<usize>("UBL_INVOICE_MAX_ATTRIBUTES_PER_ELEMENT") {
            section.max_attributes_per_element = v;
        }
        if let Some(v) = env.get::<usize>("UBL_INVOICE_MAX_TEXT_BYTES") {
            section.max_text_bytes = v;
        }
        if let Some(v) = env.get::<bool>("UBL_INVOICE_ALLOW_FILE_ATTACHMENTS") {
            section.allow_file_attachments = v;
        }
        if let Some(v) = env.get::<usize>("UBL_INVOICE_MAX_ATTACHMENT_BYTES") {
            section.max_attachment_bytes = v;
        }
        config.set(section);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(|app: Container| async move {
            let section = app
                .config()
                .get::<UblInvoiceConfig>()
                .cloned()
                .unwrap_or_default();
            Ok(UblInvoiceService::new(section))
        });

        app.singleton(|app: Container| async move {
            let section = app
                .config()
                .get::<UblInvoiceConfig>()
                .cloned()
                .unwrap_or_default();
            Ok(laravel_rust_ubl_invoice_core::Reader::with_limits(
                section.to_reader_limits(),
            ))
        });
    }
}
