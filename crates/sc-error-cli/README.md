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

Use `report` for failures before an operation is selected. When an operation
has begun, the application owns its result channel; under `--json`, an
operation failure belongs in that operation's stdout response envelope.

The `docs/requirements.md` file contains this module's binding requirements.
