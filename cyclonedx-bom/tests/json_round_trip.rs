/*
 * This file is part of CycloneDX Rust Cargo.
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 *
 * SPDX-License-Identifier: Apache-2.0
 */

//! Schema-valid JSON documents must survive a read and a write unchanged.
//!
//! Each case is a small document using a field the crate once got wrong.

use cyclonedx_bom::models::bom::{Bom, SpecVersion};
use serde_json::{json, Value};
use test_utils::validate_json_with_schema;

fn spec_version_string(version: SpecVersion) -> &'static str {
    match version {
        SpecVersion::V1_3 => "1.3",
        SpecVersion::V1_4 => "1.4",
        SpecVersion::V1_5 => "1.5",
        SpecVersion::V1_6 => "1.6",
        SpecVersion::V1_7 => "1.7",
    }
}

fn wrap(version: SpecVersion, body: Value) -> Value {
    let mut bom = json!({
        "bomFormat": "CycloneDX",
        "specVersion": spec_version_string(version),
        "version": 1,
    });
    bom.as_object_mut()
        .unwrap()
        .extend(body.as_object().expect("body must be an object").clone());
    bom
}

/// Wraps `body` in a BOM for `version`, then checks that the input is
/// schema-valid, parses, writes back out identically, and is still valid.
#[track_caller]
fn assert_round_trip(version: SpecVersion, body: Value) {
    assert_rewrite(version, body.clone(), body);
}

/// Like [`assert_round_trip`], but the output is expected to be `expected`,
/// for documents the crate normalizes (for example by writing out a schema
/// default).
#[track_caller]
fn assert_rewrite(version: SpecVersion, body: Value, expected: Value) {
    let input = wrap(version, body);
    let expected = wrap(version, expected);

    validate_json_with_schema(&input, version)
        .unwrap_or_else(|e| panic!("test input is not schema-valid for {version}: {e:?}"));

    let bom = Bom::parse_json_value_with_version(input, version)
        .unwrap_or_else(|e| panic!("failed to parse for {version}: {e:?}"));

    let mut output = Vec::new();
    bom.output_as_json(&mut output, version)
        .unwrap_or_else(|e| panic!("failed to write for {version}: {e:?}"));
    let output: Value = serde_json::from_slice(&output).unwrap();

    pretty_assertions::assert_eq!(output, expected, "unexpected output for {version}");
    validate_json_with_schema(&output, version)
        .unwrap_or_else(|e| panic!("output is not schema-valid for {version}: {e:?}"));
}

const V1_5_AND_LATER: [SpecVersion; 3] = [SpecVersion::V1_5, SpecVersion::V1_6, SpecVersion::V1_7];

#[test]
fn composition_bom_ref() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "compositions": [{ "bom-ref": "composition-1", "aggregate": "complete" }]
            }),
        );
    }
}

#[test]
fn model_card_bom_ref() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "machine-learning-model",
                    "name": "model",
                    "modelCard": { "bom-ref": "model-card-1" }
                }]
            }),
        );
    }
}

#[test]
fn model_card_dataset_bom_ref() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "machine-learning-model",
                    "name": "model",
                    "modelCard": {
                        "modelParameters": {
                            "datasets": [{ "bom-ref": "dataset-1", "type": "dataset" }]
                        }
                    }
                }]
            }),
        );
    }
}

#[test]
fn workspace_volume_size_allocated() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "formulation": [{
                    "workflows": [{
                        "bom-ref": "workflow-1",
                        "uid": "workflow-1",
                        "taskTypes": ["build"],
                        "workspaces": [{
                            "bom-ref": "workspace-1",
                            "uid": "workspace-1",
                            "volume": { "mode": "filesystem", "sizeAllocated": "10GB" }
                        }]
                    }]
                }]
            }),
        );
    }
}

#[test]
fn performance_metric_confidence_interval() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "machine-learning-model",
                    "name": "model",
                    "modelCard": {
                        "quantitativeAnalysis": {
                            "performanceMetrics": [{
                                "type": "accuracy",
                                "value": "0.9",
                                "confidenceInterval": { "lowerBound": "0.8", "upperBound": "0.95" }
                            }]
                        }
                    }
                }]
            }),
        );
    }
}

