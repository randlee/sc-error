# sc-error-py

Expose a Rust `sc_error::Error` to Python as a frozen `ScError` value. A host
crate uses this Rust library to register the class and parser on its `PyO3`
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
Python::attach(|py| -> PyResult<()> {
    let instance = Py::new(py, value)?;
    let code: String = instance.bind(py).getattr("code")?.extract()?;
    assert_eq!(code, ::sc_error::standard::ERR_ARGUMENT.wire());
    Ok(())
})?;
# Ok::<(), PyErr>(())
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

Use `into_py_return(result, py)` to convert a Rust result into either its Python
success value or an `ScError` value. `PyO3` converts `Ok(())` to an empty tuple,
not `None`; for a function with nothing to return, pass
`result.map(|()| py.None())` to `into_py_return`.

The `testing` feature registers `assert_sc_error` for wheel tests. Enable it
only for the wheel's own test build, never as a normal-dependency feature:
Cargo unifies features across a build and could otherwise include the helper
in a released wheel.

Run `cargo test --locked` here with an embeddable Python 3.11 or newer.
Set `PYO3_PYTHON` to select the interpreter.

The [requirements](docs/requirements.md) are copied from Phase M. Decision
Under D64 and D65 this crate inherits the sc-error workspace version and builds
against the matching sc-error crate in this workspace.

License MIT.
