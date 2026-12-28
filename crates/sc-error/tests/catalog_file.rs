//! The catalog file format: a serializer to copy, and the sample the schema tests validate.

use serde_json::{Value, json};

/// Serialize the declared rows without changing their declaration order.
fn catalog_value(catalog: &sc_error::Catalog) -> Value {
    json!({
        "schema": "sc-error/catalog/1",
        "crate": catalog.crate_name,
        "version": catalog.version,
        "classes": catalog.classes.iter().zip(catalog.class_descriptions).map(|(class, text)| {
            let mut value = json!({"name": class.name()});
            if !text.is_empty() { value["description"] = json!(text); }
            value
        }).collect::<Vec<_>>(),
        "errors": catalog.errors.iter().map(|entry| {
            let code = entry.code;
            json!({
                "code": code.wire(), "crate": catalog.crate_name, "module": entry.module,
                "class": code.class().name(), "severity": code.severity().as_str(),
                "message": code.message(), "hint": code.hint(), "description": entry.description,
                "placeholders": entry.placeholders.iter().map(|doc| {
                    let mut value = json!({"name": doc.name});
                    if !doc.kind.is_empty() { value["type"] = json!(doc.kind); }
                    if !doc.description.is_empty() { value["description"] = json!(doc.description); }
                    value
                }).collect::<Vec<_>>(),
                "shares_wire": code.shares_wire(),
            })
        }).collect::<Vec<_>>(),
    })
}

#[test]
fn exported_schema_matches_the_packaged_file() {
    assert_eq!(
        sc_error::ERROR_SCHEMA.as_bytes(),
        include_bytes!("../schema/error-1.json")
    );
}

#[test]
fn sc_error_schema_required_keys_match_the_document() {
    let schema: Value = serde_json::from_str(sc_error::ERROR_SCHEMA).unwrap();
    assert_eq!(schema["properties"]["schema"]["const"], "sc-error/1");
    let error = sc_error::Error::argument("format", "json", "xml");
    let text = error.to_json();
    let document: Value = serde_json::from_str(&text).unwrap();
    let required = schema["required"].as_array().unwrap();
    assert_eq!(required.len(), document.as_object().unwrap().len());
    let mut previous = 0;
    for key in required {
        let key = key.as_str().unwrap();
        assert!(document.get(key).is_some(), "{key}");
        let offset = text.find(&format!("\"{key}\":")).unwrap();
        assert!(offset >= previous, "key order: {key}");
        previous = offset;
    }
}

#[test]
fn catalog_value_omits_undocumented_class_and_placeholder_keys() {
    mod plain {
        sc_error::error_codes! {
            classes { PLAIN }
            PLAIN_X(name) => PLAIN, Error, "x {name}", "";
        }
    }
    mod documented {
        sc_error::error_codes! {
            classes { DOC = "d" }
            DOC_X(name: "text" = "n") => DOC, Error, "x {name}", "";
        }
    }
    let plain = catalog_value(&plain::CATALOG);
    assert_eq!(plain["classes"], json!([{"name": "PLAIN"}]));
    assert_eq!(
        plain["errors"][0]["placeholders"],
        json!([{"name": "name"}])
    );
    let documented = catalog_value(&documented::CATALOG);
    assert_eq!(
        documented["classes"],
        json!([{"name": "DOC", "description": "d"}])
    );
    assert_eq!(
        documented["errors"][0]["placeholders"],
        json!([{"name": "name", "type": "text", "description": "n"}])
    );
    assert_eq!(plain::plain_x("a").to_string(), "x a");
    assert_eq!(documented::doc_x("a").to_string(), "x a");
}

mod demo {
    sc_error::error_codes! {
        classes { INPUT = "Inputs a caller supplied." }
        DEMO_INPUT_INVALID(name: "text" = "The input name.") => INPUT, Error,
            "invalid input {name}", "inspect {name}", description = "The named input could not be used.";
        DEMO_INPUT_MISSING(name: "text" = "The input name.") shares DEMO_INPUT_INVALID => INPUT, Error,
            "missing input {name}", "inspect {name}", description = "The named input could not be used.";
        DEMO_RATE_LOW(rate: f64, slot: usize = "Slot that was measured.") wire "DEMO.RATE_LOW" => INPUT, Warning,
            "rate {rate} at slot {slot}", "raise the rate";
    }
}

/// Only the crate name, its version and the module path depend on this test's location.
#[test]
fn the_sample_catalog_is_what_its_rows_produce() {
    let mut actual = catalog_value(&demo::CATALOG);
    actual["crate"] = "demo".into();
    actual["version"] = "0.1.0".into();
    for entry in actual["errors"].as_array_mut().unwrap() {
        entry["crate"] = "demo".into();
        assert_eq!(entry["module"], "catalog_file::demo");
        entry["module"] = "demo::codes".into();
    }
    let sample: Value = serde_json::from_str(include_str!("fixtures/catalog.sample.json")).unwrap();
    assert_eq!(actual, sample);
}

#[test]
fn a_dotted_code_and_typed_values_read_back_from_the_document() {
    let error = demo::demo_rate_low(59.94, 3);
    let document: Value = serde_json::from_str(&error.to_json()).unwrap();
    assert_eq!(document["code"], "DEMO.RATE_LOW");
    assert_eq!(document["details"], json!({"rate": 59.94, "slot": 3}));
    let read = document["code"].as_str().unwrap();
    let declared = demo::ALL.iter().find(|code| code.wire() == read);
    assert_eq!(declared, Some(&demo::DEMO_RATE_LOW));
}
