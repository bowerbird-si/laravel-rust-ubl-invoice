# UBL Invoice for Laravel for Rust

Rust port of `num-num/ubl-invoice` v2.4.1 for building and reading OASIS UBL 2.1, EN 16931, and Peppol BIS Billing 3.0 invoices, credit notes, and debit notes.

`laravel-rust-ubl-invoice` provides a framework-free core crate (`laravel-rust-ubl-invoice-core`) and a Laravel for Rust adapter (`laravel-rust-ubl-invoice`) with a service provider, typed configuration, and validation rule.

## Reading order

| If you want to... | Read |
| --- | --- |
| Install the package and generate your first invoice | [Getting started](getting-started.md) |
| Build Peppol BIS Billing 3.0 and EN 16931 documents | [Peppol and EN 16931](peppol-and-en16931.md) |
| Copy working end-to-end recipes for billing and validation | [Cookbook](cookbook.md) |
| Look up configuration keys, limits, errors, and code lists | [Reference](reference.md) |
| Move existing PHP `num-num/ubl-invoice` code to Rust | [Migrating from PHP](migrating-from-php.md) |
| Diagnose validation failures and XML parsing errors | [Troubleshooting](troubleshooting.md) |
| Review XXE protection, reader bounds, and attachment rules | [Security](security.md) |

Community package, not affiliated with Laravel.