#[test]
fn data_governance_responsible_parties() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "machine-learning-model",
                    "name": "model",
                    "modelCard": {
                        "modelParameters": {
                            "datasets": [{
                                "type": "dataset",
                                "governance": {
                                    "owners": [{ "organization": { "name": "Acme" } }],
                                    "stewards": [{ "contact": { "name": "Jane" } }]
                                }
                            }]
                        }
                    }
                }]
            }),
        );
    }
}
#[test]
fn model_card_dataset_reference() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "machine-learning-model",
                    "name": "model",
                    "modelCard": {
                        "modelParameters": { "datasets": [{ "ref": "training-data" }] }
                    }
                }]
            }),
        );
    }
}

#[test]
fn licensing_with_only_some_fields() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "library",
                    "name": "commercial",
                    "licenses": [{
                        "license": {
                            "name": "Commercial",
                            "licensing": { "altIds": ["acme-eula"] }
                        }
                    }]
                }]
            }),
        );
    }
}

#[test]
fn bom_validation_visits_every_top_level_section() {
    use cyclonedx_bom::validation::Validate;

    let invalid = [
        (
            "metadata lifecycles",
            json!({ "metadata": { "lifecycles": [{ "phase": "bogus" }] } }),
        ),
        (
            "metadata manufacturer",
            json!({ "metadata": { "manufacturer": { "url": ["not a url"] } } }),
        ),
        (
            "formulation",
            json!({ "formulation": [{ "components": [{ "type": "library", "name": "x", "purl": "not a purl" }] }] }),
        ),
        (
            "annotations",
            json!({ "annotations": [{
                "subjects": [], "annotator": { "organization": { "name": "Acme" } },
                "timestamp": "yesterday", "text": "note"
            }] }),
        ),
        (
            "signature",
            json!({ "signature": { "algorithm": "bogus", "value": "abc" } }),
        ),
    ];
    for (section, body) in invalid {
        let version = SpecVersion::V1_6;
        let bom = Bom::parse_json_value_with_version(wrap(version, body), version)
            .unwrap_or_else(|e| panic!("{section} should parse: {e:?}"));
        assert!(
            !bom.validate_version(version).passed(),
            "{section} should be validated"
        );
    }
}

#[test]
fn streebog_hashes() {
    assert_round_trip(
        SpecVersion::V1_7,
        json!({
            "components": [{
                "type": "library",
                "name": "library",
                "hashes": [
                    { "alg": "Streebog-256", "content": "3e7dea7f2384b6c5a3d0e24aaa29c05e89ddd762145030ec22c71a6db8b2c1f4" },
                    { "alg": "Streebog-512", "content": "1b54d01a4af5b9d5cc3d86d68d285462b19abc2475222f35c085122be4ba1ffa00ad30f8767b3a82384c6574f024c311e2a481332b08ef7f41797891c1646f48" }
                ]
            }]
        }),
    );
}

#[test]
fn multi_line_free_text_passes_validation() {
    use cyclonedx_bom::validation::Validate;

    let text = "First line\nSecond line\twith a tab";
    for version in V1_4_AND_LATER {
        let input = wrap(
            version,
            json!({
                "components": [{
                    "type": "library",
                    "name": "library",
                    "description": text,
                    "copyright": text,
                    "pedigree": {
                        "commits": [{ "message": text }],
                        "patches": [{ "type": "backport", "resolves": [{ "type": "defect", "description": text }] }]
                    }
                }],
                "services": [{ "name": "service", "description": text }]
            }),
        );
        validate_json_with_schema(&input, version).expect("input should be schema-valid");
        let bom = Bom::parse_json_value_with_version(input, version).unwrap();
        let result = bom.validate_version(version);
        assert!(result.passed(), "{version}: {result:?}");
    }
}

const V1_4_AND_LATER: [SpecVersion; 4] = [
    SpecVersion::V1_4,
    SpecVersion::V1_5,
    SpecVersion::V1_6,
    SpecVersion::V1_7,
];

