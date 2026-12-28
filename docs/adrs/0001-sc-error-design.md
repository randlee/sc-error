# ADR-0001: sc-error design rules

## Status

Accepted, 2026-12-27, by Rand Lee. Applies from 0.2.1. Updated for 0.2.2 on the same day: the `serde` feature, the
adapter packages in section 7.

The rules were first decided in sc-compose, while the crates lived there. The full
[decision history](../history/adr-0029-decisions.md) (that project's ADR-0029 D1, D2, D7 and D9 to D11) and the design
documents moved here on 2026-12-27. This record replaces them where they differ:

- [0.2.0 design](../design/0.2.0.md)
- [Generator](../design/0.2.0-generator.md)
- [Fixes from the trial](../design/0.2.0-trial-fixes.md)

From then on, sc-compose's ADR-0029 says only how sc-compose uses the crates.

## Decision

### 1. Scope

- `sc-error` holds one error value for every library. It names no product, and its default build depends only on
  `sc-error-macros`.
- `sc-error-macros` depends on nothing outside the Rust toolchain. Users do not depend on it directly.
- `sc-error` has no logging. It writes its one JSON document itself, without serde.
- The optional `serde` feature, off by default, implements `Serialize` for `Error` as a plain map with the keys, order
  and values of `to_json`. The values are equal, not the bytes: a serializer may spell a number or an escape
  differently, and only `to_json` gives the exact text. A format without null, such as TOML, refuses a null detail.
  There is no `Deserialize`, because a code refers to a row in the program; `ErrorDocument` in `sc-error-http` is the
  form for reading. `Error` has no `PartialEq`: compare with `is` and `class_is`.
- The crates forbid `unsafe` code. The allocation tests use `allocation-counter`, a development dependency only.
- `fill` defines how a template is filled. The generated enum follows the same rules in its own code, and a test
  compares the two.
- A feature only adds. It never changes the size, layout or behaviour of `Error`.

### 2. Versions

- All crates and the npm package have the same version and are released together from this repository.
  `release/publish-artifacts.toml` lists them all.
- Within 0.2.x a release only adds: code that compiles against 0.2.0 keeps compiling, apart from the minimum Rust
  version. It does not change the text of a standard code, the meaning of a JSON key, the rule that codes are equal
  when their text is equal, or the rules in section 4. A later 0.3 may break, and the changelog names each change.
  One exception, allowed by Rand on 2026-12-28: 0.2.3 changes `ErrorDocument.details` and `ErrorDocument.cause` in `sc-error-http` from `serde_json::Value` to `sc_error::Field`. The old types needed serde_json features that changed the behaviour of every other serde_json user in a consumer's build.
- From 0.2.2 the crates require each other at exactly their own version (`=0.2.2`), so cargo never mixes versions.
  Rand, 2026-12-27: "sc-error and sc-error-macro and all the other sc-error-* should be version pinned.  they always
  release together". The pins are in `[workspace.dependencies]` and change with the version.
- `sc-error` 0.2.0 and 0.2.1 were published without the pin, so cargo may still pair them with a newer generator. So
  every generator of the 0.2 line works with both. If it needs a new `__private` item, all crates move to 0.3. CI does
  not check this pairing; generator 0.2.1 with `sc-error` 0.2.0 was tried by hand and works, and the generator did not
  change in 0.2.2.
- Users write a caret requirement, such as `sc-error = "0.2"`, not an exact pin: two copies in one build are two
  `Error` types.
- The minimum Rust version is 1.94.1. It is never newer than the oldest version that a known user builds with. A
  change to it is named in the changelog.

### 3. Declaring errors

- A library declares its classes and codes once, with `error_codes!`. A row holds the code, its parameters, class,
  severity, message and hint. Constructors, the optional enum and the catalog come from that row.
- `error_codes!` is the only public way to declare a row. The row types and the constructor that takes raw values are
  not public API. The `conformance` feature has one row written by hand, `ERR_CONFORMANCE`, which is in no catalog.
- A row uses a class of its own declaration.
- The code text is the name of the row, the text of its `wire` clause, or with `shares` the text of the earlier row it
  names. It is upper-case segments joined by dots.
- A mistake that can be found at compile time is a compile error at the wrong token. Nothing panics on purpose. Known
  gap: a key that is given twice in `details { }` compiles, and the first value is kept.
- A parameter may name a type: `i32`, `i64`, `u32`, `u64`, `usize`, `f64`, `bool`, `str` or `ulid`. Its value then
  also appears in the details under its name. A quoted label is documentation only.
- Every parameter is in the message or the hint, or is marked `#[detail]`; never both.
- The names a user gives to classes, codes and parameters must not make the generated code fail. Known gaps, all
  compile errors that another parameter name avoids: a parameter named `self`, `super`, `crate` or `_`; `Self` when an
  enum is generated; and a name without a capital letter that is also a constant, static, unit struct or tuple struct in
  scope.
- The macro never adds `Eq` or `Hash` to a generated enum with values. Users derive them, so adding them would break
  users. The `kind` enum and the enums of `error_group!` have both.
- `error_group!` declares an enum over codes of any crates. With `covers`, a code that is missing from the enum is a
  compile error.
- Codes are equal when their text is equal, and classes when their name is equal. A code text is declared once among
  the crates that reach one consumer; only a `shares` row repeats it, and `Code::same_row` tells the two apart.
- An application checks its libraries in a test with `duplicate_wires`, `conflicting_classes`, `uncovered_classes` and
  `empty_hints`.

### 4. No forced allocation

- `Error` is at most 64 bytes on 64-bit targets.
- Creating, cloning and dropping an error with up to two typed values and nothing attached never allocates.
- The message is built when it is read, and `message()` returns a `Cow`.
- A generated enum never allocates. `#[no_alloc]` refuses a row whose `Error` would allocate.

### 5. The error document

- `Error::to_json` is the one serialized form, described by `crates/sc-error/schema/error-1.json`. The constant
  `ERROR_SCHEMA` holds that file, and no other crate exports it. An adapter does not reword or reclassify the document.
- Every error has a code. The standard codes `ERR_INTERNAL`, `ERR_ARGUMENT`, `ERR_IO` and `ERR_USAGE` cover general
  failures.
- `Error::io(path, source)` is the way to report an I/O error: it records the path and the source. There is no
  conversion from `std::io::Error` alone. `standard::err_io` and `Error::from_code` add no path.
- `Error::from_code` takes the complete message, for a code chosen at run time. It leaves out a hint that needs
  values.
- The severity is the row's. `with_class` overrides the class of one error, and `with_source` replaces an earlier
  source.
- `hints` is empty when there is no hint. An empty hint is never written.
- Attaching a detail with a key that is already there replaces it. A `Field::Object` built by hand is written as
  given, so its keys must be different; the crate does not check them.
- Rust values never cross a dynamic library, language or process boundary. The code text and the document do.
- The `conformance` feature supplies `full_failure`, an error that fills every field, for the tests of adapters.
- Every constructor and `with_` method has a sample document that is checked against the schema. The list of cases is
  kept by hand.
- `sc-error` is the reference for every product that adopts this pattern. It ships the schema, documentation with an
  example of the path from library to CLI, to Python and to HTTP, and a conformance test that other adapters reuse.
  Known gap: the README of each adapter (section 7) has an example of its own step, but no example shows the whole
  path. There is no reusable test, and the adapters here do not use `full_failure` in theirs.

### 6. The catalog

- `CATALOG` lists the declared rows for documentation tools. The crate writes no file itself;
  `crates/sc-error/schema/catalog-1.json` describes the file that a tool writes from it. The sample files in
  `crates/sc-error/tests/fixtures` can be used as test input.
- An adapter can add an overlay file with its own value for each code, such as an exit status. The same schema
  describes it, as `sc-error/overlay/1`.
- An optional new field stays at `/1`. Removing or renaming a field, or changing a type, is `/2`.

### 7. The adapters

Each adapter has its own requirements in its `docs/requirements.md`. Each is optional, and `sc-error` depends on none.

| Package | What it adds |
|---|---|
| `sc-error-cli` | a table from class to exit code, and the error on stderr as text or as the document |
| `sc-error-http` | a table from class to HTTP status, the response with the document as its body, and `ErrorDocument`, which reads and validates a document; `axum` is an optional feature |
| `sc-error-py` | `ScError`, a read-only Python value, and `from_json`; a host crate registers them in its own module |
| `@synaptic-canvas/sc-error` | the `ScError` type and the `isScError` check for TypeScript, both generated from the schema |

- An application may supply its own table. The defaults cover the standard classes.
- The Rust side has one validator of the document, in `sc-error-http`. `sc-error-py` uses it.
- `details` and `cause` of a document that is read may each nest at most 128 objects and lists, the outer one included.
  `validate_document`, `ErrorDocument` and `from_json` in `sc-error-py` refuse a deeper document with the same reason.
  `sc-error` does not check the depth when it writes.

## Consequences

- A change to the crates is made and reviewed here. sc-compose is an ordinary user of the published version.
