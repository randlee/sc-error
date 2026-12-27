# sc-error-py

Expose a Rust `sc_error::Error` to Python as a frozen `ScError` value. A host
crate uses this Rust library to register the class and parser on its PyO3
module. The host owns the Python extension and its packaging.

```rust
# // REQ-SEP-0001, REQ-RUN-0394
use pyo3::prelude::*;
use sc_error_py::ScError;

#[pymodule]
fn sc_error(module: &Bound<'_, PyModule>) -> PyResult<()> {
    sc_error_py::register(module)
}

let error = ::sc_error::Error::argument("count", "an integer", "abc");
let value = ScError::from(&error);
assert_eq!(value.code, ::sc_error::standard::ERR_ARGUMENT.wire());
```

In Python, check the code returned by the host. Invalid document text returns
an argument error as a value.

```python
from sc_error import ScError, from_json

error = from_json("not json")
assert isinstance(error, ScError)
assert error.class_ == "ARGUMENT"
assert error.details["argument"]["name"] == "text"
```

The fields are `code`, `class_`, `severity`, `message`, `details`, and `hints`.
The JSON key for `class_` is `class`. Each read of `details` or `hints` returns a
fresh container. `to_json()` preserves the complete source document, including
causes. Assigning attributes raises `AttributeError`.

Run `cargo test --locked` here with an embeddable Python 3.11 or newer.
Set `PYO3_PYTHON` to select the interpreter.

The [requirements](docs/requirements.md) are copied from Phase M. Decision
D60 places this standalone workspace in sc-error, uses the sc-error release
version (0.2.1), and runs its tests in the repository's CI workflow.

License MIT.