#[test]
fn affected_version_without_status_defaults_to_affected() {
    let vulnerability = |status: Option<&str>| {
        let mut version = json!({ "version": "1.0" });
        if let Some(status) = status {
            version["status"] = json!(status);
        }
        json!({
            "vulnerabilities": [{
                "id": "CVE-2021-44228",
                "affects": [{ "ref": "component-1", "versions": [version] }]
            }]
        })
    };
    for version in V1_4_AND_LATER {
        assert_rewrite(
            version,
            vulnerability(None),
            vulnerability(Some("affected")),
        );
    }
}

#[test]
fn bom_without_a_version_defaults_to_one() {
    for version in V1_5_AND_LATER {
        let input =
            json!({ "bomFormat": "CycloneDX", "specVersion": spec_version_string(version) });
        validate_json_with_schema(&input, version).expect("input should be schema-valid");

        let bom = Bom::parse_json_value_with_version(input, version)
            .unwrap_or_else(|e| panic!("failed to parse for {version}: {e:?}"));
        assert_eq!(bom.version, 1);
    }
}

#[test]
fn bom_without_a_version_is_rejected_before_1_5() {
    for version in [SpecVersion::V1_3, SpecVersion::V1_4] {
        let input =
            json!({ "bomFormat": "CycloneDX", "specVersion": spec_version_string(version) });
        assert!(Bom::parse_json_value_with_version(input, version).is_err());
    }
}

#[test]
fn bom_version_zero_is_invalid_from_1_5() {
    use cyclonedx_bom::validation::Validate;

    for version in [
        SpecVersion::V1_3,
        SpecVersion::V1_4,
        SpecVersion::V1_5,
        SpecVersion::V1_6,
        SpecVersion::V1_7,
    ] {
        let mut input = wrap(version, json!({}));
        input["version"] = json!(0);
        let schema_valid = validate_json_with_schema(&input, version).is_ok();
        let bom = Bom::parse_json_value_with_version(input, version).unwrap();
        assert_eq!(
            bom.validate_version(version).passed(),
            schema_valid,
            "{version}"
        );
        assert_eq!(schema_valid, version < SpecVersion::V1_5, "{version}");
    }
}

#[test]
fn component_authors_are_written_as_author_before_1_6() {
    use cyclonedx_bom::validation::Validate;

    let input = wrap(
        SpecVersion::V1_6,
        json!({
            "components": [{
                "type": "library",
                "name": "library",
                "version": "1.0.0",
                "authors": [{ "name": "Alice" }, { "name": "Bob", "email": "bob@example.com" }]
            }]
        }),
    );
    let bom = Bom::parse_json_value_with_version(input, SpecVersion::V1_6).unwrap();
    for version in [SpecVersion::V1_3, SpecVersion::V1_4, SpecVersion::V1_5] {
        assert!(bom.clone().validate_version(version).passed(), "{version}");
        let mut out = Vec::new();
        bom.clone().output_as_json(&mut out, version).unwrap();
        let out: Value = serde_json::from_slice(&out).unwrap();
        validate_json_with_schema(&out, version).unwrap();
        assert!(out["components"][0]["author"].is_string(), "{version}");
    }
}

#[test]
fn environment_variable_property_without_a_value() {
    let formulation = |value: Option<&str>| {
        let mut property = json!({ "name": "ONLY_NAME" });
        if let Some(value) = value {
            property["value"] = json!(value);
        }
        json!({
            "formulation": [{
                "workflows": [{
                    "bom-ref": "workflow-1",
                    "uid": "workflow-1",
                    "taskTypes": ["build"],
                    "inputs": [{ "environmentVars": [property, "RAW"] }]
                }]
            }]
        })
    };
    for version in [SpecVersion::V1_6, SpecVersion::V1_7] {
        assert_rewrite(version, formulation(None), formulation(Some("")));
    }
}

fn workflow_with(inputs: Value, outputs: Value) -> Value {
    json!({
        "formulation": [{
            "workflows": [{
                "bom-ref": "workflow-1",
                "uid": "workflow-1",
                "taskTypes": ["build"],
                "inputs": inputs,
                "outputs": outputs
            }]
        }]
    })
}

#[test]
fn formulation_inputs_and_outputs() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            workflow_with(
                json!([{ "resource": { "ref": "component-1" } }, { "parameters": [{ "name": "level" }] }]),
                json!([{ "data": { "content": "done" } }]),
            ),
        );
    }
}

