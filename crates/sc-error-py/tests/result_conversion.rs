//! Contract tests for REQ-SEP-0005.
use pyo3::{exceptions::PyValueError, prelude::*};
use sc_error_py::{ScError, into_py_return};

#[test]
fn success_converts_the_owned_value() {
    Python::attach(|py| {
        let result: Result<String, sc_error::Error> = Ok("hello".to_owned());
        let object = into_py_return(result, py).unwrap();
        assert_eq!(object.bind(py).extract::<String>().unwrap(), "hello");
    });
}

#[test]
fn library_failure_returns_a_python_error_value() {
    Python::attach(|py| {
        let error =
            sc_error::Error::argument("size", "integer", "abc").with_hint("choose a number");
        let expected_json = error.to_json();
        let expected_code = error.code().wire().to_owned();
        let expected_class = error.class().name().to_owned();
        let result: Result<String, sc_error::Error> = Err(error);
        let object = into_py_return(result, py).unwrap();
        let value = object.bind(py);
        assert!(value.is_instance_of::<ScError>());
        assert_eq!(
            value
                .call_method0("to_json")
                .unwrap()
                .extract::<String>()
                .unwrap(),
            expected_json
        );
        assert_eq!(
            value.getattr("code").unwrap().extract::<String>().unwrap(),
            expected_code
        );
        assert_eq!(
            value
                .getattr("class_")
                .unwrap()
                .extract::<String>()
                .unwrap(),
            expected_class
        );
    });
}

#[test]
fn python_error_preserves_suppressed_row_hints() {
    Python::attach(|py| {
        let error = sc_error::Error::from_code(sc_error::standard::ERR_INTERNAL, "remote failure")
            .without_row_hint()
            .with_hint("remote recovery");
        let object = into_py_return::<String, _>(Err(error), py).unwrap();
        let value = object.bind(py);
        assert_eq!(
            value
                .getattr("hints")
                .unwrap()
                .extract::<Vec<String>>()
                .unwrap(),
            ["remote recovery"]
        );
        let json: String = value.call_method0("to_json").unwrap().extract().unwrap();
        let document: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(document["hints"], serde_json::json!(["remote recovery"]));
    });
}

struct DomainFailure;
impl From<DomainFailure> for sc_error::Error {
    fn from(_: DomainFailure) -> Self {
        sc_error::Error::internal("domain failure")
    }
}

#[test]
fn convertible_error_type_returns_an_error_value() {
    Python::attach(|py| {
        let result: Result<String, DomainFailure> = Err(DomainFailure);
        let object = into_py_return(result, py).unwrap();
        let value = object.bind(py);
        assert!(value.is_instance_of::<ScError>());
        assert_eq!(
            value
                .getattr("message")
                .unwrap()
                .extract::<String>()
                .unwrap(),
            "internal error: domain failure"
        );
    });
}

struct ConversionFailure;
impl<'py> IntoPyObject<'py> for ConversionFailure {
    type Target = PyAny;
    type Output = Bound<'py, PyAny>;
    type Error = PyErr;

    fn into_pyobject(self, _py: Python<'py>) -> Result<Self::Output, Self::Error> {
        Err(PyValueError::new_err("construction failed"))
    }
}

#[test]
fn construction_failure_returns_the_python_exception() {
    Python::attach(|py| {
        let result: Result<ConversionFailure, sc_error::Error> = Ok(ConversionFailure);
        let error = into_py_return(result, py).unwrap_err();
        assert!(error.is_instance_of::<PyValueError>(py));
        assert_eq!(
            error.value(py).str().unwrap().to_str().unwrap(),
            "construction failed"
        );
    });
}

#[test]
fn unit_can_be_mapped_to_python_none() {
    Python::attach(|py| {
        let raw: Result<(), sc_error::Error> = Ok(());
        let tuple = into_py_return(raw, py).unwrap();
        assert!(tuple.bind(py).is_instance_of::<pyo3::types::PyTuple>());
        assert_eq!(tuple.bind(py).len().unwrap(), 0);
        let result: Result<(), sc_error::Error> = Ok(());
        let object = into_py_return(result.map(|()| py.None()), py).unwrap();
        assert!(object.bind(py).is_none());
    });
}

#[test]
fn python_bound_success_value_can_be_returned() {
    Python::attach(|py| {
        let value = pyo3::types::PyString::new(py, "bound");
        let result: Result<_, sc_error::Error> = Ok(value);
        let object = into_py_return(result, py).unwrap();
        assert_eq!(object.bind(py).extract::<String>().unwrap(), "bound");
    });
}
