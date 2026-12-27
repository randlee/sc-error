//! Optional serialization of the canonical error document.

use serde::{Serialize, Serializer};

/// Errors cannot be deserialized because their codes refer to static rows.
///
/// ```compile_fail,E0277
/// let _: sc_error::Error = serde_json::from_str("{}").unwrap();
/// ```
impl Serialize for crate::Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let document = serde_json::value::RawValue::from_string(self.to_json())
            .map_err(serde::ser::Error::custom)?;
        document.serialize(serializer)
    }
}
