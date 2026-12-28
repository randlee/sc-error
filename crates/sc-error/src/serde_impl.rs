//! Optional serialization of the canonical error document.

use crate::Field;
use serde::{
    Serialize, Serializer,
    ser::{SerializeMap, SerializeSeq},
};

/// Errors cannot be deserialized because their codes refer to static rows.
/// Formats without null values, such as TOML, reject null detail values.
///
/// ```compile_fail,E0277
/// let _: sc_error::Error = serde_json::from_str("{}").unwrap();
/// ```
impl Serialize for crate::Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let fields = self.fields_without_cause();
        let mut document = serializer.serialize_map(Some(8))?;
        document.serialize_entry("schema", "sc-error/1")?;
        document.serialize_entry("code", fields.code.wire())?;
        document.serialize_entry("class", fields.class.name())?;
        document.serialize_entry("severity", fields.severity.as_str())?;
        document.serialize_entry("message", &fields.message)?;
        document.serialize_entry("details", &Details(&fields.details))?;
        document.serialize_entry("hints", &fields.hints)?;
        document.serialize_entry("cause", &Sources(self))?;
        document.end()
    }
}

struct Details<'a>(&'a [(&'static str, Field)]);

impl Serialize for Details<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in self.0 {
            map.serialize_entry(key, &FieldValue(value))?;
        }
        map.end()
    }
}

struct FieldValue<'a>(&'a Field);

impl Serialize for FieldValue<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Field::Null => serializer.serialize_unit(),
            Field::Text(value) => serializer.serialize_str(value),
            Field::Int(value) => serializer.serialize_i64(*value),
            Field::UInt(value) => serializer.serialize_u64(*value),
            Field::Float(value) => serializer.serialize_f64(value.get()),
            Field::Bool(value) => serializer.serialize_bool(*value),
            Field::List(values) => {
                let mut sequence = serializer.serialize_seq(Some(values.len()))?;
                for value in values {
                    sequence.serialize_element(&FieldValue(value))?;
                }
                sequence.end()
            }
            Field::Object(values) => {
                let mut map = serializer.serialize_map(Some(values.len()))?;
                for (key, value) in values {
                    map.serialize_entry(key.as_ref(), &FieldValue(value))?;
                }
                map.end()
            }
        }
    }
}

struct Sources<'a>(&'a crate::Error);

impl Serialize for Sources<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut sequence = serializer.serialize_seq(None)?;
        for source in self.0.sources() {
            sequence.serialize_element(&SourceValue(source))?;
        }
        sequence.end()
    }
}

struct SourceValue<'a>(&'a (dyn std::error::Error + 'static));

impl Serialize for SourceValue<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if let Some(error) = self.0.downcast_ref::<crate::Error>() {
            return error.serialize(serializer);
        }
        let io = self.0.downcast_ref::<std::io::Error>();
        let mut map = serializer.serialize_map(Some(if io.is_some() { 3 } else { 1 }))?;
        map.serialize_entry("message", &self.0.to_string())?;
        if let Some(io) = io {
            map.serialize_entry("kind", &format!("{:?}", io.kind()))?;
            map.serialize_entry("os_error", &io.raw_os_error())?;
        }
        map.end()
    }
}
