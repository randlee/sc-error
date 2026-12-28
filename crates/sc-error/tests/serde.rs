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
    .with_field("inner", 7_i64)
    .with_field(
        "nested_duplicates",
        sc_error::Field::Object(vec![
            ("same".into(), 1_i64.into()),
            ("same".into(), 2_i64.into()),
        ]),
    );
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
    let encoded = serde_json::to_string(&error).unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&encoded).unwrap(),
        expected
    );
    assert_eq!(encoded.matches("\"same\":").count(), 4);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(
            &serde_json::to_string(&Wrapper { error: &error }).unwrap()
        )
        .unwrap(),
        serde_json::json!({"error": expected})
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
        assert_eq!(
            serde_json::to_value(&e).unwrap(),
            serde_json::from_str::<serde_json::Value>(&e.to_json()).unwrap(),
            "{n:?}"
        );
    }
}

#[test]
fn serialized_scalar_values_match_to_json() {
    for number in [
        0.0,
        -0.0,
        1e-7,
        1e-20,
        1e20,
        1e100,
        1e-5,
        1e-6,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        f64::MAX,
        1.234_567_890_123_456_7,
    ] {
        let field = sc_error::Field::Float(sc_error::Finite::new(number).unwrap());
        let expected: serde_json::Value = serde_json::from_str(&field.to_json()).unwrap();
        let error = sc_error::Error::internal("number").with_field("number", field);
        assert_eq!(
            serde_json::to_value(&error).unwrap()["details"]["number"],
            expected,
            "{number:?}"
        );
    }
    let controls: String = (0..=31).map(char::from).collect();
    for text in [controls.as_str(), "\"\\/\u{7f}\u{2028}\u{2029}é🦀"] {
        let error = sc_error::Error::internal("text").with_field("text", text);
        let expected: serde_json::Value = serde_json::from_str(&error.to_json()).unwrap();
        assert_eq!(serde_json::to_value(&error).unwrap(), expected);
    }
}

#[test]
fn error_flattens_into_the_containing_map() {
    #[derive(serde::Serialize)]
    struct Flattened<'a> {
        owner: &'a str,
        #[serde(flatten)]
        error: &'a sc_error::Error,
    }
    let error = sc_error::Error::internal("flattened").with_field("count", 7_i64);
    let actual = serde_json::to_value(Flattened {
        owner: "service",
        error: &error,
    })
    .unwrap();
    let mut expected: serde_json::Value = serde_json::from_str(&error.to_json()).unwrap();
    expected
        .as_object_mut()
        .unwrap()
        .insert("owner".into(), "service".into());
    assert_eq!(actual, expected);
}

#[test]
fn error_is_an_internally_tagged_enum_payload() {
    #[derive(serde::Serialize)]
    #[serde(tag = "event")]
    enum Tagged<'a> {
        Failed(&'a sc_error::Error),
    }
    let error = sc_error::Error::internal("tagged");
    let actual = serde_json::to_value(Tagged::Failed(&error)).unwrap();
    let mut expected: serde_json::Value = serde_json::from_str(&error.to_json()).unwrap();
    expected
        .as_object_mut()
        .unwrap()
        .insert("event".into(), "Failed".into());
    assert_eq!(actual, expected);
}

#[test]
fn adjacent_and_untagged_enum_payloads_keep_the_document() {
    #[derive(serde::Serialize)]
    #[serde(tag = "event", content = "payload")]
    enum Adjacent<'a> {
        Failed(&'a sc_error::Error),
    }
    #[derive(serde::Serialize)]
    #[serde(untagged)]
    enum Untagged<'a> {
        Failed(&'a sc_error::Error),
    }
    let error = sc_error::Error::internal("enum payload");
    let expected: serde_json::Value = serde_json::from_str(&error.to_json()).unwrap();
    assert_eq!(
        serde_json::to_value(Adjacent::Failed(&error)).unwrap(),
        serde_json::json!({"event": "Failed", "payload": expected})
    );
    assert_eq!(
        serde_json::to_value(Untagged::Failed(&error)).unwrap(),
        expected
    );
}

#[test]
fn toml_rejects_a_null_detail() {
    let plain = sc_error::Error::internal("TOML");
    toml::to_string(&Wrapper { error: &plain }).unwrap();
    let null = plain.with_field("absent", sc_error::Field::Null);
    toml::to_string(&Wrapper { error: &null }).unwrap_err();
}

#[test]
fn toml_round_trip_keeps_only_the_error_document_fields() {
    let error = sc_error::Error::internal("TOML")
        .with_field("count", 7_i64)
        .with_field("enabled", true)
        .with_field(
            "nested",
            sc_error::Field::Object(vec![(
                "items".into(),
                sc_error::Field::List(vec![sc_error::Field::Text("retained".into())]),
            )]),
        )
        .with_source(sc_error::Error::internal("nested cause"))
        .with_field(
            "fraction",
            sc_error::Field::Float(sc_error::Finite::new(0.125).unwrap()),
        );
    let text = toml::to_string(&Wrapper { error: &error }).unwrap();
    let value: toml::Value = toml::from_str(&text).unwrap();
    let fields = value["error"].as_table().unwrap();
    let expected = [
        "schema", "code", "class", "severity", "message", "details", "hints", "cause",
    ];
    assert_eq!(fields.len(), expected.len());
    for name in expected {
        assert!(fields.contains_key(name), "missing {name}: {text}");
    }
    assert_eq!(value["error"]["schema"].as_str(), Some("sc-error/1"));
    assert_eq!(value["error"]["details"]["count"].as_integer(), Some(7));
    assert_eq!(value["error"]["details"]["enabled"].as_bool(), Some(true));
    assert_eq!(
        value["error"]["details"]["fraction"].as_float(),
        Some(0.125)
    );
    assert_eq!(
        value["error"]["details"]["nested"]["items"][0].as_str(),
        Some("retained")
    );
    assert_eq!(
        value["error"]["cause"][0]["code"].as_str(),
        Some("ERR_INTERNAL")
    );
    let round_trip: toml::Value = toml::from_str(&toml::to_string(&value).unwrap()).unwrap();
    assert_eq!(round_trip, value);
}

#[test]
fn deeply_nested_details_serialize_to_a_value_without_reparsing_json() {
    let mut detail = sc_error::Field::Int(7);
    for _ in 0..130 {
        detail = sc_error::Field::List(vec![detail]);
    }
    let error = sc_error::Error::internal("deep details").with_field("nested", detail);
    let value = serde_json::to_value(error).unwrap();
    let mut nested = &value["details"]["nested"];
    for _ in 0..130 {
        nested = &nested.as_array().unwrap()[0];
    }
    assert_eq!(nested, 7);
}
