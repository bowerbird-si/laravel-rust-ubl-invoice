# Conformance

PHP is the oracle. The pinned PHP project in `php/` runs every case in `cases/` through
`num-num/ubl-invoice` v2.4.1 and writes the results to `fixtures/`. Both the Rust and Go tests
compare their output with those fixtures.

```text
conformance/
├── cases/       inputs, one case per call or scenario, each with a stable id
│                (`decimal.json` holds the cases of the Decimal reference model)
├── php/         the Composer project that pins num-num/ubl-invoice v2.4.1
├── fixtures/    PHP's output, generated and committed, with provenance
└── generate.sh  the regeneration command named in parity.toml
```

## Case counting rule

`[fixtures] count` in `parity.toml` equals `total_cases` in `conformance/fixtures/manifest.json`:
the sum of the entries in the `cases` arrays across the group fixture files that hold the
behaviour of the PHP package (`codelists.json`, `number_formatter.json`, `validation.json`,
`write.json`, `read.json`).

`decimal.json` is not among them: the manifest names it under `design`. It holds no behaviour of
the package but a reference model for exact decimals, written with PHP's strings and integers,
which the Rust and the Go port check their `Decimal` against.

## Regeneration

Regenerate in the pinned image (`[environment] image` in `parity.toml`), then compare:

```sh
scripts/kit parity regenerate
scripts/kit parity check     # fails if the committed fixtures differ from what PHP generates
```

Never edit a fixture by hand. The `php-parity` skill describes cases, diffs and differences from PHP.
