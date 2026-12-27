#![doc = include_str!("../README.md")]
use pyo3::prelude::*;
use sc_error::Field;
use serde_json::Value;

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

// The sc-error/1 schema permits two kinds of causes: nested documents
// and foreign errors, distinguished by the presence of the schema key.
fn valid_cause(cause: &Value) -> bool {
    if cause.get("schema").is_some() {
        return valid_document(cause);
    }
    cause["message"].is_string()
        && cause.get("kind").is_none_or(Value::is_string)
        && cause
            .get("os_error")
            .is_none_or(|n| n.is_null() || n.as_f64().is_some_and(|number| number.fract() == 0.0))
}

fn valid_code(code: &str) -> bool {
    code.split('.').all(|part| {
        let mut bytes = part.bytes();
        bytes.next().is_some_and(|first| first.is_ascii_uppercase())
            && bytes.all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
    })
}

fn valid_document(doc: &Value) -> bool {
    doc["schema"] == "sc-error/1"
        && doc["code"].as_str().is_some_and(valid_code)
        && doc["class"].is_string()
        && matches!(doc["severity"].as_str(), Some("error" | "warning" | "info"))
        && doc["message"].is_string()
        && doc["details"].is_object()
        && doc["hints"]
            .as_array()
            .is_some_and(|items| items.iter().all(Value::is_string))
        && doc["cause"]
            .as_array()
            .is_some_and(|items| items.iter().all(valid_cause))
}

fn parse(text: &str) -> Option<ScError> {
    let doc: Value = serde_json::from_str(text).ok()?;
    if !valid_document(&doc) {
        return None;
    }
    Some(ScError {
        code: doc["code"].as_str()?.to_owned(),
        class: doc["class"].as_str()?.to_owned(),
        severity: doc["severity"].as_str()?.to_owned(),
        message: doc["message"].as_str()?.to_owned(),
        hints: doc["hints"]
            .as_array()?
            .iter()
            .map(|h| h.as_str().map(str::to_owned))
            .collect::<Option<_>>()?,
        details_json: doc["details"].to_string(),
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
