# Changelog

## 0.2.4

- Added `sc-error-py::into_py_return` to convert Rust results to Python values or `ScError` values.
- Added the `testing` feature and its `assert_sc_error` helper for Python wheel tests.

## 0.2.3

- Fixed: `sc-error-http` no longer enables serde_json `preserve_order`, `float_roundtrip` or
  `unbounded_depth` in consumer builds. It reads ordered fields and finite numbers locally,
  retaining wire order, float values and the depth-128 validation boundary.
- Breaking exception approved by Rand: `ErrorDocument.details` is now `sc_error::Field` and
  `ErrorDocument.cause` is `Vec<sc_error::Field>`, replacing serde_json values. Match the
  `Field::Object` and `Field::List` variants to inspect or edit these fields. Repeated object
  keys are now retained in insertion order instead of keeping only the last value.
- With the optional `serde` feature, `Field` implements ordinary map/scalar serialization,
  shared by the core error and HTTP document adapters.

## 0.2.2

- New packages: `sc-error-cli`, `sc-error-http`, `sc-error-py`, and `@synaptic-canvas/sc-error` for TypeScript.
- New: the optional `serde` feature, off by default, implements `Serialize` for `Error`, with the keys and
  values of `to_json`. It also works with `#[serde(flatten)]`, in tagged enums and in other formats. TOML has no null,
  so an error with a null detail cannot be written as TOML.
- New: `Error::is` and `Error::class_is` compare the code and the class. `ERROR_SCHEMA` holds the schema of the document.
- The crates now require each other at exactly the same version. Update all `sc-error` crates that you use together.

## 0.2.1

- The crates now live in https://github.com/randlee/sc-error, with their history.
- Fixed: a row did not compile when a parameter had the name of a class and another parameter had that name with an
  underscore, such as `A(status: i32, status_: i32)` with a class `status`.
- Fixed: a row did not compile when a parameter had the name of a constant, such as a code, `ALL` or a constant in your module
  with a capital letter in its name.
- The package contains the catalog schema, `schema/catalog-1.json`.
- The guide tells apart `#[detail]`, the `details { }` clause and the `Detail` trait, and says that zero and empty text are written.

## 0.2.0

The first version with the generator. Published from sc-compose; its changes are in the
[sc-compose changelog](https://github.com/randlee/sc-compose/blob/develop/CHANGELOG.md), under 1.11.0.
