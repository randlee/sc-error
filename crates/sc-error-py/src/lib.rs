#![doc = include_str!("../README.md")]
use pyo3::prelude::*;
use sc_error::Field;

/// Frozen Python value: assignment raises `AttributeError`. [REQ-SEP-0002]
#[pyclass(frozen, name = "ScError", module = "sc_error")]
#[derive(Clone, Debug)]
pub struct ScError {
    #[pyo3(get)]
    pub code: String,
    #[pyo3(get, name = "class_")]
    pub class: String,
    #[pyo3(get)]
    pub severity: String,
    #[pyo3(get)]
    pub message: String,
    #[pyo3(get)]
    pub hints: Vec<String>,
    details_json: String,
    json: String,
}

#[pymethods]
impl ScError {
    /// `details` as a Python dict.
    #[getter]
    fn details<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        py.import("json")?
            .call_method1("loads", (self.details_json.as_str(),))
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
        let details = Field::Object(
            f.details
                .into_iter()
                .map(|(key, field)| (key.into(), field))
                .collect(),
        );
        Self {
            code: f.code.wire().to_owned(),
            class: f.class.name().to_owned(),
            severity: f.severity.as_str().to_owned(),
            message: f.message.into_owned(),
            hints: f.hints,
            details_json: details.to_json(),
            json: error.to_json(),
        }
    }
}

fn parse(text: &str) -> Option<ScError> {
    if sc_error_http::validate_document(text).is_err() {
        return None;
    }
    let fields: std::collections::BTreeMap<String, &serde_json::value::RawValue> =
        serde_json::from_str(text).ok()?;
    let string = |key: &str| serde_json::from_str::<String>(fields.get(key)?.get()).ok();
    Some(ScError {
        code: string("code")?,
        class: string("class")?,
        severity: string("severity")?,
        message: string("message")?,
        hints: serde_json::from_str(fields.get("hints")?.get()).ok()?,
        details_json: fields.get("details")?.get().to_owned(),
        json: text.to_owned(),
    })
}

/// Parses an sc-error/1 document. Bad input returns an `ScError` of
/// `sc_error::standard::ERR_ARGUMENT`; it never raises. [REQ-SEP-0003]
#[pyfunction]
#[must_use]
pub fn from_json(text: &str) -> ScError {
    parse(text).unwrap_or_else(|| {
        (&sc_error::Error::argument("text", "an sc-error/1 document", "invalid document")).into()
    })
}

/// Registers `ScError` and `from_json` on a host crate's module.
///
/// # Errors
/// Returns the Python exception if adding the class or parser fails.
pub fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<ScError>()?;
    module.add_function(wrap_pyfunction!(from_json, module)?)
}
