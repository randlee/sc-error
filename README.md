# sc-error

One error type for Rust libraries: each error is declared once, crosses crates without conversion, and reaches other
languages as one JSON document.

| Crate | Use |
|---|---|
| [`sc-error`](crates/sc-error/README.md) | The error type, the macros and the JSON document. Depend on this one. |
| [`sc-error-macros`](crates/sc-error-macros/README.md) | The code generator behind `sc-error`. Do not depend on it directly. |
| [`sc-error-cli`](crates/sc-error-cli/README.md) | Exit codes, and the error on stderr. |
| [`sc-error-http`](crates/sc-error-http/README.md) | HTTP status and response body, and reading a document back. |
| [`sc-error-py`](crates/sc-error-py/README.md) | A Python value for a PyO3 module. |
| [`@synaptic-canvas/sc-error`](packages/sc-error-ts/README.md) | The TypeScript type and check. |

- [Error strategies](crates/sc-error/docs/strategies.md)
- [The JSON document](crates/sc-error/docs/error-document.md)
- [Design rules](docs/adrs/0001-sc-error-design.md), with the [design documents](docs/design/0.2.0.md) and the
  [decision history](docs/history/adr-0029-decisions.md)
- [Changelog](CHANGELOG.md)

## Development

`just setup` installs the tools. `just lint` and `just test` run the checks of the Rust crates; `npm test` in
`packages/sc-error-ts` runs those of the TypeScript package. Open pull requests against `develop`; `main` holds
the released versions.

## Release version bumps

Bump the workspace, internal exact pins and npm package metadata together. Refresh both
`Cargo.lock` and `crates/sc-error-http/tests/consumer/Cargo.lock`; for the isolated consumer,
run `cargo update --manifest-path crates/sc-error-http/tests/consumer/Cargo.toml -p sc-error`.
Its CI tests use `--locked`, so leaving the old local crate versions there blocks the release.
