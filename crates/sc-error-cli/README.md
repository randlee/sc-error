# sc-error-cli

`sc-error-cli` maps an [`sc_error::Error`](https://docs.rs/sc-error) class to a
process exit code and writes an error to stderr as text or as its sc-error/1
JSON document. The crate has no dependency on an argument parser or on
sc-runtime.

```rust
use sc_error::Error;
use sc_error_cli::{DEFAULT_EXIT, exit_code, write_text};

let error = Error::argument("size", "a number", "big");
let code = exit_code(&error, DEFAULT_EXIT);
let mut output = Vec::new();
write_text(&mut output, &error).expect("writing to Vec cannot fail");
assert_eq!(code, 2);
assert!(output.starts_with(b"argument `size`"));
```

For failures before an operation is selected, use `report` to write to stderr
and get a `u8`. In a `main` returning `std::process::ExitCode`, return
`report_exit(&error, json, DEFAULT_EXIT)` directly. Both helpers write the
same text or newline-terminated JSON to stderr.

Once an operation starts, the application owns its result channel. Under
`--json`, report an operation failure in its stdout response envelope.

The `docs/requirements.md` file contains this module's binding requirements.
