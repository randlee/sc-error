#![doc = include_str!("../README.md")]
use pyo3::IntoPyObjectExt;
#[cfg(feature = "testing")]
use pyo3::exceptions::PyAssertionError;
use pyo3::prelude::*;

/// Frozen Python value: assignment raises `AttributeError`. [REQ-SEP-0002]
#[pyclass(frozen, name = "ScError", module = "sc_error")]
#[derive(Clone, Debug)]
pub struct ScError {
    #[pyo3(get)]
    code: String,
    #[pyo3(get, name = "class_")]
    class: String,
    #[pyo3(get)]
    severity: String,
    #[pyo3(get)]
    message: String,
    #[pyo3(get)]
    hints: Vec<String>,
    json: String,
}

#[pymethods]
impl ScError {
    /// `details` as a Python dict.
    #[getter]
    fn details<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        py.import("json")?
            .call_method1("loads", (self.json.as_str(),))?
            .get_item("details")
    }
    /// Equals `sc_error::Error::to_json` of the source error.
    fn to_json(&self) -> String {
        self.json.clone()
    }
    fn __repr__(&self) -> String {
        format!("ScError(code={:?}, message={:?})", self.code, self.message)
    }
}

impl From<&sc_error::Error> for ScError {
    fn from(error: &sc_error::Error) -> Self {
        let f = error.fields();
        Self {
            code: f.code.wire().to_owned(),
            class: f.class.name().to_owned(),
            severity: f.severity.as_str().to_owned(),
            message: f.message.into_owned(),
            hints: f.hints,
            json: error.to_json(),
        }
    }
}

fn parse(text: &str) -> Result<ScError, sc_error::Error> {
    let document: sc_error_http::ErrorDocument = serde_json::from_str(text).map_err(|source| {
        sc_error::Error::argument("text", "an sc-error/1 document", &source).with_source(source)
    })?;
    Ok(ScError {
        code: document.code,
        class: document.class,
        severity: document.severity,
        message: document.message,
        hints: document.hints,
        // Preserve the original spelling, including integers larger than u64.
        json: text.to_owned(),
    })
}

/// Parses an sc-error/1 document. Bad input returns an `ScError` of
/// `sc_error::standard::ERR_ARGUMENT`; it never raises. [REQ-SEP-0003]
#[pyfunction]
#[must_use]
pub fn from_json(text: &str) -> ScError {
    parse(text).unwrap_or_else(|error| ScError::from(&error))
}

mod sealed {
    pub trait Sealed {}
    impl<T, E> Sealed for Result<T, E> where E: Into<sc_error::Error> {}
}

/// Convert a Rust result into either its Python value or an `ScError` value.
///
/// The blanket implementation accepts owned values implementing
/// `for<'py> IntoPyObject<'py>` and errors convertible to `sc_error::Error`.
/// Python exceptions are returned only if constructing the object fails.
///
/// External types cannot implement this sealed trait:
///
/// ```compile_fail
/// use pyo3::prelude::*;
/// use sc_error_py::IntoPyReturn;
/// struct External;
/// impl IntoPyReturn for External {
///     fn into_py_return(self, _: Python<'_>) -> PyResult<Py<PyAny>> {
///         unreachable!()
///     }
/// }
/// ```
///
/// # Errors
/// Returns the Python exception if conversion or object construction fails.
pub trait IntoPyReturn: sealed::Sealed {
    /// Construct the Python result value.
    ///
    /// # Errors
    /// Returns the Python exception if object construction fails.
    fn into_py_return(self, py: Python<'_>) -> PyResult<Py<PyAny>>;
}

impl<T, E> IntoPyReturn for Result<T, E>
where
    T: for<'py> IntoPyObject<'py>,
    E: Into<sc_error::Error>,
{
    fn into_py_return(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        match self {
            Ok(value) => value.into_py_any(py),
            Err(error) => Py::new(py, ScError::from(&error.into())).map(Py::into_any),
        }
    }
}

/// Assert the value is an `ScError` with the expected code and class.
///
/// # Errors
/// Raises `AssertionError` for a mismatch.
#[cfg(feature = "testing")]
#[pyfunction]
pub fn assert_sc_error(obj: &Bound<'_, PyAny>, code: &str, class_: &str) -> PyResult<()> {
    let Ok(value) = obj.cast::<ScError>() else {
        let name = obj.get_type().name()?;
        let repr = match obj.repr() {
            Ok(repr) => repr.to_string(),
            Err(error) => format!("<repr failed: {error}>"),
        };
        return Err(PyAssertionError::new_err(format!(
            "type: expected sc_error.ScError, actual {name} ({repr})"
        )));
    };
    let value = value.borrow();
    let mut failures = Vec::new();
    if value.code != code {
        failures.push(format!("code: expected {code:?}, actual {:?}", value.code));
    }
    if value.class != class_ {
        failures.push(format!(
            "class_: expected {class_:?}, actual {:?}",
            value.class
        ));
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(PyAssertionError::new_err(failures.join("; ")))
    }
}

/// Registers `ScError` and `from_json` on a host crate's module.
///
/// # Errors
/// Returns the Python exception if adding the class or parser fails.
pub fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<ScError>()?;
    module.add_function(wrap_pyfunction!(from_json, module)?)?;
    #[cfg(feature = "testing")]
    module.add_function(wrap_pyfunction!(assert_sc_error, module)?)?;
    Ok(())
}
