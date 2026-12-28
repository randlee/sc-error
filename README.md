# sc-error

One error type for Rust libraries: each error is declared once, crosses crates without conversion, and reaches other
languages as one JSON document.

| Crate | Use |
|---|---|
| [`sc-error`](crates/sc-error/README.md) | The error type, the macros and the JSON document. Depend on this one. |
| [`sc-error-macros`](crates/sc-error-macros/README.md) | The code generator behind `sc-error`. Do not depend on it directly. |

- [Error strategies](crates/sc-error/docs/strategies.md)
- [The JSON document](crates/sc-error/docs/error-document.md)
- [Design rules](docs/adrs/0001-sc-error-design.md), with the [design documents](docs/design/0.2.0.md) and the
  [decision history](docs/history/adr-0029-decisions.md)
- [Changelog](CHANGELOG.md)

## Development

`just setup` installs the tools. `just lint` and `just test` run the checks. Open pull requests against `develop`; `main` holds
the released versions.