#[test]
fn formulation_input_or_output_with_several_one_of_arms_is_rejected() {
    let resource = json!({ "ref": "component-1" });
    let data = json!({ "content": "done" });
    for version in V1_5_AND_LATER {
        for (inputs, outputs) in [
            (
                json!([{ "resource": resource, "data": data }]),
                json!([{ "data": data }]),
            ),
            (
                json!([{ "data": data }]),
                json!([{ "resource": resource, "data": data }]),
            ),
            (
                json!([{ "properties": [{ "name": "only" }] }]),
                json!([{ "data": data }]),
            ),
        ] {
            let input = wrap(version, workflow_with(inputs, outputs));
            assert!(
                validate_json_with_schema(&input, version).is_err(),
                "the schema should reject this for {version}"
            );
            assert!(
                Bom::parse_json_value_with_version(input, version).is_err(),
                "an arm would be silently dropped for {version}"
            );
        }
    }
}

fn certificate_with(properties: Value) -> Value {
    json!({
        "components": [{
            "type": "cryptographic-asset",
            "name": "certificate",
            "cryptoProperties": { "assetType": "certificate", "certificateProperties": properties }
        }]
    })
}

#[test]
fn certificate_states_and_extensions() {
    assert_round_trip(
        SpecVersion::V1_7,
        certificate_with(json!({
            "certificateState": [{ "state": "active" }, { "name": "parked", "description": "kept aside" }],
            "certificateExtensions": [
                { "commonExtensionName": "keyUsage", "commonExtensionValue": "digitalSignature" },
                { "customExtensionName": "1.2.3.4", "customExtensionValue": "x" }
            ]
        })),
    );
}

#[test]
fn certificate_state_or_extension_mixing_one_of_arms_is_rejected() {
    for properties in [
        json!({ "certificateState": [{ "state": "active", "name": "parked" }] }),
        json!({ "certificateExtensions": [{
            "commonExtensionName": "keyUsage",
            "commonExtensionValue": "digitalSignature",
            "customExtensionName": "1.2.3.4"
        }] }),
    ] {
        let input = wrap(SpecVersion::V1_7, certificate_with(properties.clone()));
        assert!(
            validate_json_with_schema(&input, SpecVersion::V1_7).is_err(),
            "the schema should reject {properties}"
        );
        assert!(
            Bom::parse_json_value_with_version(input, SpecVersion::V1_7).is_err(),
            "{properties} should be rejected"
        );
    }
}

#[test]
fn evidence_confidence_keeps_full_precision() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "library",
                    "name": "library",
                    "evidence": { "identity": identity_for(version) }
                }]
            }),
        );
    }
}

/// 1.5 has a single identity object, later versions a list of them
fn identity_for(version: SpecVersion) -> Value {
    let identity = json!({
        "field": "purl",
        "confidence": 0.123456789,
        "methods": [{ "technique": "hash-comparison", "confidence": 0.1 }]
    });
    if version == SpecVersion::V1_5 {
        identity
    } else {
        json!([identity])
    }
}

#[test]
fn declaration_scores_keep_full_precision() {
    for version in [SpecVersion::V1_6, SpecVersion::V1_7] {
        assert_round_trip(
            version,
            json!({
                "declarations": {
                    "attestations": [{
                        "map": [{
                            "requirement": "requirement-1",
                            "conformance": { "score": 0.123456789, "rationale": "r" },
                            "confidence": { "score": 0.987654321, "rationale": "r" }
                        }]
                    }]
                }
            }),
        );
    }
}

#[test]
fn empty_depends_on_and_provides_are_kept() {
    for version in [SpecVersion::V1_6, SpecVersion::V1_7] {
        assert_round_trip(
            version,
            json!({
                "components": [
                    { "type": "library", "name": "a", "bom-ref": "a" },
                    { "type": "library", "name": "b", "bom-ref": "b" }
                ],
                "dependencies": [
                    { "ref": "a", "dependsOn": ["b"] },
                    { "ref": "b", "dependsOn": [], "provides": [] }
                ]
            }),
        );
    }
    for version in [SpecVersion::V1_4, SpecVersion::V1_5] {
        assert_round_trip(
            version,
            json!({
                "components": [{ "type": "library", "name": "a", "bom-ref": "a" }],
                "dependencies": [{ "ref": "a", "dependsOn": [] }]
            }),
        );
    }
}

