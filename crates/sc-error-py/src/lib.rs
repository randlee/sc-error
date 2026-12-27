#![doc = include_str!("../README.md")]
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

/// Registers `ScError` and `from_json` on a host crate's module.
///
/// # Errors
/// Returns the Python exception if adding the class or parser fails.
pub fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<ScError>()?;
    module.add_function(wrap_pyfunction!(from_json, module)?)
}
