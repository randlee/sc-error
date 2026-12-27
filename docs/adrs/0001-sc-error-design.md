# ADR-0001: sc-error design rules

## Status

Accepted, 2026-12-27, by Rand Lee. Applies from 0.2.1.

These rules were first decided in sc-compose, in
[ADR-0029](https://github.com/randlee/sc-compose/blob/develop/docs/adrs/0029-one-error-value-per-library.md)
(D1, D2, D7 and D9 to D11), while the crates lived there. This record replaces that text for
the two crates. ADR-0029 keeps the history and says how sc-compose uses them.

## Decision

### 1. Scope

- `sc-error` holds one error value for every library. It names no product and depends only on `sc-error-macros`.
- `sc-error-macros` depends on nothing outside the Rust toolchain. Users depend on `sc-error` only.
- `sc-error` has no logging and no serde feature. It writes its one JSON document itself.

### 2. Versions

- Both crates have the same version and are released together from this repository.
- Within 0.2.x a release only adds. A later 0.3 may break, and the changelog names each change.
- Cargo may pair a newer generator with an older `sc-error` of the same 0.x line. So a generator release works with every
  published `sc-error` of its line. If it needs a new `__private` item, both crates move to the next 0.x version.
- Users write a caret requirement, such as `sc-error = "0.2"`, not an exact pin: two copies in one build are two `Error` types.
- The minimum Rust version is 1.94.1. A change to it is named in the changelog.

### 3. Declaring errors

- A library declares its classes and codes once, with `error_codes!`. A row holds the code, its parameters, class,
  severity, message and hint. Constructors, the optional enum and the catalog come from that row.
- The code text is the name of the row, or the text of its `wire` clause: upper-case segments joined by dots.
- A mistake that can be found at compile time is a compile error at the wrong token. Nothing panics on purpose.
- Every parameter is in the message or the hint, or is marked `#[detail]`; never both.
- The names a user gives to classes, codes and parameters never make the generated code fail.
- The macro never adds `Eq` or `Hash` to a generated enum. Users derive them, so adding them would break users.
- Codes are equal when their text is equal, and classes when their name is equal.

### 4. No forced allocation

- `Error` is at most 64 bytes on 64-bit targets.
- Creating, cloning and dropping an error with up to two typed values and nothing attached never allocates.
- A generated enum never allocates. `#[no_alloc]` refuses a row whose `Error` would allocate.

### 5. The error document

- `Error::to_json` is the one serialized form, described by `crates/sc-error/schema/error-1.json`. An adapter does not reword or
  reclassify it.
- Every error has a code. The standard codes `ERR_INTERNAL`, `ERR_ARGUMENT`, `ERR_IO` and `ERR_USAGE` cover general failures.
- `hints` is empty when there is no hint. An empty text is never written.
- Attaching a detail with a key that is already there replaces it. A `Field::Object` built by hand is written as given,
  so its keys must be different; the crate does not check them.
- Every way to build an error has a sample document that is checked against the schema.

### 6. The catalog

- `CATALOG` lists the declared rows for documentation tools. `crates/sc-error/schema/catalog-1.json` describes the file
  that a tool writes from it. The sample files in `crates/sc-error/tests/fixtures` can be used as test input.
- An optional new field stays at `/1`. Removing or renaming a field, or changing a type, is `/2`.

## Consequences

- A change to the crates is made and reviewed here. sc-compose is an ordinary user of the published version.
