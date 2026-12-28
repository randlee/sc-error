use std::error::Error as StdError;

use crate::validation::{self, RawDocument};
use sc_error::{Cause, Error, Field};
use serde_json::value::RawValue;

/// The serde form of an sc-error/1 document. [REQ-SEH-0005]
/// Equality ignores object-key order and preserves list order; `to_json` retains wire order.
#[derive(Clone, Debug, serde::Serialize)]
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
    pub details: Field,
    /// Recovery hints in attachment order.
    pub hints: Vec<String>,
    /// Nearest-first cause links, including complete nested error documents.
    pub cause: Vec<Field>,
}

impl PartialEq for ErrorDocument {
    fn eq(&self, other: &Self) -> bool {
        sorted(self.value()) == sorted(other.value())
    }
}

fn sorted(field: Field) -> Field {
    match field {
        Field::List(values) => Field::List(values.into_iter().map(sorted).collect()),
        Field::Object(mut values) => {
            values.sort_by(|(a, _), (b, _)| a.cmp(b));
            Field::Object(
                values
                    .into_iter()
                    .map(|(key, value)| (key, sorted(value)))
                    .collect(),
            )
        }
        value => value,
    }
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
            details: validation::parse_value(&fields.details).map_err(D::Error::custom)?,
            hints: fields.hints,
            cause: fields
                .cause
                .iter()
                .map(|link| validation::parse_value(link))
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
            details: normalize(Field::Object(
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
                .map(|(index, link)| normalize(cause_value(link, error, index)))
                .collect(),
        }
    }
}

impl ErrorDocument {
    /// Serializes with sc-error's escaping, float spelling and field order.
    /// [REQ-SEH-0005, D49]
    #[must_use]
    pub fn to_json(&self) -> String {
        self.value().to_json()
    }

    fn value(&self) -> Field {
        Field::Object(
            [
                ("schema", self.schema.clone().into()),
                ("code", self.code.clone().into()),
                ("class", self.class.clone().into()),
                ("severity", self.severity.clone().into()),
                ("message", self.message.clone().into()),
                ("details", self.details.clone()),
                ("hints", self.hints.clone().into()),
                ("cause", Field::List(self.cause.clone())),
            ]
            .into_iter()
            .map(|(key, value)| (key.into(), value))
            .collect(),
        )
    }
}

// JSON has one non-negative integer representation, independent of the source Field variant.
fn normalize(field: Field) -> Field {
    match field {
        Field::Int(value) => u64::try_from(value).map_or(Field::Int(value), Field::UInt),
        Field::List(values) => Field::List(values.into_iter().map(normalize).collect()),
        Field::Object(values) => Field::Object(
            values
                .into_iter()
                .map(|(key, value)| (key, normalize(value)))
                .collect(),
        ),
        value => value,
    }
}

fn cause_value(link: Cause, error: &Error, index: usize) -> Field {
    let source = || std::iter::successors(error.source(), |&link| link.source()).nth(index);
    match link {
        Cause::Other { message } => Field::Object(vec![("message".into(), message.into())]),
        Cause::Io {
            message,
            kind,
            os_error,
        } => Field::Object(vec![
            ("message".into(), message.into()),
            ("kind".into(), kind.into()),
            ("os_error".into(), os_error.map(i64::from).into()),
        ]),
        Cause::Error {
            document, message, ..
        } => serde_json::from_str::<&RawValue>(&document)
            .and_then(crate::reader::read)
            .unwrap_or_else(|_| {
                // Core produces valid snapshots; retain its message if that invariant ever fails.
                Field::Object(vec![("message".into(), message.into())])
            }),
        // Future core cause kinds retain the source's display text.
        _ => Field::Object(vec![(
            "message".into(),
            source()
                .map_or_else(|| error.to_string(), ToString::to_string)
                .into(),
        )]),
    }
}