#[test]
fn json_schema_keyword_is_kept() {
    for version in [
        SpecVersion::V1_4,
        SpecVersion::V1_5,
        SpecVersion::V1_6,
        SpecVersion::V1_7,
    ] {
        let url = format!(
            "http://cyclonedx.org/schema/bom-{}.schema.json",
            spec_version_string(version)
        );
        assert_round_trip(version, json!({ "$schema": url }));
    }
    for version in [SpecVersion::V1_6, SpecVersion::V1_7] {
        assert_round_trip(
            version,
            json!({ "$schema": "https://example.com/custom.json" }),
        );
    }
}

#[test]
fn json_schema_keyword_follows_the_written_version() {
    let input = wrap(
        SpecVersion::V1_7,
        json!({ "$schema": "http://cyclonedx.org/schema/bom-1.7.schema.json" }),
    );
    let bom = Bom::parse_json_value_with_version(input, SpecVersion::V1_7).unwrap();
    for (version, expected) in [
        (SpecVersion::V1_3, None),
        (
            SpecVersion::V1_5,
            Some("http://cyclonedx.org/schema/bom-1.5.schema.json"),
        ),
        (
            SpecVersion::V1_6,
            Some("http://cyclonedx.org/schema/bom-1.6.schema.json"),
        ),
    ] {
        let mut out = Vec::new();
        bom.clone().output_as_json(&mut out, version).unwrap();
        let out: Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(
            out.get("$schema").and_then(Value::as_str),
            expected,
            "{version}"
        );
        validate_json_with_schema(&out, version).unwrap();
    }
}

#[test]
fn volume_without_mode_is_written_without_mode() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "formulation": [{
                    "bom-ref": "formula",
                    "workflows": [{
                        "bom-ref": "workflow",
                        "uid": "workflow",
                        "taskTypes": ["build"],
                        "workspaces": [
                            { "bom-ref": "ws-1", "uid": "ws-1", "volume": { "name": "no-mode" } },
                            { "bom-ref": "ws-2", "uid": "ws-2", "volume": { "name": "block", "mode": "block" } }
                        ]
                    }]
                }]
            }),
        );
    }
}

#[test]
fn deprecated_single_identity_object_is_written_as_a_list() {
    let identity = json!({ "field": "purl", "confidence": 1.0 });
    for version in [SpecVersion::V1_6, SpecVersion::V1_7] {
        let component = |identity: Value| {
            json!({
                "components": [{
                    "type": "library",
                    "name": "library",
                    "evidence": { "identity": identity }
                }]
            })
        };
        assert_rewrite(
            version,
            component(identity.clone()),
            component(json!([identity.clone()])),
        );
    }
}

#[test]
fn evidence_callstack_without_frames() {
    let component = |callstack: Value| {
        json!({
            "components": [{
                "type": "library",
                "name": "library",
                "evidence": { "callstack": callstack }
            }]
        })
    };
    for version in V1_5_AND_LATER {
        assert_rewrite(
            version,
            component(json!({})),
            component(json!({ "frames": [] })),
        );
    }
}

#[test]
fn evidence_identity_omnibor_id_and_swhid() {
    use cyclonedx_bom::validation::Validate;

    for version in [SpecVersion::V1_6, SpecVersion::V1_7] {
        let body = json!({
            "components": [{
                "type": "library",
                "name": "library",
                "evidence": {
                    "identity": [
                        { "field": "omniborId", "confidence": 0.5 },
                        { "field": "swhid", "confidence": 0.5 }
                    ]
                }
            }]
        });
        assert_round_trip(version, body.clone());

        let bom = Bom::parse_json_value_with_version(wrap(version, body), version).unwrap();
        assert!(bom.validate_version(version).passed());
    }
}

