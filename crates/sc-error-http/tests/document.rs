use sc_error::{Error, Ulid, error_codes};
use sc_error_http::ErrorDocument;
use serde::Deserialize;

mod codes {
    use super::error_codes;
    error_codes! {
        classes { SAMPLE = "A sample class." }
        WIDE(ratio: f64, big: u64, id: ulid) wire "T.WIDE"
            => SAMPLE, Error, "ratio {ratio} big {big} id {id}", "Retry.";
    }
}

fn wide(ratio: f64) -> Error {
    codes::wide(
        ratio,
        u64::MAX,
        Ulid::from(0x0156_3E3A_B5D3_D676_4C61_EFB9_9302_BD5B),
    )
}

fn sample() -> Error {
    let inner = codes::wide(0.1, 9_223_372_036_854_775_808, Ulid::from(1))
        .with_source(std::io::Error::other("disk gone"));
    wide(1.5e-7).with_hint("second hint").with_source(inner)
}

// REQ-SEH-0005: lossless serde document and wire representation.
#[test]
fn round_trip_is_byte_equal_with_float_u64_ulid_and_nested_cause() {
    let error = sample();
    let text = error.to_json();
    let doc: ErrorDocument = serde_json::from_str(&text).unwrap();
    assert_eq!(doc, ErrorDocument::from(&error));
    assert_eq!(doc.to_json(), text, "deserialize->serialize byte equality");
    assert_eq!(doc.details["big"], serde_json::json!(u64::MAX));
    assert_eq!(doc.details["big"].as_u64(), Some(u64::MAX));
    assert_eq!(doc.details["id"], "01ARZ3NDEKTSV4RRFFQ69G5FAV");
    assert_eq!(doc.cause.len(), 1);
    assert_eq!(doc.cause[0]["schema"], "sc-error/1");
    assert_eq!(
        doc.cause[0]["details"]["big"].as_u64(),
        Some(9_223_372_036_854_775_808)
    );
    assert_eq!(doc.cause[0]["cause"][0]["message"], "disk gone");
}

// REQ-SEH-0005: lossless serde document and wire representation.
#[test]
fn floats_survive_exactly_across_awkward_values() {
    for value in [
        0.1,
        1.0,
        1.5e-7,
        1e21,
        1e16,
        123_456_789.123_456_79,
        f64::MIN_POSITIVE,
        f64::MAX,
        5e-324,
        0.300_000_000_000_000_04,
        2.225_073_858_507_201_4e-308,
        1.797_693_134_862_315_7e300,
    ] {
        let text = wide(value).to_json();
        let doc: ErrorDocument = serde_json::from_str(&text).unwrap();
        assert_eq!(doc.to_json(), text, "value {value:?}");
        assert_eq!(
            doc.details["ratio"].as_f64(),
            Some(value),
            "value {value:?}"
        );
    }
}

// REQ-SEH-0005: lossless serde document and wire representation.
#[test]
fn control_character_escapes_are_byte_equal() {
    let error = codes::wide(1.0, 1, Ulid::from(1))
        .with_message("a\u{8}b\u{c}c\u{1f}d\te\u{7f}f\u{2028}\u{1F600}");
    let text = error.to_json();
    let doc: ErrorDocument = serde_json::from_str(&text).unwrap();
    assert_eq!(doc.to_json(), text);
}

// REQ-SEH-0005: lossless serde document and wire representation.
#[test]
fn details_keep_insertion_order() {
    let error = wide(2.0)
        .with_field("zeta", 1_i64)
        .with_field("alpha", 2_i64);
    let text = error.to_json();
    let doc: ErrorDocument = serde_json::from_str(&text).unwrap();
    assert_eq!(doc.to_json(), text);
}

// REQ-SEH-0005: every structured field variant and foreign source chain survives.
#[test]
fn structured_fields_and_foreign_causes_match_the_core_document() {
    use sc_error::{Field, Finite};
    #[derive(Debug)]
    struct Foreign(std::io::Error);
    impl std::fmt::Display for Foreign {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("foreign wrapper")
        }
    }
    impl std::error::Error for Foreign {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            Some(&self.0)
        }
    }
    let fields = Field::Object(vec![(
        "nested".into(),
        Field::List(vec![
            Field::Null,
            Field::Bool(true),
            Field::Int(i64::MIN),
            Field::UInt(u64::MAX),
            Field::Float(Finite::new(0.125).unwrap()),
            Field::Text("\u{8}\u{c}".into()),
        ]),
    )]);
    let error = wide(0.125)
        .with_field("tree", fields)
        .with_source(Foreign(std::io::Error::from_raw_os_error(2)));
    let doc = ErrorDocument::from(&error);
    let wire: serde_json::Value = serde_json::from_str(&error.to_json()).unwrap();
    assert_eq!(serde_json::to_value(&doc).unwrap(), wire);
    assert_eq!(doc.to_json(), error.to_json());
    assert_eq!(doc.cause[0]["message"], "foreign wrapper");
    assert_eq!(doc.cause[1]["os_error"], 2);
}

