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

//! The XSD uses `xs:choice` where the JSON schema uses `oneOf`.
//! These tests check that the XML readers reject a document that has more than one choice,
//! instead of keeping one of them and dropping the others.

use cyclonedx_bom::models::bom::{Bom, SpecVersion};
use serde_json::{json, Value};

fn spec_version_string(version: SpecVersion) -> &'static str {
    match version {
        SpecVersion::V1_3 => "1.3",
        SpecVersion::V1_4 => "1.4",
        SpecVersion::V1_5 => "1.5",
        SpecVersion::V1_6 => "1.6",
        SpecVersion::V1_7 => "1.7",
    }
}

/// Writes a BOM with `body` as XML
fn xml_of(version: SpecVersion, mut body: Value) -> String {
    body["bomFormat"] = json!("CycloneDX");
    body["specVersion"] = json!(spec_version_string(version));
    body["version"] = json!(1);
    let bom = Bom::parse_json_value_with_version(body, version).unwrap();
    let mut output = Vec::new();
    bom.output_as_xml(&mut output, version).unwrap();
    String::from_utf8(output).unwrap()
}

/// Reads `xml` as is, and again with `extra` inserted after the only occurrence of `after`
fn assert_insertion_is_rejected(version: SpecVersion, xml: &str, after: &str, extra: &str) {
    assert_eq!(xml.matches(after).count(), 1, "{after} in {xml}");
    Bom::parse_from_xml_with_version(xml.as_bytes(), version)
        .unwrap_or_else(|e| panic!("the unchanged XML should parse for {version}: {e}"));
    let mixed = xml.replace(after, &format!("{after}{extra}"));
    assert!(
        Bom::parse_from_xml_with_version(mixed.as_bytes(), version).is_err(),
        "{version} should reject {mixed}"
    );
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
fn certificate_state_mixing_choices_is_rejected() {
    let version = SpecVersion::V1_7;
    let predefined = xml_of(
        version,
        certificate_with(json!({ "certificateState": [{ "state": "active" }] })),
    );
    assert_insertion_is_rejected(
        version,
        &predefined,
        "<state>active</state>",
        "<name>custom</name>",
    );
    assert_insertion_is_rejected(
        version,
        &predefined,
        "<state>active</state>",
        "<description>custom</description>",
    );
    let custom = xml_of(
        version,
        certificate_with(json!({ "certificateState": [{ "name": "custom" }] })),
    );
    assert_insertion_is_rejected(
        version,
        &custom,
        "<name>custom</name>",
        "<state>active</state>",
    );
}

#[test]
fn certificate_extension_mixing_choices_is_rejected() {
    let version = SpecVersion::V1_7;
    let common = xml_of(
        version,
        certificate_with(json!({
            "certificateExtensions": [{ "commonExtensionName": "keyUsage", "commonExtensionValue": "digitalSignature" }]
        })),
    );
    assert_insertion_is_rejected(
        version,
        &common,
        "<commonExtensionValue>digitalSignature</commonExtensionValue>",
        "<customExtensionName>custom</customExtensionName>",
    );
    let custom = xml_of(
        version,
        certificate_with(json!({
            "certificateExtensions": [{ "customExtensionName": "custom", "customExtensionValue": "value" }]
        })),
    );
    assert_insertion_is_rejected(
        version,
        &custom,
        "<customExtensionValue>value</customExtensionValue>",
        "<commonExtensionValue>digitalSignature</commonExtensionValue>",
    );
}

const V1_5_AND_LATER: [SpecVersion; 3] = [SpecVersion::V1_5, SpecVersion::V1_6, SpecVersion::V1_7];

fn workflow_with(io: Value) -> Value {
    let mut workflow =
        json!({ "bom-ref": "workflow-1", "uid": "workflow-1", "taskTypes": ["build"] });
    workflow
        .as_object_mut()
        .unwrap()
        .extend(io.as_object().unwrap().clone());
    json!({ "formulation": [{ "workflows": [workflow] }] })
}

#[test]
fn formulation_input_parameters_are_read_from_xml() {
    let inputs = json!([{ "parameters": [{ "name": "level", "value": "3" }] }]);
    for version in V1_5_AND_LATER {
        let xml = xml_of(version, workflow_with(json!({ "inputs": inputs })));
        let bom = Bom::parse_from_xml_with_version(xml.as_bytes(), version)
            .unwrap_or_else(|e| panic!("{version}: {e}"));
        let mut output = Vec::new();
        bom.output_as_json(&mut output, version).unwrap();
        let output: Value = serde_json::from_slice(&output).unwrap();
        assert_eq!(
            output["formulation"][0]["workflows"][0]["inputs"], inputs,
            "{version}"
        );
    }
}

#[test]
fn formulation_input_or_output_with_several_choices_is_rejected() {
    let resource = json!({ "resource": { "ref": "component-1" } });
    for version in V1_5_AND_LATER {
        for key in ["inputs", "outputs"] {
            let xml = xml_of(version, workflow_with(json!({ key: [resource] })));
            assert_insertion_is_rejected(version, &xml, "</resource>", "<data>text</data>");
        }
        let xml = xml_of(
            version,
            workflow_with(json!({ "inputs": [{ "parameters": [{ "name": "level" }] }] })),
        );
        assert_insertion_is_rejected(
            version,
            &xml,
            "</parameters>",
            "<resource><ref>component-1</ref></resource>",
        );
    }
}
