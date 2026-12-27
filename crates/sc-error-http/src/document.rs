use std::error::Error as StdError;

use crate::validation::{self, RawDocument};
use sc_error::{Cause, Error, Field};
use serde_json::{Value, value::RawValue};

/// The serde form of an sc-error/1 document. [REQ-SEH-0005]
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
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

impl<'de> serde::Deserialize<'de> for ErrorDocument {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error as _;
        let fields = deserializer.deserialize_map(DocumentVisitor)?;
        validation::validate(&fields).map_err(D::Error::custom)?;
        Ok(Self {
            schema: fields.schema,
            code: fields.code,
            class: fields.class,
            severity: fields.severity,
            message: fields.message,
            details: serde_json::from_str(fields.details.get()).map_err(D::Error::custom)?,
            hints: fields.hints,
            cause: fields
                .cause
                .iter()
                .map(|link| serde_json::from_str(link.get()))
                .collect::<Result<_, _>>()
                .map_err(D::Error::custom)?,
        })
    }
}

struct DocumentVisitor;
impl<'de> serde::de::Visitor<'de> for DocumentVisitor {
    type Value = RawDocument<Box<RawValue>>;
    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("an sc-error/1 document object")
    }
    fn visit_map<A: serde::de::MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        serde::Deserialize::deserialize(serde::de::value::MapAccessDeserializer::new(map))
    }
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
            cause: fields
                .cause
                .into_iter()
                .enumerate()
                .map(|(index, link)| cause_value(link, error, index))
                .collect(),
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

fn cause_value(link: Cause, error: &Error, index: usize) -> Value {
    let source = || std::iter::successors(error.source(), |&link| link.source()).nth(index);
    match link {
        Cause::Other { message } => object([("message", message.into())]),
        Cause::Io {
            message,
            kind,
            os_error,
        } => object([
            ("message", message.into()),
            ("kind", kind.into()),
            ("os_error", os_error.into()),
        ]),
        Cause::Error {
            document, message, ..
        } => serde_json::from_str(&document).unwrap_or_else(|_| {
            // Deep details can exceed serde_json's recursion limit. Recover the
            // typed error only in that case, without changing the parser limit.
            source()
                .and_then(|link| link.downcast_ref::<Error>())
                .map_or_else(
                    || object([("message", message.into())]),
                    |nested| ErrorDocument::from(nested).value(),
                )
        }),
        // Future core cause kinds retain the source's display text.
        _ => object([(
            "message",
            source()
                .map_or_else(|| error.to_string(), ToString::to_string)
                .into(),
        )]),
    }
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
