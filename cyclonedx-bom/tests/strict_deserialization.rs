//! Checks that the `strict-deserialization` feature is active for this crate's
//! tests (it is enabled through a dev-dependency of the crate on itself), so that the
//! JSON specification tests reject fields the crate does not model.

use cyclonedx_bom::models::bom::{Bom, SpecVersion};

#[test]
fn strict_deserialization_is_enabled_for_tests() {
    const {
        assert!(
            cfg!(feature = "strict-deserialization"),
            "the strict-deserialization feature should be enabled for tests"
        );
    }
}

#[cfg(feature = "strict-deserialization")]
mod strict {
    use super::*;

    fn parse(value: serde_json::Value) -> Result<Bom, String> {
        Bom::parse_json_value_with_version(value, SpecVersion::V1_5).map_err(|e| format!("{e:?}"))
    }

    #[test]
    fn unknown_top_level_field_is_rejected() {
        let err = parse(serde_json::json!({
            "bomFormat": "CycloneDX",
            "specVersion": "1.5",
            "version": 1,
            "notAField": true
        }))
        .expect_err("unknown field should be rejected");
        assert!(err.contains("unknown field `notAField`"), "{err}");
    }

    #[test]
    fn unknown_nested_field_is_rejected() {
        let err = parse(serde_json::json!({
            "bomFormat": "CycloneDX",
            "specVersion": "1.5",
            "version": 1,
            "components": [{ "type": "library", "name": "x", "notAField": true }]
        }))
        .expect_err("unknown field should be rejected");
        assert!(err.contains("unknown field `notAField`"), "{err}");
    }

    #[test]
    fn json_schema_keyword_is_accepted() {
        parse(serde_json::json!({
            "$schema": "http://cyclonedx.org/schema/bom-1.5.schema.json",
            "bomFormat": "CycloneDX",
            "specVersion": "1.5",
            "version": 1
        }))
        .expect("$schema should be accepted");
    }
}