// REQ-SEH-0005: serde traits and the eight-key public wire shape.
#[test]
fn serde_round_trip_keeps_the_document_and_ignores_unknown_keys() {
    let doc = ErrorDocument::from(&sample());
    let mut value = serde_json::to_value(&doc).unwrap();
    let fields = value.as_object_mut().unwrap();
    let keys: std::collections::BTreeSet<_> = fields.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        [
            "schema", "code", "class", "severity", "message", "details", "hints", "cause"
        ]
        .into_iter()
        .collect()
    );
    // Resolve the validated fields by name independently of wire order.
    fields.sort_keys();
    assert_eq!(
        serde_json::from_value::<ErrorDocument>(value.clone()).unwrap(),
        doc
    );
    value["future_field"] = true.into();
    let decoded: ErrorDocument = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, doc.clone());
}

// D76: one Rust validator is also the Deserialize gate used by Envelope.
#[test]
fn malformed_documents_and_causes_are_rejected_by_both_entry_points() {
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("validation_cases.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let value = &case["value"];
        let expected = case["valid"].as_bool().unwrap();
        assert_eq!(
            sc_error_http::validate_document(&value.to_string()).is_ok(),
            expected,
            "{}",
            case["name"]
        );
        assert_eq!(
            serde_json::from_value::<ErrorDocument>(value.clone()).is_ok(),
            expected,
            "{}",
            case["name"]
        );
    }
}

#[test]
fn foreign_os_errors_are_integral_without_float_rounding() {
    let base = serde_json::to_value(ErrorDocument::from(&sample())).unwrap();
    for (number, valid) in [
        ("9007199254740992.5", false),
        ("123456789012345678901234567890", true),
        ("1e3", true),
        ("1e-3", false),
        ("100.00e-2", true),
        ("0.0e-999", true),
    ] {
        let mut value = base.clone();
        value["cause"] = serde_json::json!([{"message":"os","os_error":"RAW_NUMBER"}]);
        let mut outer = base.clone();
        outer["cause"] = serde_json::json!([value]);
        for document in [value, outer] {
            let text = document.to_string().replace("\"RAW_NUMBER\"", number);
            assert_eq!(
                sc_error_http::validate_document(&text).is_ok(),
                valid,
                "{number}"
            );
            assert_eq!(
                serde_json::from_str::<ErrorDocument>(&text).is_ok(),
                valid,
                "{number}"
            );
        }
    }
}

// D76/.40: consumers may put a map-only serde adapter in front of this type.
#[test]
fn map_access_consumers_keep_validation_and_duplicate_field_checks() {
    struct MapDocument(ErrorDocument);
    impl<'de> serde::Deserialize<'de> for MapDocument {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            struct Visitor;
            impl<'de> serde::de::Visitor<'de> for Visitor {
                type Value = MapDocument;
                fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    formatter.write_str("a document map")
                }
                fn visit_map<A: serde::de::MapAccess<'de>>(
                    self,
                    map: A,
                ) -> Result<Self::Value, A::Error> {
                    ErrorDocument::deserialize(serde::de::value::MapAccessDeserializer::new(map))
                        .map(MapDocument)
                }
            }
            deserializer.deserialize_map(Visitor)
        }
    }
    let error = sample();
    let text = error.to_json();
    let expected = ErrorDocument::from(&error);
    assert_eq!(
        serde_json::from_str::<MapDocument>(&text).unwrap().0,
        expected
    );
    assert_eq!(
        serde_json::from_value::<MapDocument>(serde_json::from_str(&text).unwrap())
            .unwrap()
            .0,
        expected
    );
    let duplicate = text.replacen('{', "{\"schema\":\"sc-error/1\",", 1);
    assert!(serde_json::from_str::<MapDocument>(&duplicate).is_err());
    serde_json::from_str::<ErrorDocument>(&duplicate).unwrap_err();
    let mut wrong: serde_json::Value = serde_json::from_str(&text).unwrap();
    wrong["severity"] = "fatal".into();
    assert!(serde_json::from_value::<MapDocument>(wrong).is_err());
}

// REQ-SEH-0005: conversion must use the source snapshot collected by Error::fields.
#[test]
fn foreign_cause_is_rendered_once() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    #[derive(Debug)]
    struct Counted(Arc<AtomicUsize>);
    impl std::fmt::Display for Counted {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            self.0.fetch_add(1, Ordering::Relaxed);
            f.write_str("original failure")
        }
    }
    impl std::error::Error for Counted {}

    let calls = Arc::new(AtomicUsize::new(0));
    let error = sample().with_source(Counted(Arc::clone(&calls)));
    let doc = ErrorDocument::from(&error);
    assert_eq!(doc.cause[0]["message"], "original failure");
    assert_eq!(calls.load(Ordering::Relaxed), 1);
}

// The canonical document can exceed serde_json's default nesting limit.
#[test]
fn deep_details_in_a_nested_error_are_lossless() {
    let field = (0..130).fold(sc_error::Field::Bool(true), |inner, _| {
        sc_error::Field::List(vec![inner])
    });
    let nested = Error::internal("inner").with_field("deep", field);
    let outer = Error::internal("outer").with_source(nested);
    assert_eq!(ErrorDocument::from(&outer).to_json(), outer.to_json());
}
