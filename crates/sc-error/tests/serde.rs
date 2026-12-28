#![cfg(feature = "serde")]

#[derive(serde::Serialize)]
struct Wrapper<'a> {
    error: &'a sc_error::Error,
}

#[test]
fn serializes_the_same_document_as_to_json_including_nested_causes() {
    let inner = sc_error::Error::io(
        &std::env::temp_dir().join("missing"),
        std::io::Error::other("disk failure"),
    )
    .with_field("inner", 7_i64);
    let error = sc_error::Error::internal("outer")
        .with_field("context", "value")
        .with_field(
            "duplicates",
            sc_error::Field::Object(vec![
                ("same".into(), 1_i64.into()),
                ("same".into(), 2_i64.into()),
            ]),
        )
        .with_field(
            "fraction",
            sc_error::Field::Float(sc_error::Finite::new(0.123_456_789_012_345_68).unwrap()),
        )
        .with_hint("retry")
        .with_source(inner);
    let expected: serde_json::Value = serde_json::from_str(&error.to_json()).unwrap();
    assert_eq!(serde_json::to_value(&error).unwrap(), expected);
    assert_eq!(serde_json::to_string(&error).unwrap(), error.to_json());
    assert_eq!(
        serde_json::to_string(&Wrapper { error: &error }).unwrap(),
        format!("{{\"error\":{}}}", error.to_json())
    );
    assert_eq!(expected["details"]["context"], "value");
    assert_eq!(expected["hints"][0], "retry");
    assert_eq!(expected["cause"][0]["details"]["inner"], 7);
    assert_eq!(expected["cause"][0]["cause"][0]["kind"], "Other");
}

#[test]
fn float_formats_match() {
    for n in [1e-7, 1e-20, 1e20, 1e100, -0.0, 1.234_567_890_123_456_7] {
        let e = sc_error::Error::internal("x").with_field(
            "f",
            sc_error::Field::Float(sc_error::Finite::new(n).unwrap()),
        );
        assert_eq!(serde_json::to_string(&e).unwrap(), e.to_json(), "{n:?}");
    }
}
