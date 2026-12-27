#![cfg(feature = "serde")]

#[test]
fn serializes_the_same_document_as_to_json_including_nested_causes() {
    let inner = sc_error::Error::io(
        &std::env::temp_dir().join("missing"),
        std::io::Error::other("disk failure"),
    )
    .with_field("inner", 7_i64);
    let error = sc_error::Error::internal("outer")
        .with_field("context", "value")
        .with_hint("retry")
        .with_source(inner);
    let expected: serde_json::Value = serde_json::from_str(&error.to_json()).unwrap();
    assert_eq!(serde_json::to_value(&error).unwrap(), expected);
    assert_eq!(expected["details"]["context"], "value");
    assert_eq!(expected["hints"][0], "retry");
    assert_eq!(expected["cause"][0]["details"]["inner"], 7);
    assert_eq!(expected["cause"][0]["cause"][0]["kind"], "Other");
}
