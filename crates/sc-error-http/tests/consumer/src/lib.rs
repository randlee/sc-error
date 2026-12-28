//! Consumer regression tests live outside the sc-error workspace feature graph.

#[cfg(test)]
mod tests {
    use sc_error::{Error, Field, Finite};
    use sc_error_http::{ErrorDocument, validate_document};

    #[test]
    fn wire_order_and_float_digits_survive_without_global_features() {
        let ratio = 1.308_680_281_960_049_9e-231;
        let error = Error::internal("outer")
            .with_field("zeta", 1_i64)
            .with_field("ratio", Field::Float(Finite::new(ratio).unwrap()))
            .with_field("alpha", 2_i64)
            .with_source(Error::internal("inner").with_field("zeta", 3_i64));
        let text = error.to_json();
        let document: ErrorDocument = serde_json::from_str(&text).unwrap();
        assert_eq!(document.to_json(), text);
        assert_eq!(ErrorDocument::from(&error).to_json(), text);
        let value = serde_json::to_value(&document).unwrap();
        assert_eq!(value["details"]["ratio"].as_f64(), Some(ratio));
    }

    #[test]
    fn documents_serialize_as_plain_maps_in_other_formats_and_wrappers() {
        #[derive(serde::Serialize)]
        struct Flattened<'a> {
            #[serde(flatten)]
            error: &'a ErrorDocument,
        }
        #[derive(serde::Serialize)]
        #[serde(tag = "kind")]
        enum Tagged<'a> {
            Failure(&'a ErrorDocument),
        }
        let document = ErrorDocument::from(&Error::internal("plain map").with_field("zeta", 1_i64));
        let value = serde_json::to_value(&document).unwrap();
        assert_eq!(
            serde_json::to_value(Flattened { error: &document }).unwrap(),
            value
        );
        let mut tagged = value.clone();
        tagged["kind"] = "Failure".into();
        assert_eq!(
            serde_json::to_value(Tagged::Failure(&document)).unwrap(),
            tagged
        );
        let toml: toml::Value = toml::from_str(&toml::to_string(&document).unwrap()).unwrap();
        assert_eq!(toml["details"]["zeta"].as_integer(), Some(1));
    }

    #[test]
    fn depth_128_is_accepted_and_129_rejected_without_disabling_limits() {
        let base = Error::internal("depth").to_json();
        for depth in [128, 129, 100_000] {
            let nested = format!("{}7{}", "[".repeat(depth - 1), "]".repeat(depth - 1));
            let text = base.replace(
                "\"details\":{}",
                &format!("\"details\":{{\"nested\":{nested}}}"),
            );
            if depth == 128 {
                validate_document(&text).unwrap();
                let decoded: ErrorDocument = serde_json::from_str(&text).unwrap();
                assert_eq!(decoded.to_json(), text);
            } else {
                assert_eq!(
                    validate_document(&text).unwrap_err().code(),
                    sc_error::standard::ERR_ARGUMENT
                );
                let error = serde_json::from_str::<ErrorDocument>(&text).unwrap_err();
                assert_eq!(error.classify(), serde_json::error::Category::Data);
                assert!(error.to_string().contains("nesting exceeds 128 containers"));
            }
        }
    }

    #[test]
    fn snapshots_keep_full_failure_controls_floats_and_deep_cause_chains() {
        let mut failures = vec![sc_error::conformance::full_failure()];
        for value in [
            0.1,
            1.5e-7,
            1e21,
            f64::MIN_POSITIVE,
            f64::MAX,
            5e-324,
            1.308_680_281_960_049_9e-231,
        ] {
            failures.push(
                Error::internal("\u{8}\u{c}\u{1f}\n\"\\")
                    .with_field("float", Field::Float(Finite::new(value).unwrap()))
                    .with_source(std::io::Error::from_raw_os_error(2)),
            );
        }
        let mut chain = Error::internal("leaf").with_source(std::io::Error::from_raw_os_error(2));
        for _ in 0..62 {
            chain = Error::internal("parent").with_source(chain);
        }
        failures.push(chain);
        for inner in failures {
            let error = Error::internal("snapshot").with_source(inner);
            let document = ErrorDocument::from(&error);
            assert_eq!(document.to_json(), error.to_json());
            assert_eq!(
                serde_json::from_str::<ErrorDocument>(&document.to_json()).unwrap(),
                document
            );
        }
    }
}
