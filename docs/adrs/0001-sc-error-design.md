# ADR-0001: sc-error design rules

## Status

Accepted, 2026-12-27, by Rand Lee. Applies from 0.2.1.

The rules were first decided in sc-compose, while the crates lived there. The full
[decision history](../history/adr-0029-decisions.md) (that project's ADR-0029 D1, D2, D7 and D9 to D11) and the design
documents moved here on 2026-12-27. This record replaces them where they differ:

- [0.2.0 design](../design/0.2.0.md)
- [Generator](../design/0.2.0-generator.md)
- [Fixes from the trial](../design/0.2.0-trial-fixes.md)

From then on, sc-compose's ADR-0029 says only how sc-compose uses the crates.

## Decision

### 1. Scope

- `sc-error` holds one error value for every library. It names no product and depends only on `sc-error-macros`.
- `sc-error-macros` depends on nothing outside the Rust toolchain. Users depend on `sc-error` only.
- `sc-error` has no logging and no serde feature. It writes its one JSON document itself.
- Both crates forbid `unsafe` code. The allocation tests use `allocation-counter`, a development dependency only.
- `fill` defines how a template is filled. The generated enum follows the same rules in its own code, and a test
  compares the two.
- A feature only adds. It never changes the size, layout or behaviour of `Error`.

### 2. Versions

- Both crates have the same version and are released together from this repository.
- Within 0.2.x a release only adds: code that compiles against 0.2.0 keeps compiling, apart from the minimum Rust
  version. It does not change the text of a standard code, the meaning of a JSON key, the rule that codes are equal
  when their text is equal, or the rules in section 4. A later 0.3 may break, and the changelog names each change.
- Cargo may pair a newer generator with an older `sc-error` of the same 0.x line. So a generator release works with
  every published `sc-error` of its line. If it needs a new `__private` item, both crates move to the next 0.x
  version. CI does not check this pairing; generator 0.2.1 with `sc-error` 0.2.0 was
  tried by hand and works.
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

- `Error::to_json` is the one serialized form, described by `crates/sc-error/schema/error-1.json`. An adapter does not
  reword or reclassify it.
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
  Known gap: there is no such example yet. The guide describes the C and Python boundaries in words, and for the
  conformance test the crate supplies `full_failure`, with which an adapter writes its own comparison.

### 6. The catalog

- `CATALOG` lists the declared rows for documentation tools. The crate writes no file itself;
  `crates/sc-error/schema/catalog-1.json` describes the file that a tool writes from it. The sample files in
  `crates/sc-error/tests/fixtures` can be used as test input.
- An adapter can add an overlay file with its own value for each code, such as an exit status. The same schema
  describes it, as `sc-error/overlay/1`.
- An optional new field stays at `/1`. Removing or renaming a field, or changing a type, is `/2`.

## Consequences

- A change to the crates is made and reviewed here. sc-compose is an ordinary user of the published version.
