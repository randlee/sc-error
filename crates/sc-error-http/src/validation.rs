//! Shared sc-error/1 validation for serde and language adapters. [D76]
use sc_error::Error;
use serde::Deserialize;
use serde_json::value::RawValue;
use std::collections::BTreeMap;

fn invalid(reason: &str) -> Error {
    Error::argument("document", "an sc-error/1 document", reason)
}
fn valid_code(code: &str) -> bool {
    code.split('.').all(|part| {
        let mut bytes = part.bytes();
        bytes.next().is_some_and(|first| first.is_ascii_uppercase())
            && bytes.all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
    })
}

// Raw JSON preserves integer/decimal spelling without changing serde_json's Number behavior.
fn integer(text: &str) -> bool {
    if !matches!(text.as_bytes().first(), Some(b'-' | b'0'..=b'9')) {
        return false;
    }
    let (mantissa, exponent) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
    if !mantissa
        .bytes()
        .any(|byte| byte.is_ascii_digit() && byte != b'0')
    {
        return true;
    }
    let Ok(parsed_exponent) = exponent.parse::<i64>() else {
        return !exponent.starts_with('-');
    };
    let fractional = mantissa
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len());
    let needed = fractional as i128 - i128::from(parsed_exponent);
    let zeros = mantissa
        .bytes()
        .rev()
        .filter(u8::is_ascii_digit)
        .take_while(|byte| *byte == b'0')
        .count();
    needed <= 0 || zeros as i128 >= needed
}

#[derive(Deserialize)]
struct Document<'a> {
    schema: String,
    code: String,
    #[serde(rename = "class")]
    _class: String,
    severity: String,
    #[serde(rename = "message")]
    _message: String,
    #[serde(borrow)]
    details: &'a RawValue,
    #[serde(rename = "hints")]
    _hints: Vec<String>,
    #[serde(borrow)]
    cause: Vec<&'a RawValue>,
}

/// Checks an sc-error/1 JSON document, including nested and foreign causes.
/// Unknown fields are accepted for forward compatibility. [REQ-SEH-0005, D76]
///
/// # Errors
/// Returns an argument error naming the invalid part of the document.
pub fn validate_document(text: &str) -> Result<(), Error> {
    let root: &RawValue =
        serde_json::from_str(text).map_err(|error| invalid("invalid JSON").with_source(error))?;
    let mut pending = vec![root];
    while let Some(raw) = pending.pop() {
        if !raw.get().trim_start().starts_with('{') {
            return Err(invalid("expected an object"));
        }
        let document: Document<'_> = serde_json::from_str(raw.get())
            .map_err(|error| invalid("missing or invalid document fields").with_source(error))?;
        if document.schema != "sc-error/1" {
            return Err(invalid("schema must be sc-error/1"));
        }
        if !valid_code(&document.code) {
            return Err(invalid("invalid code"));
        }
        if !matches!(document.severity.as_str(), "error" | "warning" | "info") {
            return Err(invalid("invalid severity"));
        }
        if !document.details.get().trim_start().starts_with('{') {
            return Err(invalid("details must be an object"));
        }
        for cause in document.cause {
            let foreign: BTreeMap<String, &RawValue> = serde_json::from_str(cause.get())
                .map_err(|error| invalid("cause links must be objects").with_source(error))?;
            if foreign.contains_key("schema") {
                pending.push(cause);
                continue;
            }
            let string = |key: &str| {
                foreign
                    .get(key)
                    .is_some_and(|value| serde_json::from_str::<String>(value.get()).is_ok())
            };
            if !string("message")
                || (foreign.contains_key("kind") && !string("kind"))
                || !foreign
                    .get("os_error")
                    .is_none_or(|value| value.get() == "null" || integer(value.get()))
            {
                return Err(invalid("invalid foreign cause"));
            }
        }
    }
    Ok(())
}