#[test]
fn service_data_flows() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "services": [{
                    "name": "stock",
                    "data": [{
                        "flow": "inbound",
                        "classification": "PII",
                        "name": "Consumer to Stock Service",
                        "description": "Traffic to and from the stock service",
                        "governance": { "owners": [{ "organization": { "name": "Acme" } }] },
                        "source": ["https://0.0.0.0"],
                        "destination": ["https://0.0.0.0"]
                    }]
                }]
            }),
        );
    }
}

#[test]
fn license_choice_with_both_license_and_expression_is_rejected() {
    for version in [
        SpecVersion::V1_3,
        SpecVersion::V1_4,
        SpecVersion::V1_5,
        SpecVersion::V1_6,
        SpecVersion::V1_7,
    ] {
        let input = wrap(
            version,
            json!({
                "components": [{
                    "type": "library",
                    "name": "library",
                    "licenses": [{ "license": { "id": "MIT" }, "expression": "Apache-2.0" }]
                }]
            }),
        );
        assert!(
            validate_json_with_schema(&input, version).is_err(),
            "the schema should reject this for {version}"
        );
        assert!(
            Bom::parse_json_value_with_version(input, version).is_err(),
            "the license would be silently dropped for {version}"
        );
    }
}

fn vulnerability_affecting(versions: Value) -> Value {
    json!({
        "vulnerabilities": [{
            "id": "CVE-2021-44228",
            "affects": [{ "ref": "component-1", "versions": versions }]
        }]
    })
}

#[test]
fn affected_versions_and_ranges() {
    for version in V1_4_AND_LATER {
        assert_round_trip(
            version,
            vulnerability_affecting(json!([
                { "version": "2.14.1", "status": "affected" },
                { "range": "vers:maven/>=2.0.0|<2.15.0", "status": "unaffected" }
            ])),
        );
    }
}

#[test]
fn affected_version_with_both_or_neither_version_and_range_is_rejected() {
    for version in V1_4_AND_LATER {
        for entry in [
            json!({ "version": "2.14.1", "range": "vers:maven/<2.15.0" }),
            json!({ "status": "affected" }),
        ] {
            let input = wrap(version, vulnerability_affecting(json!([entry])));
            assert!(
                validate_json_with_schema(&input, version).is_err(),
                "the schema should reject {entry} for {version}"
            );
            assert!(
                Bom::parse_json_value_with_version(input, version).is_err(),
                "{entry} should be rejected for {version}"
            );
        }
    }
}

#[test]
fn rating_score_keeps_full_precision() {
    for version in V1_4_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "vulnerabilities": [{
                    "id": "CVE-2021-44228",
                    "ratings": [{ "score": 8.123456789, "method": "other" }, { "score": 9.8 }]
                }]
            }),
        );
    }
}

#[test]
fn tools_object_is_written_as_a_legacy_list_before_1_5() {
    let input = wrap(
        SpecVersion::V1_5,
        json!({
            "metadata": {
                "tools": {
                    "components": [{
                        "type": "application",
                        "name": "cargo-cyclonedx",
                        "version": "0.5.0",
                        "supplier": { "name": "CycloneDX" },
                        "hashes": [{ "alg": "SHA-256", "content": "08f9a6b5c2a1e5e4c3d2b1a0f9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0" }],
                        "externalReferences": [{ "type": "website", "url": "https://cyclonedx.org" }]
                    }],
                    "services": [{ "name": "sbom-service", "version": "1", "provider": { "name": "Acme" } }]
                }
            }
        }),
    );
    let bom = Bom::parse_json_value_with_version(input, SpecVersion::V1_5).unwrap();

    for version in [SpecVersion::V1_3, SpecVersion::V1_4] {
        let mut output = Vec::new();
        bom.clone().output_as_json(&mut output, version).unwrap();
        let output: Value = serde_json::from_slice(&output).unwrap();

        let mut tool = json!({
            "vendor": "CycloneDX",
            "name": "cargo-cyclonedx",
            "version": "0.5.0",
            "hashes": [{ "alg": "SHA-256", "content": "08f9a6b5c2a1e5e4c3d2b1a0f9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0" }]
        });
        let service_tool = json!({ "vendor": "Acme", "name": "sbom-service", "version": "1" });
        if version == SpecVersion::V1_4 {
            tool["externalReferences"] =
                json!([{ "type": "website", "url": "https://cyclonedx.org" }]);
        }
        pretty_assertions::assert_eq!(
            output["metadata"]["tools"],
            json!([tool, service_tool]),
            "{version}"
        );
        validate_json_with_schema(&output, version)
            .unwrap_or_else(|e| panic!("output is not schema-valid for {version}: {e:?}"));
    }
}
#[test]
fn component_data_is_a_list() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "data",
                    "name": "training data",
                    "data": [
                        { "type": "dataset", "name": "first" },
                        { "type": "configuration", "name": "second" }
                    ]
                }]
            }),
        );
    }
}

