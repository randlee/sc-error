# Decision history of sc-error, 2026-12-18 to 2026-12-27

**History, not the current rules.** The current rules are in [ADR-0001](../adrs/0001-sc-error-design.md). Where the two
differ, ADR-0001 is right.

`sc-error` was designed and first published in sc-compose. This is the text of that project's ADR-0029 about the two
crates, moved here unchanged except for the links to the design documents. "This repository", "phase" and paths such as
`docs/plans/phase-aa/` mean sc-compose. The complete record as it was before the move is
[ADR-0029 at 82fbf01d](https://github.com/randlee/sc-compose/blob/82fbf01d/docs/adrs/0029-one-error-value-per-library.md).

Later decisions replace earlier ones: D10 (0.2.0) replaces parts of D1, D2 and D7, and D11 (the generator) replaces
parts of D1, D2 and D10. D3 to D6, D8, D12 and the missing items of D7 and D9 are about sc-compose itself and stay there.

## Acceptance

D1, D2 and D7 were accepted by Rand Lee on 2026-12-18 ("approve"), D9 on 2026-12-21, D10 on 2026-12-24 and D11 on
2026-12-25. The name was accepted on 2026-12-18: "sc-error approved".

Amended 2026-12-19 (arch-comp, Rand review; one line per change in `docs/plans/phase-aa/intent.md`, section
'Rand review 2026-12-19'): `sc-error` starts at version 0.1.0 and versions independently of the workspace (D1,
Publishing and Consequences); `error_codes!` checks placeholders at compile time (D1); five decisions of the
first draft's Appendix A are restored under D1.

Amended 2026-12-19 (arch-comp, wave 1 triage of comp-phase-aa.57, .59 and .61): `CATALOG` no longer repeats
each row's facts (D1, D7), and the macro checks at compile time that a row's class is declared in the same call (D1).

## Decisions

### D1. sc-error holds the infrastructure, written once

A new crate `sc-error`, pure, with no dependencies, generic (nothing in it
names sc-compose or ATM). It starts in this repo as `crates/sc-error`, is
published to crates.io, and moves to the sc-observability repository when
`log_error` (D6) is built there; the crate name and API do not change in the
move. It stays a separate crate so libraries and wheels never link logging.

The public API is below. It is the signature set of the sc-error prototype commits listed
under Status (compiled verbatim by a throwaway crate; the real crate matches).

```rust
// ---- row.rs
pub struct ClassRow { pub name: &'static str }
#[derive(Clone, Copy)] pub struct Class(&'static ClassRow);      // Eq/Hash by address; Debug/Display
impl Class {
    pub const fn new(row: &'static ClassRow) -> Self;
    pub const fn name(self) -> &'static str;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Severity { Error, Warning, Info }
impl Severity { pub const fn as_str(self) -> &'static str; }     // + Display
pub struct CodeRow {
    pub wire: &'static str, pub class: Class, pub severity: Severity,
    pub message: &'static str, pub hint: &'static str,
    pub params: &'static [&'static str],      // placeholder names, in constructor order
    pub shares_wire: bool,                    // declared variant of an earlier wire
}
#[derive(Clone, Copy)] pub struct Code(&'static CodeRow);        // Eq/Hash by address; Debug/Display
impl Code {
    pub const fn new(row: &'static CodeRow) -> Self;
    pub const fn wire(self) -> &'static str;
    pub const fn class(self) -> Class;
    pub const fn severity(self) -> Severity;
    pub const fn message(self) -> &'static str;
    pub const fn hint(self) -> &'static str;
    pub const fn params(self) -> &'static [&'static str];
    pub const fn shares_wire(self) -> bool;
}

// ---- error.rs
#[derive(Clone)] pub struct Error { /* private */ }
pub struct ErrorFields<'a> {                                      // Debug, Clone
    pub code: Option<Code>, pub class: Class, pub severity: Severity,
    pub message: &'a str, pub hint: String,
    pub sources: Vec<&'a (dyn StdError + 'static)>,
}
impl Error {
    pub fn new(code: Code, args: &[&dyn Display]) -> Self;
    pub fn from_code(code: Code, detail: impl Display) -> Self;
    pub fn uncoded(class: Class, message: impl Display) -> Self;
    pub fn with_source(self, source: impl Into<Box<dyn StdError + Send + Sync>>) -> Self;
    pub fn with_detail<T: Any + Send + Sync>(self, detail: T) -> Self;
    pub fn with_class(self, class: Class) -> Self;
    pub fn with_message(self, message: impl Display) -> Self;
    pub fn detail<T: Any>(&self) -> Option<&T>;
    pub fn code(&self) -> Option<Code>;
    pub fn class(&self) -> Class;
    pub fn severity(&self) -> Severity;
    pub fn message(&self) -> &str;
    pub fn hint(&self) -> String;
    pub fn fields(&self) -> ErrorFields<'_>;
}
// impl Display (message only), Debug, std::error::Error (source()), Clone, Send + Sync + 'static

// ---- fill.rs
pub fn fill(template: &str, args: &[&dyn Display]) -> String;

// ---- check.rs (table-test helpers for adapters)
pub fn uncovered_classes<T>(table: &[(Class, T)], classes: &[Class]) -> Vec<Class>;
pub fn duplicate_wires(lists: &[&[Code]]) -> Vec<&'static str>;

// ---- macros.rs
pub struct Catalog { pub crate_name: &'static str, pub version: &'static str,
    pub classes: &'static [Class], pub errors: &'static [CatalogEntry] }   // classes is CLASSES
pub struct CatalogEntry { pub code: Code, pub module: &'static str, pub description: &'static str }
// wire, class, severity, message, hint, placeholders (params) and shares_wire are read through the Code
// getters; the macro writes each of them once, into the CodeRow. There is no CatalogRow.
// macro sc_error::error_codes! { .. } (#[macro_export]); hidden sc_error::__private::{class_declared, ctor_matches, last, placeholders_match}
```

The first draft differed in five places, all settled by the prototype: `IntoArgs` is `&[&dyn Display]`; `hint()`
returns `String` because a hint may carry a placeholder; `CodeRow` gains
`params` and `shares_wire`; `message()` is `&str`; and `Error` holds a
type-keyed set of details, not one `Option<Box<dyn Any>>`. The `Error` layout
is private. Callers use the getters only.

Classes are declared by the library that owns them, like codes (revision
2026-12-18, before any implementation: a fixed generic class set cannot keep
the v1.9.0 contract, because the composer's classes map to distinct Python
exception types such as `ScResolveError` and `ScIncludeError`). The composer
declares seven: Resolve, Include, Validation, Render, Config, Extract and
Notice; beads, reports and ATM declare their own. `Notice` is a class because
v1.9.0 gives it its own outcome (exit 0, the base Python exception, the same
`--json` `class` value); a notice row is a `Warning` or `Info` row of that
class. Adapters key their exit and exception tables by `Class`, so v1.9.0 exit
status and exception types are kept exactly.

**Toolchain, requirement style and identity invariants.**

- `sc-error` inherits the workspace `rust-version` (`rust-version.workspace =
  true`), as every crate here does; it sets no toolchain floor of its own.
- Published manifests that depend on `sc-error` use a caret requirement
  (`sc-error = "0.1"`), not the `=` pin that sc-sha uses. `Class` and `Code`
  identity is by row address, so every consumer in a build must resolve to one
  copy of `sc-error`; an exact pin would let two compatible versions build two
  copies. A breaking change to `sc-error` is then a minor version of it (0.2) until it reaches 1.0, a major one after.
  The manifest writes `sc-error = { path = "crates/sc-error", version = "0.1" }` in the repository's existing style
  (path and version together, as for `sc-sha`); the crate's own manifest sets `version = "0.1.0"`, not `version.workspace`.
- No `Class` or `Code` crosses a `cdylib` or other dynamic boundary: adapters
  send wire strings (`Code::wire()`, `Class::name()`), never the values. The
  wheels are a single extension module with one copy of each crate.
- Adapters never iterate a hashed collection of `Class` or `Code` into output
  (hash order follows addresses and is not stable); output order is the
  declaration order of `ALL` and `CLASSES`.
- Publishing. The crate name `sc-error` is checked on crates.io before the
  first publish; the first publish and the crates.io trusted-publisher setup
  for this repository's workflow are done once, by the release owner, before
  the release that first lists it. `sc-error` versions independently of the
  workspace from the start, at 0.1.0 (Rand 2026-12-19: "I would start sc-error
  version at 0.1.0 and we will align w/ sc-observability when we move"): the
  1.10.0 bump leaves it unchanged and it is its own entry of the release set
  (first in `publish_order`). When it moves to the sc-observability repository
  its version is aligned with that repository's, this repository's manifests
  depend on the published caret requirement, the entry is removed from this
  repository's release manifests, and `sc-error` leaves the release set of
  sc-compose. The move is that repository's work (D6) and is its own change
  here. The repository's release checks (`release_artifacts.py
  verify-version-lockstep`, `verify-version`) require a release-set crate to
  inherit the workspace version unless its `[[crates]]` entry carries an
  explicit `version`, which is then checked against the crate's own
  `Cargo.toml` (Rand 2026-12-19, decision comp-phase-aa.55, option a); the
  `sc-error` entry carries `version = "0.1.0"`. w3_4 makes that change.
- Compile-time placeholder check. `error_codes!` rejects a row at compile time
  (E0080) when a `{identifier}` in its message or hint is not one of its declared
  params, or when a declared param appears in neither text. The scan is
  `fill`'s placeholder rule (`{`, `[A-Za-z_][A-Za-z0-9_]*`, `}`; `{{` and `}}`
  are literal braces; `{}` and text such as `{1,32}` are not placeholders), done by
  `sc_error::__private::placeholders_match`, a `const fn` the macro asserts once per
  row next to `ctor_matches`. It replaces a runtime `<missing:name>` marker as the
  way an undeclared name is found.
- Restored from the first draft's Appendix A (still binding):
  - (P1) `Error` is `{ code: Option<Code>, class, args: Vec<String>, message: String, source: Option<Arc<dyn Error + Send + Sync>>, details: Vec<Arc<dyn Any + Send + Sync>> }`; class is resolved at build, severity is the code's row severity (`Error` when uncoded), and `args` are kept only for `hint()`; the layout is private.
  - (P8) The macro emits bare `pub` items; a `pub` item in a private module that no consumer uses raises `dead_code`, so a test that includes generated items wraps the call in a `mod` (and a shared test helper is declared `pub mod`); the libraries expose `codes` as `pub`, which raises none.
  - (P15) `with_source` replaces the source, it does not append; several causes nest through `with_source(inner_error)`.
  - (P22) Workspace lints apply (`unsafe_code = forbid`, pedantic) and `sc-error` has `#![deny(missing_docs)]`; generated constructors carry `#[allow(clippy::needless_pass_by_value, reason = "generated; callers pass temporaries")]`.
  - (P29) `duplicate_wires` allows a repeated wire only when the later row has `shares_wire`, and reports a flagged row with no earlier row (an orphan).

### D2. Each library declares its errors once with `error_codes!`

Grammar (prototype `macros.rs`):

```text
error_codes! {
    classes { CLASS, CLASS, ... }       // 1+ idents, trailing comma ok
    NAME as ctor(param, ...) [shares WIRE] => CLASS, Severity, "message", "hint"
        [, description = "catalog text"];                  // 0+ rows, each ends with ';'
}
```

```rust
// src/codes.rs, the file holding only the call
sc_error::error_codes! {
    classes { GRAPH }
    BEADS_GRAPH_CYCLE as beads_graph_cycle(node, edge) => GRAPH, Error,
        "graph has a cycle through {node}", "remove the edge {edge}",
        description = "Raised when the pour graph contains a cycle.";
}
```

- `NAME` is the code identifier and its text is the wire string, unless the row
  has `shares WIRE`, which makes `WIRE` the wire string and marks the row a
  declared variant of an earlier row.
- `ctor` is written in the row and must be `NAME` lower-cased, prefix kept
  (`ERR_CONFIG_PARSE as err_config_parse(..)`). `macro_rules!` cannot change
  identifier case and no proc-macro is allowed, so a const assertion makes a
  mismatch a compile error (E0080): the name is derived data, checked not
  generated.
- `param` names are the placeholders and fix the constructor's parameter
  order. Each is `impl Display`, so a wrong argument count is a compile error.
- `CLASS` must be declared in the same call's `classes` block; a class from
  another crate is reached with `with_class` on a constructor result. A const
  assertion per row checks the class name against `CLASSES` (E0080). The check is
  by name: a foreign `Class` with the same name as a declared one passes.
- `Severity` is `Error`, `Warning` or `Info`; `hint` may be `""`.
- `description` is an optional keyed clause, catalog-only, `""` when absent. It
  is not in `CodeRow` and costs nothing at run time. It is keyed so that
  `since` and `deprecated` can follow later without touching old rows (D7).
- The output is bare items at the call site, no wrapper module: a `Class`
  const per class, a `Code` const per row, `ALL`, `CLASSES`, `CATALOG`, and one
  constructor per row. A library calls the macro from `src/codes.rs` and gets
  `crate::codes::X`, `crate::codes::ALL` (never glob-exported). Each class and
  code owns a hidden `static` row inside its const, so identity is one
  address (consts referencing statics).
- `CATALOG` and the `description` clause are part of the crate in wave 1,
  not a later addition; only serialization, files and schema are later (D7).
- The worked expansion is the behavioural twin in `crates/sc-error/tests/hand_expansion.rs`;
  the crate-level rustdoc carries the macro and identity explanation (no `DESIGN.md` ships).

### D7. Error catalog for documentation

Agreed with doc-lead@docli, 2026-12-18. docli will read these catalogs and
merge overlays in its Phase F (new docli work; today docli reads
`error_codes` only inside a CLI model). docli maps `code` to `code`,
`message` to `meaning` with `description` as the long-form body, and
`exit_status` to `exit_code`; the catalog keeps its own field names.

- **Source.** `error_codes!` emits a `CATALOG` constant per crate (`Catalog`,
  D1). It writes no files during compilation and has no serde: the consumer
  serializes. `crate_name` and `version` come from `env!("CARGO_PKG_*")` at
  the call site and `module` from `module_path!()`. `CATALOG.errors` holds one
  `CatalogEntry { code: Code, module, description }` per row; the consumer reads
  wire (`code.wire()`), class, severity, message, hint, placeholders (`params()`)
  and `shares_wire` through the `Code` getters, so no fact is written twice.
  `CATALOG.classes` is `CLASSES`. A row with `shares WIRE` appears with the same
  wire and `shares_wire() == true`; the consumer groups on it (one base row per
  code).
- **Base fields** (per crate): `schema: "sc-error/catalog/1"`, crate,
  version, classes `[{name, description}]`, and errors `[{code, crate,
  module, class, severity, message, placeholders: [{name, type?,
  description?}], hint, description (markdown), since, deprecated?}]`.
  Built in phase aa: everything `CatalogEntry` and the `Code` getters hold (class names only,
  placeholder names only, `description`). `since`, `deprecated`, class
  descriptions and placeholder types and descriptions are not built; each is
  an additive optional key later and stays at `/1` (D2).
- **Overlay fields** (per adapter, keyed by code): `exit_status` (CLI) and `python_exception`
  (wheels). Links back to commands, routes or tools (`raised_by`) are not built in phase aa; each
  is an additive key later and stays at `/1`.
- **Schema.** `schemas/catalog-1.json` ships with `sc-error` and is the
  contract docli validates against: `severity` is a closed enum
  (`error`, `warning`, `info`) and required fields are marked explicitly. A
  fixture catalog and overlay in `sc-error`'s tests double as docli's golden
  input. Adding an
  optional field stays at `/1`; removing or renaming a field, or changing a
  type, is `/2`. docli reads the current and previous major version and keeps
  unknown keys.

### D9. Standard codes, one error document, no uncoded errors (amendment, Rand 2026-12-21)

This amendment applies ADR-HEX-0003 (randlee/hexide#21). Where it conflicts with D3 or D8, it supersedes them.

1. `sc-error` defines generic standard codes with helpers. None of them names anything from sc-compose:
   - internal: `Error::internal`, for a panic caught at an adapter boundary;
   - argument: `Error::argument(name, expected, given)`;
   - I/O: `Error::io(path, source)`, which always carries the path in details. There is no bare `From<std::io::Error>`, so an I/O error always says which path failed.
   - usage: `Error::usage`.
   Each standard code has default text in its catalog row, used when the caller gives none, and also accepts custom message text and details from the caller. The code classifies the failure; the text describes this occurrence. A library therefore does not add a code just to get different wording: a library code that differs from a standard code only in its text is deleted in favour of the standard one.
2. `Error::uncoded` is removed. Every error carries a code.
3. `sc-error` owns the one serialised form of an error, `Error::to_json`, and stays free of dependencies. The CLI `--json` error, the Python value and any HTTP body emit that same document for the same failure. No adapter formats, rewords or reclassifies an error.
4b. `sc-error` is the reference implementation of this pattern for every product that adopts it. It ships:
   - a versioned JSON schema for the error document, so any language reads and writes the same data and libraries interoperate;
   - documentation and an example showing the path from library to CLI, to Python and to HTTP;
   - a conformance test that other adapters reuse.

### D10. sc-error 0.2 (amendment, 2026-12-24)

Reviewed by the reporting team of #1303 to #1310; version and dependencies decided by Rand. Where it conflicts with
D1, D2 or D7, it supersedes them. The signatures, grammar and examples are in
[the phase-ad design](../design/0.2.0.md).

1. **Version.** `sc-error` 0.2.0. It is not 1.0. Within 0.2.x releases only add; a later 0.3 may break, and the changelog
   names each change.
2. **No allocation (D1).** The message is built when it is read. An error with up to two typed parameters and nothing
   attached does not allocate, and `Error` is at most 64 bytes on 64-bit targets. `message()` returns a `Cow`.
3. **Typed parameters (D2).** A parameter may name `i32`, `i64`, `u32`, `u64`, `usize`, `f64`, `bool`, `str` or `ulid` without
   quotes. Its value also appears under its name in `details`. Quoted labels stay documentation only.
4. **Identity (D1).** Codes are equal when their wire text is equal, and classes when their name is equal. The address
   no longer decides. `Code::same_row` tells a `shares` row from its base; `conflicting_classes` reports one class name
   with different meanings.
5. **Wire text (D2, D7).** A `wire "TEXT"` clause sets it. It may have segments joined by `.`, and each starts with a
   letter.
6. **Groups (D2).** `error_group!` declares an enum over codes of any crates, for exhaustive matching.
7. **Rows (D1).** Row structs and the constructors that take them are no longer public API; `error_codes!` is the way to declare
   a row.
8. **Minimum Rust version.** 1.94.1, the version atm-core builds with. See ADR-0027 D7.
9. **Tests.** `allocation-counter` is approved as a development dependency, because this workspace forbids `unsafe`.

### D11. A generator, and compile errors instead of panics (amendment, 2026-12-25)

Rand, 2026-12-25: "hexide designs are written panic free when possible. we should aim for compile errors, not panics. I thought
we would build macro generator for this critical function (sc-error)." Where it conflicts with D1, D2 or D10, it supersedes
them. The syntax, rules and measurements are in [the phase-ae design](../design/0.2.0-generator.md).

1. **Generator.** `error_codes!` is a procedural macro in a new crate, `sc-error-macros`, which depends on nothing outside
   the Rust toolchain. `sc-error` depends on it and on nothing else. Users depend on `sc-error` only. The two are
   released together.
   Cargo may pair a newer generator of the same 0.x line with an older `sc-error`. So a generator release must work with
   every published `sc-error` of that line. If it needs a new `__private` item, both crates move to the next 0.x version.
2. **One declaration (D2).** A row is `NAME(params) => ...`. The constructor name is generated, so `as ctor` is gone.
3. **Enum.** `enum Name;` in the declaration generates an enum with one variant per row and the row's parameters as fields. It
   is `Copy` and cannot allocate. `?` converts it to `Error`, and `Name::of(&error)` reads it back.
4. **No allocation (D10.2).** `#[no_alloc]` on the enum makes a row whose `Error` would allocate a compile error.
5. **No deliberate panic.** The debug check that a message does not repeat its source is removed. A rule that can be checked at
   compile time is a compile error at the wrong token.
6. **No missing values.** `Error::new` is no longer public API, because it accepts values that do not match the row.
   `Error::from_code(code, message)` takes the complete message instead of one value, and leaves out a hint that needs
   values.
7. **Hints can be empty (2026-12-25).** A document's `hints` is `[]` when the row has no hint, or when a code chosen at run time
   has a hint that needs values. An empty text is never written, whatever its source; D9 item 2a still
   requires a hint on every sc-compose row. Every way to build an error has a sample document that is
   checked against the published schema.
8. **Values for programs only (2026-12-25).** `#[detail]` before a typed parameter stores the value and gives it to the details
   and to `Name::of`. The message and the hint must not show it. Every other parameter must be in the message or the hint.
   The catalog lists it with the other parameters.
   See [the phase-af design](../design/0.2.0-trial-fixes.md).
