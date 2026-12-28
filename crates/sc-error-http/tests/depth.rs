use sc_error::{Error, Field, standard::ERR_ARGUMENT};
use sc_error_http::{ErrorDocument, validate_document};
use serde_json::{Value, json};

fn document() -> Value {
    serde_json::to_value(ErrorDocument::from(&Error::internal("depth"))).unwrap()
}

fn details_document(depth: usize) -> (String, Value) {
    let mut field = Field::Int(7);
    for _ in 1..depth {
        field = Field::List(vec![field]);
    }
    let error = Error::internal("depth").with_field("nested", field);
    let expected = serde_json::to_value(ErrorDocument::from(&error)).unwrap();
    (error.to_json(), expected)
}

fn cause_document(extra_container: bool) -> (String, Value) {
    let mut link = json!({"message": "leaf"});
    if extra_container {
        link["future"] = json!([]);
    }
    // The root cause array, 63 document-object/cause-array pairs and leaf object
    // make 128 containers on the deepest path.
    for _ in 0..63 {
        let mut parent = document();
        parent["cause"] = json!([link]);
        link = parent;
    }
    let mut value = document();
    value["cause"] = json!([link]);
    (value.to_string(), value)
}

fn accepted(text: &str, expected: &Value) {
    validate_document(text).unwrap();
    let decoded: ErrorDocument = serde_json::from_str(text).unwrap();
    assert_eq!(&serde_json::to_value(&decoded).unwrap(), expected);
    assert_eq!(
        serde_json::from_str::<ErrorDocument>(&decoded.to_json()).unwrap(),
        decoded
    );
    assert_eq!(
        serde_json::from_value::<ErrorDocument>(expected.clone()).unwrap(),
        decoded
    );
}

#[test]
fn details_and_causes_at_128_round_trip() {
    let (details, expected) = details_document(128);
    accepted(&details, &expected);
    let (causes, expected) = cause_document(false);
    accepted(&causes, &expected);
}

#[test]
fn depth_129_is_the_same_typed_rejection_at_both_entry_points() {
    for text in [details_document(129).0, cause_document(true).0] {
        let validation = validate_document(&text).unwrap_err();
        assert_eq!(validation.code(), ERR_ARGUMENT);
        assert!(validation.message().contains("128"));
        let parsed = serde_json::from_str::<ErrorDocument>(&text).unwrap_err();
        assert_eq!(parsed.classify(), serde_json::error::Category::Data);
        assert_eq!(parsed.to_string(), validation.to_string());
    }
}

#[test]
fn very_deep_inputs_return_the_depth_error_without_recursive_materialization() {
    let nested = format!("{}7{}", "[".repeat(100_000), "]".repeat(100_000));
    let base = Error::internal("deep input").to_json();
    for (marker, replacement) in [
        (
            "\"details\":{}",
            format!("\"details\":{{\"nested\":{nested}}}"),
        ),
        (
            "\"cause\":[]",
            format!("\"cause\":[{{\"message\":\"leaf\",\"future\":{nested}}}]"),
        ),
    ] {
        assert!(base.contains(marker));
        let text = base.replacen(marker, &replacement, 1);
        let validation = validate_document(&text).unwrap_err();
        assert_eq!(validation.code(), ERR_ARGUMENT);
        assert!(
            validation
                .message()
                .contains("nesting exceeds 128 containers")
        );
        let parsed = serde_json::from_str::<ErrorDocument>(&text).unwrap_err();
        assert_eq!(parsed.classify(), serde_json::error::Category::Data);
        assert_eq!(parsed.to_string(), validation.to_string());
    }
}

#[test]
fn nesting_ignores_quoted_delimiters_and_round_trips_detail_types() {
    let quoted = format!("{}\\\"{}", "[{".repeat(200), "]}".repeat(200));
    let error = Error::internal("nested values").with_field(
        "tree",
        Field::Object(vec![(
            "items".into(),
            Field::List(vec![
                Field::Int(42),
                Field::Text(quoted),
                Field::Bool(true),
                Field::Null,
            ]),
        )]),
    );
    let expected = serde_json::to_value(ErrorDocument::from(&error)).unwrap();
    accepted(&error.to_json(), &expected);
}