#[test]
fn component_data_sensitive_data_is_a_list() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "data",
                    "name": "customer records",
                    "data": [{ "type": "dataset", "sensitiveData": ["PII", "PHI"] }]
                }]
            }),
        );
    }
}

fn example_release_notes() -> Value {
    json!({
        "type": "major",
        "title": "My new release",
        "featuredImage": "https://example.com/featured.png",
        "socialImage": "https://example.com/social.png",
        "description": "This release is great",
        "timestamp": "2021-01-01T00:00:00Z",
        "aliases": ["First release"],
        "tags": ["beta"],
        "resolves": [{
            "type": "security",
            "id": "CVE-2021-44228",
            "name": "Log4Shell",
            "source": { "name": "NVD", "url": "https://nvd.nist.gov/vuln/detail/CVE-2021-44228" },
            "references": ["https://logging.apache.org/log4j/2.x/security.html"]
        }],
        "notes": [{
            "locale": "en-US",
            "text": { "contentType": "text/plain", "content": "Some notes" }
        }],
        "properties": [{ "name": "foo", "value": "bar" }]
    })
}

#[test]
fn component_release_notes() {
    for version in V1_4_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "library",
                    "name": "library",
                    "releaseNotes": example_release_notes()
                }]
            }),
        );
    }
}

#[test]
fn service_release_notes() {
    for version in V1_4_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "services": [{ "name": "service", "releaseNotes": example_release_notes() }]
            }),
        );
    }
}

#[test]
fn jsf_signer_fields() {
    let signer = json!({
        "algorithm": "ES256",
        "keyId": "example.com:p256",
        "publicKey": { "kty": "EC", "crv": "P-256", "x": "6BKxpty8cI", "y": "mCbcvUzm44j3Lt2b5BPyQloQ91tf2D2V-gzeUxWaUdg" },
        "certificatePath": ["MIIB-TCCAVigAwIBAgIGAWFcc4YkMAwGCCqGSM49BAMEBQAw"],
        "excludes": ["notSigned"],
        "value": "ybT1qz5zHNi4Ndc6y7Zhamuf51IqXkPkZwjH1XcC-KSuBiaQplTw6Jasf2MbCLg3CF7PAdnMO__WSLwvI5r2jA"
    });
    for version in V1_4_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{ "type": "library", "name": "single", "signature": signer.clone() }],
                "services": [{ "name": "signers", "signature": { "signers": [signer.clone()] } }],
                "signature": { "chain": [signer.clone()] }
            }),
        );
    }
}

#[test]
fn organizational_entity_address() {
    let entity = json!({
        "name": "Acme Inc",
        "address": {
            "bom-ref": "acme-hq",
            "country": "US",
            "region": "Texas",
            "locality": "Austin",
            "postOfficeBoxNumber": "901",
            "postalCode": "78758",
            "streetAddress": "100 Main Street"
        },
        "url": ["https://example.com"]
    });
    for version in [SpecVersion::V1_6, SpecVersion::V1_7] {
        assert_round_trip(
            version,
            json!({
                "metadata": { "manufacturer": entity.clone() },
                "components": [{ "type": "library", "name": "library", "supplier": entity.clone() }]
            }),
        );
    }
}

#[test]
fn property_without_value_is_written_without_value() {
    for version in [SpecVersion::V1_6, SpecVersion::V1_7] {
        assert_round_trip(
            version,
            json!({
                "properties": [
                    { "name": "flag" },
                    { "name": "empty", "value": "" },
                    { "name": "set", "value": "x" }
                ]
            }),
        );
    }
}
