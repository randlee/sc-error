//! Shared sc-error/1 validation for serde and language adapters. [D76]
use sc_error::Error;
use serde::Deserialize;
use serde_json::value::RawValue;
use std::collections::BTreeMap;

const MAX_NESTING_DEPTH: usize = 128;

fn invalid(reason: &str) -> Error {
    Error::argument("document", "an sc-error/1 document", reason)
}

// RawValue has already checked syntax. Count containers without descending the
// call stack, ignoring delimiters inside strings and their escaped quotes.
fn check_depth(value: &RawValue, mut depth: usize) -> Result<(), Error> {
    let mut in_string = false;
    let mut escaped = false;
    for byte in value.get().bytes() {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
        } else {
            match byte {
                b'"' => in_string = true,
                b'{' | b'[' => {
                    depth += 1;
                    if depth > MAX_NESTING_DEPTH {
                        return Err(invalid(&format!(
                            "details or cause nesting exceeds {MAX_NESTING_DEPTH} containers"
                        )));
                    }
                }
                b'}' | b']' => depth -= 1,
                _ => {}
            }
        }
    }
    Ok(())
}

pub(crate) fn parse_value(value: &RawValue) -> Result<serde_json::Value, Error> {
    check_depth(value, 0)?;
    let mut deserializer = serde_json::Deserializer::from_str(value.get());
    // The iterative preflight imposes our bound before recursive materialization.
    deserializer.disable_recursion_limit();
    serde_json::Value::deserialize(&mut deserializer)
        .and_then(|value| deserializer.end().map(|()| value))
        .map_err(|source| invalid("invalid JSON value").with_source(source))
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

// Keep numeric spellings intact until foreign os_error values have been checked.
// Serde checks required fields and rejects duplicates in the same pass.
#[derive(Deserialize)]
pub(crate) struct RawDocument<R> {
    pub schema: String,
    pub code: String,
    pub class: String,
    pub severity: String,
    pub message: String,
    pub details: R,
    pub hints: Vec<String>,
    pub cause: Vec<R>,
}

/// Checks an sc-error/1 JSON document, including nested and foreign causes.
/// Unknown fields are accepted for forward compatibility. [REQ-SEH-0005, D76]
///
/// # Errors
/// Returns an argument error naming the invalid part of the document.
pub fn validate_document(text: &str) -> Result<(), Error> {
    let document = parse_object(text)?;
    validate(&document)
}

fn parse_object(text: &str) -> Result<RawDocument<&RawValue>, Error> {
    if !text.trim_start().starts_with('{') {
        return Err(invalid("expected an object"));
    }
    serde_json::from_str(text)
        .map_err(|error| invalid("missing or invalid document fields").with_source(error))
}

fn check_fields<R: std::ops::Deref<Target = RawValue>>(
    document: &RawDocument<R>,
) -> Result<(), Error> {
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
    Ok(())
}

pub(crate) fn validate<R: std::ops::Deref<Target = RawValue>>(
    document: &RawDocument<R>,
) -> Result<(), Error> {
    check_fields(document)?;
    check_depth(&document.details, 0)?;
    for link in &document.cause {
        // The field's root array is one container outside each raw cause link.
        check_depth(link, 1)?;
    }
    let mut pending: Vec<&RawValue> = document.cause.iter().map(std::ops::Deref::deref).collect();
    while let Some(cause) = pending.pop() {
        let foreign: BTreeMap<String, &RawValue> = serde_json::from_str(cause.get())
            .map_err(|error| invalid("cause links must be objects").with_source(error))?;
        if foreign.contains_key("schema") {
            let nested = parse_object(cause.get())?;
            check_fields(&nested)?;
            pending.extend(nested.cause);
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
    Ok(())
}
