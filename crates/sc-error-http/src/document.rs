use std::error::Error as StdError;

use sc_error::{Error, Field};
use serde_json::Value;

/// The serde form of an sc-error/1 document. [REQ-SEH-0005]
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ErrorDocument {
    /// Wire schema identifier.
    pub schema: String,
    /// Declared error code.
    pub code: String,
    /// Effective error class.
    pub class: String,
    /// Error severity.
    pub severity: String,
    /// Occurrence message.
    pub message: String,
    /// Structured occurrence details.
    pub details: Value,
    /// Recovery hints in attachment order.
    pub hints: Vec<String>,
    /// Nearest-first cause links, including complete nested error documents.
    pub cause: Vec<Value>,
}

impl From<&Error> for ErrorDocument {
    fn from(error: &Error) -> Self {
        let fields = error.fields();
        Self {
            schema: "sc-error/1".into(),
            code: fields.code.wire().into(),
            class: fields.class.name().into(),
            severity: fields.severity.as_str().into(),
            message: fields.message.into_owned(),
            details: field_value(Field::Object(
                fields
                    .details
                    .into_iter()
                    .map(|(k, v)| (k.into(), v))
                    .collect(),
            )),
            hints: fields.hints,
            cause: causes(error),
        }
    }
}

impl ErrorDocument {
    /// Serializes with sc-error's escaping, float spelling and field order.
    /// [REQ-SEH-0005, D49]
    #[must_use]
    pub fn to_json(&self) -> String {
        json_text(&self.value())
    }

    fn value(&self) -> Value {
        object([
            ("schema", self.schema.clone().into()),
            ("code", self.code.clone().into()),
            ("class", self.class.clone().into()),
            ("severity", self.severity.clone().into()),
            ("message", self.message.clone().into()),
            ("details", self.details.clone()),
            (
                "hints",
                Value::Array(self.hints.iter().cloned().map(Value::String).collect()),
            ),
            ("cause", Value::Array(self.cause.clone())),
        ])
    }
}

fn object<const N: usize>(fields: [(&str, Value); N]) -> Value {
    Value::Object(fields.into_iter().map(|(k, v)| (k.into(), v)).collect())
}

fn field_value(field: Field) -> Value {
    match field {
        Field::Null => Value::Null,
        Field::Text(value) => value.into(),
        Field::Int(value) => value.into(),
        Field::UInt(value) => value.into(),
        Field::Float(value) => value.get().into(),
        Field::Bool(value) => value.into(),
        Field::List(values) => Value::Array(values.into_iter().map(field_value).collect()),
        Field::Object(values) => Value::Object(
            values
                .into_iter()
                .map(|(k, v)| (k.into_owned(), field_value(v)))
                .collect(),
        ),
    }
}

fn causes(error: &Error) -> Vec<Value> {
    let mut values = Vec::new();
    let mut next = error.source();
    while let Some(source) = next {
        if let Some(nested) = source.downcast_ref::<Error>() {
            values.push(ErrorDocument::from(nested).value());
            break;
        }
        values.push(if let Some(io) = source.downcast_ref::<std::io::Error>() {
            object([
                ("message", io.to_string().into()),
                ("kind", format!("{:?}", io.kind()).into()),
                (
                    "os_error",
                    io.raw_os_error().map_or(Value::Null, Value::from),
                ),
            ])
        } else {
            object([("message", source.to_string().into())])
        });
        next = source.source();
    }
    values
}

// Reuse core's string escaping; only floats need spelling distinct from
// serde_json's Display. No fallible serializer is needed for a JSON value.
fn json_text(value: &Value) -> String {
    match value {
        Value::String(text) => Field::Text(text.clone()).to_json(),
        Value::Number(number) if number.is_f64() => number
            .as_f64()
            .map_or_else(|| number.to_string(), |value| format!("{value:?}")),
        Value::Array(values) => format!(
            "[{}]",
            values.iter().map(json_text).collect::<Vec<_>>().join(",")
        ),
        Value::Object(values) => format!(
            "{{{}}}",
            values
                .iter()
                .map(|(key, value)| {
                    format!(
                        "{}:{}",
                        Field::Text(key.clone()).to_json(),
                        json_text(value)
                    )
                })
                .collect::<Vec<_>>()
                .join(",")
        ),
        value => value.to_string(),
    }
}
