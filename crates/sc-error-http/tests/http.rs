use sc_error::{Error, error_codes, standard};
use sc_error_http::{
    DEFAULT_STATUS, StatusTable, response, status, status_for_class, status_for_class_or, status_or,
};

mod codes {
    use super::error_codes;
    error_codes! {
        classes { CONFLICT = "c", NOT_FOUND = "n" }
        CLASH wire "T.CLASH" => CONFLICT, Error, "clash", "Retry.";
        MISSING wire "T.MISSING" => NOT_FOUND, Error, "missing", "Look.";
    }
}

static TABLE: &StatusTable = &[(codes::CONFLICT, 409), (codes::NOT_FOUND, 404)];

// REQ-SEH-0002: exact defaults and caller-table precedence.
#[test]
fn defaults_and_first_match_are_explicit() {
    assert_eq!(
        DEFAULT_STATUS,
        &[
            (standard::ARGUMENT, 400),
            (standard::USAGE, 400),
            (standard::IO, 500),
            (standard::INTERNAL, 500),
        ]
    );
    assert_eq!(
        status(
            &Error::io(std::path::Path::new("x"), std::io::Error::other("failure")),
            DEFAULT_STATUS
        ),
        500
    );
    assert_eq!(status(&codes::clash(), &[]), 500);
    assert_eq!(
        status(
            &codes::clash(),
            &[(codes::CONFLICT, 409), (codes::CONFLICT, 400)]
        ),
        409
    );
}

// REQ-SEH-0007: caller defaults apply only when there is no matching row.
#[test]
fn caller_default_preserves_mapped_statuses() {
    let unmapped = Error::usage("missing argument");
    assert_eq!(status_or(&unmapped, TABLE, 503), 503);
    assert_eq!(status_for_class_or(standard::USAGE.name(), TABLE, 503), 503);
    assert_eq!(status_or(&codes::clash(), TABLE, 503), 409);
    assert_eq!(status_for_class_or("NOT_FOUND", TABLE, 503), 404);
    assert_eq!(status_or(&unmapped, &[], 422), 422);
    assert_eq!(status(&unmapped, TABLE), 500);
    assert_eq!(status_for_class(standard::USAGE.name(), TABLE), 500);
}

// REQ-SEH-0003: invalid caller input cannot prevent rendering the wire body.
#[test]
fn invalid_status_uses_internal_server_error_without_changing_body() {
    let error = codes::clash();
    let reply = response(&error, &[(codes::CONFLICT, 0)]);
    assert_eq!(reply.status(), 500);
    assert_eq!(reply.body(), &error.to_json());
}

// REQ-SEH-0002, REQ-SEH-0003: status mapping and exact wire response.
#[test]
fn status_from_class() {
    assert_eq!(status(&Error::argument("a", "b", "c"), DEFAULT_STATUS), 400);
    assert_eq!(status(&Error::usage("x"), DEFAULT_STATUS), 400);
    assert_eq!(status(&Error::internal("x"), DEFAULT_STATUS), 500);
    assert_eq!(
        status(&codes::clash(), DEFAULT_STATUS),
        500,
        "missing class"
    );
    assert_eq!(status(&codes::clash(), TABLE), 409);
    assert_eq!(status_for_class("NOT_FOUND", TABLE), 404);
    assert_eq!(status_for_class(standard::ARGUMENT.name(), TABLE), 500);
}

// REQ-SEH-0002, REQ-SEH-0003: status mapping and exact wire response.
#[test]
fn response_body_is_to_json() {
    let error = codes::missing();
    let response = response(&error, TABLE);
    assert_eq!(response.status(), 404);
    assert_eq!(response.headers()["content-type"], "application/json");
    assert_eq!(response.body(), &error.to_json());
}

#[cfg(feature = "axum")]
// REQ-SEH-0004: optional axum adapter preserves the same response.
#[tokio::test]
async fn axum_wrapper_renders_the_same_response() {
    use axum::response::IntoResponse;
    let error = codes::clash();
    let json = error.to_json();
    let reply = sc_error_http::HttpError::with_table(error, TABLE).into_response();
    assert_eq!(reply.status(), 409);
    assert_eq!(reply.headers()["content-type"], "application/json");
    let bytes = axum::body::to_bytes(reply.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(bytes, json.as_bytes());
    let default = sc_error_http::HttpError::from(Error::usage("u")).into_response();
    assert_eq!(default.status(), 400);
}
