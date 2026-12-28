# sc-error-http

HTTP status mapping and sc-error/1 response bodies, with an optional axum adapter.
The crate belongs to the sc-error workspace and has no sc-runtime dependency.
It inherits the workspace release version and core sc-error dependency.

```rust
use sc_error::{Error, standard};
use sc_error_http::{ErrorDocument, response};

let error = Error::argument("limit", "a positive integer", "zero");
let table = [(standard::ARGUMENT, 422)];
let reply = response(&error, &table);
assert_eq!(reply.status(), 422);
assert_eq!(reply.headers()["content-type"], "application/json");
assert_eq!(reply.body(), &error.to_json());
assert_eq!(ErrorDocument::from(&error).to_json(), error.to_json());
```

`DEFAULT_STATUS` maps ARGUMENT and USAGE to 400, and IO and INTERNAL to 500.
Caller tables use the first matching class name. For unmapped classes,
`status` and `status_for_class` return 500. To supply a different fallback,
use `status_or(&error, &table, 503)` or `status_for_class_or(name, &table, 503)`.
These lookups leave the behavior of `response` and `HttpError` unchanged.
An invalid HTTP status in a caller table is rendered as 500.

`ErrorDocument` implements serde serialization and deserialization. Its eight
public fields mirror sc-error/1. In 0.2.3, `details` is an ordered `sc_error::Field`
object and `cause` is a `Vec<sc_error::Field>`, replacing the former `serde_json`
values. Match `Field::Object` and `Field::List` to inspect or edit them; edits
are reflected by serialization. `to_json()` preserves sc-error's field order,
control-character escaping and floating-point spelling; ordinary serde output
is JSON-value equivalent. Unknown input keys are ignored.

Enable the `axum` feature to use `HttpError::new(error)` or
`HttpError::with_table(error, table)` as an axum `IntoResponse` value. Axum is
absent from the default dependency graph.

The governing records are copied unchanged into `docs/requirements.md`.
The crate is MIT licensed. Run `cargo test` and `cargo test --features axum`
from this folder; the repository CI checks both builds.

`ErrorDocument` deserialization validates the sc-error/1 schema identifier,
code spelling, severity, fields and recursive causes. Positional arrays and
malformed documents are rejected; unknown fields remain forward compatible.
`validate_document(text)` exposes the same validation to language adapters.
It reads raw JSON number literals without changing global number behavior.

Each `details` or `cause` value may nest at most 128 object/array containers.
The field's root container counts as one; scalars add no depth. Nested cause
documents count their own containers within that same bound. Validation and
deserialization reject deeper input with an argument error before materializing
JSON values. The Python parser uses the same gate.

The crate enables only `serde_json` `raw_value`. Ordered fields and locally parsed
finite numbers preserve the wire document without enabling `preserve_order`,
`float_roundtrip` or `unbounded_depth` for consumers. Repeated detail keys remain
in insertion order. Document equality ignores object-key order and retains list
order; compare `to_json()` text when checking wire order.
