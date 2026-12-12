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

//! `modelCard.considerations` must survive a read and a write in JSON and XML.
//!
//! The fixtures are the upstream specification's `valid-machine-learning-*` examples, with the
//! large base64 images shortened.

use cyclonedx_bom::models::{
    bom::{Bom, SpecVersion},
    modelcard::{
        Co2Measure, Considerations, EnergyActivity, EnergyConsumption, EnergyMeasure,
        EnergyProvider, EnergySource, EnvironmentalConsiderations,
    },
    organization::OrganizationalEntity,
};
use cyclonedx_bom::validation::Validate;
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

fn fixture_path(version: SpecVersion, name: &str, extension: &str) -> String {
    let version = spec_version_string(version);
    format!(
        "{}/tests/spec/{version}/{name}-{version}.{extension}",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn read_json_fixture(version: SpecVersion, name: &str) -> Value {
    let path = fixture_path(version, name, "json");
    let file = std::fs::File::open(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut value: Value = serde_json::from_reader(file).unwrap();
    // The crate does not keep `$schema`, it is not part of the BOM itself.
    value.as_object_mut().unwrap().remove("$schema");
    value
}

fn read_xml_fixture(version: SpecVersion, name: &str) -> Bom {
    let path = fixture_path(version, name, "xml");
    let file = std::fs::File::open(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    Bom::parse_from_xml_with_version(file, version)
        .unwrap_or_else(|e| panic!("failed to parse {path}: {e:?}"))
}

/// Checks that `input` is schema-valid, parses, writes back out identically, and is still
/// valid. Returns the parsed BOM.
#[track_caller]
fn assert_json_round_trip(version: SpecVersion, input: Value) -> Bom {
    validate_json_with_schema(&input, version)
        .unwrap_or_else(|e| panic!("test input is not schema-valid for {version}: {e:?}"));

    let bom = Bom::parse_json_value_with_version(input.clone(), version)
        .unwrap_or_else(|e| panic!("failed to parse for {version}: {e:?}"));

    let mut output = Vec::new();
    bom.clone()
        .output_as_json(&mut output, version)
        .unwrap_or_else(|e| panic!("failed to write for {version}: {e:?}"));
    let output: Value = serde_json::from_slice(&output).unwrap();

    pretty_assertions::assert_eq!(output, input, "unexpected output for {version}");
    validate_json_with_schema(&output, version)
        .unwrap_or_else(|e| panic!("output is not schema-valid for {version}: {e:?}"));
    bom
}

/// Writes `bom` as XML, reads it back, and checks nothing changed.
#[track_caller]
fn assert_xml_round_trip(version: SpecVersion, bom: &Bom) {
    let mut output = Vec::new();
    bom.clone()
        .output_as_xml(&mut output, version)
        .unwrap_or_else(|e| panic!("failed to write XML for {version}: {e:?}"));
    let reread = Bom::parse_from_xml_with_version(output.as_slice(), version)
        .unwrap_or_else(|e| panic!("failed to read written XML for {version}: {e:?}"));
    pretty_assertions::assert_eq!(&reread, bom, "XML round trip changed the BOM for {version}");
}

fn considerations(bom: &Bom) -> &Considerations {
    bom.components.as_ref().unwrap().0[0]
        .model_card
        .as_ref()
        .unwrap()
        .considerations
        .as_ref()
        .unwrap()
}

/// The crate does not model `organizationalEntity.address` (added in 1.6) yet, so it is
/// removed from the input before comparing.
fn remove_organization_addresses(value: &mut Value) {
    match value {
        Value::Object(map) => {
            if let Some(Value::Object(organization)) = map.get_mut("organization") {
                organization.remove("address");
            }
            map.values_mut().for_each(remove_organization_addresses);
        }
        Value::Array(items) => items.iter_mut().for_each(remove_organization_addresses),
        _ => {}
    }
}

const V1_5_AND_LATER: [SpecVersion; 3] = [SpecVersion::V1_5, SpecVersion::V1_6, SpecVersion::V1_7];
const V1_6_AND_LATER: [SpecVersion; 2] = [SpecVersion::V1_6, SpecVersion::V1_7];

#[test]
fn machine_learning_fixture_round_trips_in_json() {
    for version in V1_5_AND_LATER {
        let input = read_json_fixture(version, "valid-machine-learning");
        let bom = assert_json_round_trip(version, input);
        assert!(bom.validate_version(version).passed());
    }
}

#[test]
fn machine_learning_fixture_reads_the_same_from_xml_and_json() {
    for version in V1_5_AND_LATER {
        let from_json = Bom::parse_json_value_with_version(
            read_json_fixture(version, "valid-machine-learning"),
            version,
        )
        .unwrap();
        let from_xml = read_xml_fixture(version, "valid-machine-learning");

        // The upstream XML and JSON examples do not hold quite the same text (one technical
        // limitation is shorter in XML), so compare the shape rather than the content.
        let shape = |c: &Considerations| {
            [
                c.users.as_ref().map(Vec::len),
                c.use_cases.as_ref().map(Vec::len),
                c.technical_limitations.as_ref().map(Vec::len),
                c.performance_tradeoffs.as_ref().map(Vec::len),
                c.ethical_considerations.as_ref().map(Vec::len),
                c.fairness_assessments.as_ref().map(Vec::len),
            ]
        };
        let expected = considerations(&from_json);
        assert!(shape(expected).iter().all(Option::is_some), "{version}");
        assert_eq!(
            shape(considerations(&from_xml)),
            shape(expected),
            "{version}"
        );
        assert_eq!(
            considerations(&from_xml).fairness_assessments,
            expected.fairness_assessments,
            "{version}"
        );

        let model_card = |bom: &Bom| bom.components.as_ref().unwrap().0[0].model_card.clone();
        pretty_assertions::assert_eq!(
            model_card(&from_xml).unwrap().properties,
            model_card(&from_json).unwrap().properties,
            "{version}"
        );

        assert_xml_round_trip(version, &from_xml);
    }
}

#[test]
fn environmental_considerations_fixture_round_trips_in_json() {
    for version in V1_6_AND_LATER {
        let mut input = read_json_fixture(version, "valid-machine-learning-considerations-env");
        remove_organization_addresses(&mut input);
        let bom = assert_json_round_trip(version, input);
        assert!(bom.validate_version(version).passed());

        let environmental = considerations(&bom)
            .environmental_considerations
            .as_ref()
            .unwrap();
        let consumption = &environmental.energy_consumptions.as_ref().unwrap()[0];
        assert_eq!(consumption.activity, EnergyActivity::Training);
        assert_eq!(
            consumption.energy_providers[0].energy_source,
            EnergySource::NaturalGas
        );
        assert_eq!(
            consumption.co2_cost_equivalent,
            Some(Co2Measure::tonnes_co2_equivalent(31.22))
        );
    }
}

#[test]
fn environmental_considerations_fixture_reads_the_same_from_xml_and_json() {
    for version in V1_6_AND_LATER {
        let from_json = Bom::parse_json_value_with_version(
            read_json_fixture(version, "valid-machine-learning-considerations-env"),
            version,
        )
        .unwrap();
        let from_xml = read_xml_fixture(version, "valid-machine-learning-considerations-env");

        pretty_assertions::assert_eq!(
            considerations(&from_xml),
            considerations(&from_json),
            "{version}"
        );
        assert!(from_xml.validate_version(version).passed());
        assert_xml_round_trip(version, &from_xml);
    }
}

fn energy_consumption(body: Value) -> Value {
    json!({
        "components": [{
            "type": "machine-learning-model",
            "name": "model",
            "modelCard": {
                "considerations": {
                    "environmentalConsiderations": {
                        "energyConsumptions": [body],
                        "properties": [{ "name": "scope", "value": "all" }]
                    }
                }
            }
        }]
    })
}

#[test]
fn every_energy_consumption_field_round_trips() {
    let body = energy_consumption(json!({
        "activity": "fine-tuning",
        "energyProviders": [
            {
                "bom-ref": "provider-1",
                "description": "On-site wind farm",
                "organization": { "name": "Acme Power", "url": ["https://example.com"] },
                "energySource": "wind",
                "energyProvided": { "value": 1200, "unit": "kWh" },
                "externalReferences": [{ "type": "website", "url": "https://example.com/wind" }]
            },
            {
                "organization": { "name": "Grid" },
                "energySource": "unknown",
                "energyProvided": { "value": 0.25, "unit": "kWh" }
            }
        ],
        "activityEnergyCost": { "value": 1200.25, "unit": "kWh" },
        "co2CostEquivalent": { "value": 0.5, "unit": "tCO2eq" },
        "co2CostOffset": { "value": 0, "unit": "tCO2eq" },
        "properties": [{ "name": "region", "value": "eu-north" }]
    }));
    for version in V1_6_AND_LATER {
        let bom = assert_json_round_trip(version, wrap(version, body.clone()));
        assert!(bom.validate_version(version).passed());
        assert_xml_round_trip(version, &bom);
    }
}

#[test]
fn every_1_5_considerations_field_round_trips() {
    let body = json!({
        "components": [{
            "type": "machine-learning-model",
            "name": "model",
            "modelCard": {
                "considerations": {
                    "users": ["Researchers", "Artists"],
                    "useCases": ["Image generation"],
                    "technicalLimitations": ["Low resolution"],
                    "performanceTradeoffs": ["Speed over quality"],
                    "ethicalConsiderations": [
                        { "name": "Bias", "mitigationStrategy": "Curated data" },
                        { "name": "Misuse" }
                    ],
                    "fairnessAssessments": [
                        { "groupAtRisk": "Minorities", "harms": "Stereotyping" },
                        {}
                    ]
                }
            }
        }]
    });
    for version in V1_5_AND_LATER {
        let bom = assert_json_round_trip(version, wrap(version, body.clone()));
        assert_xml_round_trip(version, &bom);
    }
}

fn model_with(considerations: Considerations) -> Bom {
    let input = wrap(
        SpecVersion::V1_6,
        json!({
            "components": [{ "type": "machine-learning-model", "name": "model", "modelCard": {} }]
        }),
    );
    let mut bom = Bom::parse_json_value_with_version(input, SpecVersion::V1_6).unwrap();
    bom.components.as_mut().unwrap().0[0]
        .model_card
        .as_mut()
        .unwrap()
        .considerations = Some(considerations);
    bom
}

fn example_environmental_considerations() -> EnvironmentalConsiderations {
    EnvironmentalConsiderations {
        energy_consumptions: Some(vec![EnergyConsumption {
            activity: EnergyActivity::Inference,
            energy_providers: vec![EnergyProvider {
                bom_ref: None,
                description: None,
                organization: OrganizationalEntity::new("Grid"),
                energy_source: EnergySource::Solar,
                energy_provided: EnergyMeasure::kilowatt_hours(2.0),
                external_references: None,
            }],
            activity_energy_cost: EnergyMeasure::kilowatt_hours(2.0),
            co2_cost_equivalent: None,
            co2_cost_offset: None,
            properties: None,
        }]),
        properties: None,
    }
}

#[test]
fn environmental_considerations_are_not_valid_before_1_6() {
    let bom = model_with(Considerations {
        users: Some(vec!["Researchers".to_string()]),
        environmental_considerations: Some(example_environmental_considerations()),
        ..Default::default()
    });
    assert!(bom.validate_version(SpecVersion::V1_6).passed());
    assert!(!bom.validate_version(SpecVersion::V1_5).passed());
}

#[test]
fn environmental_considerations_are_not_written_for_1_5() {
    let bom = model_with(Considerations {
        users: Some(vec!["Researchers".to_string()]),
        environmental_considerations: Some(example_environmental_considerations()),
        ..Default::default()
    });

    let mut output = Vec::new();
    bom.clone()
        .output_as_json(&mut output, SpecVersion::V1_5)
        .unwrap();
    let output: Value = serde_json::from_slice(&output).unwrap();
    let considerations = &output["components"][0]["modelCard"]["considerations"];
    assert_eq!(considerations, &json!({ "users": ["Researchers"] }));
    validate_json_with_schema(&output, SpecVersion::V1_5).unwrap();

    let mut output = Vec::new();
    bom.output_as_xml(&mut output, SpecVersion::V1_5).unwrap();
    let output = String::from_utf8(output).unwrap();
    assert!(output.contains("<user>Researchers</user>"));
    assert!(!output.contains("environmentalConsiderations"));
}

#[test]
fn unknown_energy_values_fail_validation() {
    let body = |activity: &str, source: &str, unit: &str| {
        energy_consumption(json!({
            "activity": activity,
            "energyProviders": [{
                "organization": { "name": "Grid" },
                "energySource": source,
                "energyProvided": { "value": 1, "unit": unit }
            }],
            "activityEnergyCost": { "value": 1, "unit": "kWh" }
        }))
    };
    let parse = |body: Value| {
        Bom::parse_json_value_with_version(wrap(SpecVersion::V1_6, body), SpecVersion::V1_6)
            .unwrap()
    };
    assert!(parse(body("training", "wind", "kWh"))
        .validate_version(SpecVersion::V1_6)
        .passed());
    for invalid in [
        body("sleeping", "wind", "kWh"),
        body("training", "perpetual-motion", "kWh"),
        body("training", "wind", "MJ"),
    ] {
        assert!(!parse(invalid).validate_version(SpecVersion::V1_6).passed());
    }
}

#[test]
fn energy_consumption_without_required_fields_is_rejected() {
    let complete = json!({
        "activity": "training",
        "energyProviders": [{
            "organization": { "name": "Grid" },
            "energySource": "wind",
            "energyProvided": { "value": 1, "unit": "kWh" }
        }],
        "activityEnergyCost": { "value": 1, "unit": "kWh" }
    });
    for missing in ["activity", "energyProviders", "activityEnergyCost"] {
        let mut consumption = complete.clone();
        consumption.as_object_mut().unwrap().remove(missing);
        let input = wrap(SpecVersion::V1_6, energy_consumption(consumption));
        assert!(validate_json_with_schema(&input, SpecVersion::V1_6).is_err());
        assert!(
            Bom::parse_json_value_with_version(input, SpecVersion::V1_6).is_err(),
            "accepted an energy consumption without {missing}"
        );
    }
}
