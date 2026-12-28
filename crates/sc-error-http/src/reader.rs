//! Read one raw container at a time, without changing `serde_json`'s global behavior.

use sc_error::{Field, Finite};
use serde::de::{Deserializer as _, Error as _, MapAccess, Visitor};
use serde_json::value::RawValue;

pub(crate) fn read(value: &RawValue) -> Result<Field, serde_json::Error> {
    let text = value.get().trim_start();
    match text.as_bytes().first() {
        Some(b'{') => {
            let entries = serde_json::Deserializer::from_str(text).deserialize_map(Object)?;
            entries
                .into_iter()
                .map(|(key, value)| read(value).map(|value| (key.into(), value)))
                .collect::<Result<_, _>>()
                .map(Field::Object)
        }
        Some(b'[') => serde_json::from_str::<Vec<&RawValue>>(text)?
            .into_iter()
            .map(read)
            .collect::<Result<_, _>>()
            .map(Field::List),
        Some(b'"') => serde_json::from_str(text).map(Field::Text),
        Some(b't' | b'f') => serde_json::from_str(text).map(Field::Bool),
        Some(b'n') => Ok(Field::Null),
        _ => number(text),
    }
}

fn number(text: &str) -> Result<Field, serde_json::Error> {
    if let Ok(value) = text.parse::<u64>() {
        return Ok(Field::UInt(value));
    }
    if let Ok(value) = text.parse::<i64>()
        && value < 0
    {
        return Ok(Field::Int(value));
    }
    text.parse::<f64>()
        .ok()
        .and_then(Finite::new)
        .map(Field::Float)
        .ok_or_else(|| serde_json::Error::custom("number out of range"))
}

struct Object;

impl<'de> Visitor<'de> for Object {
    type Value = Vec<(String, &'de RawValue)>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("an object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut entries = Vec::new();
        while let Some(entry) = map.next_entry()? {
            entries.push(entry);
        }
        Ok(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<Field, serde_json::Error> {
        let raw: &RawValue = serde_json::from_str(text)?;
        read(raw)
    }

    #[test]
    fn numeric_text_is_read_locally_without_serde_json_float_rounding() {
        for (text, expected) in [
            ("0", Field::UInt(0)),
            ("18446744073709551615", Field::UInt(u64::MAX)),
            ("-9223372036854775808", Field::Int(i64::MIN)),
            ("-0", Field::Float(Finite::new(-0.0).unwrap())),
            ("1e3", Field::Float(Finite::new(1000.0).unwrap())),
            ("1.50", Field::Float(Finite::new(1.5).unwrap())),
            (
                "123456789012345678901234567890",
                Field::Float(Finite::new(1.234_567_890_123_456_8e29).unwrap()),
            ),
            (
                "1.3086802819600499e-231",
                Field::Float(Finite::new(1.308_680_281_960_049_9e-231).unwrap()),
            ),
        ] {
            let actual = parse(text).unwrap();
            assert_eq!(actual, expected, "{text}");
            assert_eq!(actual.to_json(), expected.to_json(), "{text}");
        }
        assert!(
            parse("1e400")
                .unwrap_err()
                .to_string()
                .contains("number out of range")
        );
    }

    #[test]
    fn object_order_duplicate_keys_and_deep_containers_survive() {
        let text = r#"{"zeta":[true,null,"a\\b"],"alpha":2,"zeta":3}"#;
        assert_eq!(parse(text).unwrap().to_json(), text);
        for depth in [128, 130] {
            let text = format!("{}7{}", "[".repeat(depth), "]".repeat(depth));
            assert_eq!(parse(&text).unwrap().to_json(), text);
        }
    }
}
