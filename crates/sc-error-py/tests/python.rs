//! Embedded Python contract tests for REQ-SEP-0002, REQ-SEP-0003 and NFR-RUN-0009.
use pyo3::{prelude::*, types::PyDict};
use sc_error::standard::ERR_ARGUMENT;
use sc_error_py::ScError;
use std::ffi::CString;

fn run(script: &str) {
    Python::attach(|py| {
        let module = PyModule::new(py, "sc_error").unwrap();
        sc_error_py::register(&module).unwrap();
        let globals = PyDict::new(py);
        globals.set_item("m", module).unwrap();
        globals
            .set_item("ERR_ARGUMENT", ERR_ARGUMENT.wire())
            .unwrap();
        let error = sc_error::Error::argument("size", "integer", "abc")
            .with_hint("choose a number")
            .with_field("active", true)
            .with_source(sc_error::Error::internal("nested"));
        globals.set_item("source", error.to_json()).unwrap();
        globals.set_item("value", ScError::from(&error)).unwrap();
        let src = CString::new(script).unwrap();
        if let Err(e) = py.run(&src, Some(&globals), None) {
            panic!("python failed: {e}\n{script}");
        }
    });
}

// REQ-SEP-0002, D3
#[test]
fn rust_fields_match_the_complete_document_and_are_frozen() {
    run(r#"
import json
doc = json.loads(source)
assert doc["cause"]
for e in (value, m.from_json(source)):
    assert isinstance(e, m.ScError)
    assert e.to_json() == source
    assert e.code == ERR_ARGUMENT
    assert not hasattr(e, "class")
    for name in ("code", "class_", "severity", "message", "details", "hints"):
        assert getattr(e, name) == doc["class" if name == "class_" else name]
    for name in ("code", "class_", "severity", "message", "details", "hints", "extra"):
        try:
            setattr(e, name, "changed")
        except AttributeError:
            pass
        else:
            raise AssertionError(name)
    e.details["argument"].clear()
    e.hints.clear()
    assert e.details == doc["details"]
    assert e.hints == doc["hints"]
"#);
}

// REQ-SEP-0002
#[test]
fn dotted_code_is_text_and_nested_details_survive() {
    run(r#"
import json
doc = dict(json.loads(source), code="A.B_2", details={"k": [1, None, True, 10**30 + 1]},
           severity="warning", cause=[{"message":"io","kind":"Other","os_error":None}])
text = json.dumps(doc, indent=2)
e = m.from_json(text)
assert type(e.code) is str and e.code == "A.B_2"
assert e.details == doc["details"]
assert e.to_json() == text
for number in (-2**63, 0, 2**64 - 1):
    doc["cause"][0]["os_error"] = number
    assert m.from_json(json.dumps(doc)).code == doc["code"]
"#);
}

// REQ-SEP-0003, D46, D47
#[test]
fn invalid_documents_return_argument_values() {
    run(r#"
import json
def refused(text):
    e = m.from_json(text)
    assert isinstance(e, m.ScError)
    assert e.code == ERR_ARGUMENT, text
    assert e.class_ == "ARGUMENT"
    assert e.details["argument"]["name"] == "text"

for bad in ("not json", "[]", "{}"):
    refused(bad)
doc = dict(json.loads(source), code="A.B")
for key in ("schema","code","class","severity","message","details","hints","cause"):
    missing = doc.copy()
    del missing[key]
    refused(json.dumps(missing))
for change in (dict(schema="sc-error/2"), dict(code="A..B"), dict(code="a"),
               dict(code="1ABC"), dict(severity="fatal"), dict(message=1),
               {"class":False}, dict(details=[]), dict(hints=[42]), dict(cause={}),
               dict(cause=[None]), dict(cause=[{"message":"io", "kind":1}]), dict(cause=[{"message":"bad","os_error":"x"}]),
               dict(cause=[{"message":"bad","os_error":1.5}]),
               dict(cause=[dict(doc, severity="fatal")])):
    refused(json.dumps(doc | change))
"#);
}

// D76: Python consumes HTTP's validator rather than maintaining another rule set.
#[test]
fn shared_document_contract_corpus() {
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../sc-error-http/tests/validation_cases.json"
    ))
    .unwrap();
    for case in cases.as_array().unwrap() {
        let text = case["value"].to_string();
        let parsed = sc_error_py::from_json(&text);
        if case["valid"].as_bool().unwrap() {
            Python::attach(|py| {
                let value = Py::new(py, parsed).unwrap();
                let json: String = value
                    .bind(py)
                    .call_method0("to_json")
                    .unwrap()
                    .extract()
                    .unwrap();
                assert_eq!(json, text, "{}", case["name"]);
            });
        } else {
            Python::attach(|py| {
                let value = Py::new(py, parsed).unwrap();
                let code: String = value.bind(py).getattr("code").unwrap().extract().unwrap();
                assert_eq!(code, ERR_ARGUMENT.wire(), "{}", case["name"]);
            });
        }
    }
}

// REQ-SEP-0003: malformed documents retain the validator diagnostic.
#[test]
fn invalid_severity_preserves_the_specific_cause() {
    run(r#"
import json
bad = dict(json.loads(source), severity="fatal")
failure = m.from_json(json.dumps(bad))
assert failure.code == ERR_ARGUMENT
assert "invalid severity" in failure.message
assert "invalid severity" in json.loads(failure.to_json())["cause"][0]["message"]
"#);
}

// D92: Python uses the same 128-container bound as the HTTP validator/parser.
#[test]
fn details_and_causes_share_the_depth_boundary() {
    run(r#"
import json
base = dict(json.loads(source), code="DEPTH.TEST", details={}, cause=[])

def checked(doc, accepted):
    text = json.dumps(doc)
    result = m.from_json(text)
    assert isinstance(result, m.ScError)
    if accepted:
        assert result.code == "DEPTH.TEST"
        assert result.to_json() == text
        assert result.details == doc["details"]
    else:
        assert result.code == ERR_ARGUMENT
        assert result.class_ == "ARGUMENT"
        assert result.details["argument"]["name"] == "text"
        assert "nesting exceeds 128 containers" in result.message
        assert "nesting exceeds 128 containers" in json.loads(result.to_json())["cause"][0]["message"]

for depth in (128, 129):
    value = 7
    for _ in range(depth - 1):
        value = [value]
    checked(base | {"details": {"nested": value}}, depth == 128)

for extra_container in (False, True):
    link = {"message": "leaf"}
    if extra_container:
        link["future"] = []
    for _ in range(63):
        link = base | {"cause": [link]}
    checked(base | {"cause": [link]}, not extra_container)

deep = "[" * 100_000 + "7" + "]" * 100_000
original = json.dumps(base)
for marker, replacement in (
    ('"details": {}', '"details": {"nested": ' + deep + '}'),
    ('"cause": []', '"cause": [{"message": "leaf", "future": ' + deep + '}]'),
):
    assert marker in original
    failure = m.from_json(original.replace(marker, replacement, 1))
    assert failure.code == ERR_ARGUMENT
    assert "nesting exceeds 128 containers" in failure.message
"#);
}

#[cfg(not(feature = "testing"))]
#[test]
fn assertion_helper_is_absent_without_the_testing_feature() {
    run("assert not hasattr(m, 'assert_sc_error')");
}

#[cfg(feature = "testing")]
#[test]
fn assertion_helper_checks_only_type_code_and_class() {
    run(r#"
assert m.assert_sc_error(value, ERR_ARGUMENT, "ARGUMENT") is None

def rejected(obj, code, class_):
    try:
        m.assert_sc_error(obj, code, class_)
    except AssertionError as error:
        return str(error)
    raise AssertionError("mismatch unexpectedly accepted")

class Hazard:
    @property
    def code(self):
        raise RuntimeError("unexpected attribute access")
    @property
    def class_(self):
        raise RuntimeError("unexpected attribute access")
    def __repr__(self):
        return "hazard-repr"

message = rejected(Hazard(), ERR_ARGUMENT, "ARGUMENT")
assert "sc_error.ScError" in message and "Hazard" in message and "hazard-repr" in message

class BrokenRepr:
    def __repr__(self):
        raise ValueError("repr is broken")
message = rejected(BrokenRepr(), ERR_ARGUMENT, "ARGUMENT")
assert "sc_error.ScError" in message and "BrokenRepr" in message and "repr is broken" in message
message = rejected(value, "WRONG_CODE", "ARGUMENT")
assert "code" in message and "WRONG_CODE" in message and ERR_ARGUMENT in message
message = rejected(value, ERR_ARGUMENT, "WRONG_CLASS")
assert "class_" in message and "WRONG_CLASS" in message and "ARGUMENT" in message
message = rejected(value, "WRONG_CODE", "WRONG_CLASS")
assert "code" in message and "WRONG_CODE" in message and ERR_ARGUMENT in message
assert "class_" in message and "WRONG_CLASS" in message and "ARGUMENT" in message
"#);
}
