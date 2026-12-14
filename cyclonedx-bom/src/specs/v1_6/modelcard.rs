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

use ordered_float::OrderedFloat;
use serde::{Deserialize, Serialize};
use xml::{
    name::OwnedName,
    reader::{self},
    writer,
};

use crate::{
    errors::XmlReadError,
    models,
    specs::common::{organization::OrganizationalEntity, property::Properties},
    utilities::{convert_optional, convert_optional_vec, convert_vec},
    xml::{
        optional_attribute, read_lax_validation_list_tag, read_list_tag, read_simple_tag,
        to_xml_read_error, to_xml_write_error, unexpected_element_error, write_close_tag,
        write_list_string_tag, write_list_tag, write_simple_option_tag, write_simple_tag,
        write_start_tag, FromXml, ToInnerXml, ToXml,
    },
};

use super::{
    component_data::{ComponentData, GraphicsCollection},
    external_reference::ExternalReferences,
};

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModelCard {
    #[serde(rename = "bom-ref", skip_serializing_if = "Option::is_none")]
    pub(crate) bom_ref: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) model_parameters: Option<ModelParameters>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) quantitative_analysis: Option<QuantitativeAnalysis>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) considerations: Option<Considerations>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) properties: Option<Properties>,
}

impl From<models::modelcard::ModelCard> for ModelCard {
    fn from(other: models::modelcard::ModelCard) -> Self {
        Self {
            bom_ref: other.bom_ref.map(|r| r.0),
            model_parameters: convert_optional(other.model_parameters),
            quantitative_analysis: convert_optional(other.quantitative_analysis),
            considerations: convert_optional(other.considerations),
            properties: convert_optional(other.properties),
        }
    }
}

impl From<ModelCard> for models::modelcard::ModelCard {
    fn from(other: ModelCard) -> Self {
        Self {
            bom_ref: other.bom_ref.map(models::bom::BomReference::new),
            model_parameters: convert_optional(other.model_parameters),
            quantitative_analysis: convert_optional(other.quantitative_analysis),
            considerations: convert_optional(other.considerations),
            properties: convert_optional(other.properties),
        }
    }
}

const MODEL_CARD: &str = "modelCard";
const MODEL_PARAMETERS_TAG: &str = "modelParameters";
const BOM_REF_ATTR: &str = "bom-ref";
const PROPERTIES_TAG: &str = "properties";

impl ToXml for ModelCard {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        let mut model_card_start_tag = writer::XmlEvent::start_element(MODEL_CARD);
        if let Some(bom_ref) = &self.bom_ref {
            model_card_start_tag = model_card_start_tag.attr("bom-ref", bom_ref);
        }
        writer
            .write(model_card_start_tag)
            .map_err(to_xml_write_error(MODEL_CARD))?;

        if let Some(model_parameters) = &self.model_parameters {
            model_parameters.write_xml_element(writer)?;
        }

        if let Some(quantitative_analysis) = &self.quantitative_analysis {
            quantitative_analysis.write_xml_element(writer)?;
        }

        if let Some(considerations) = &self.considerations {
            considerations.write_xml_element(writer)?;
        }

        if let Some(properties) = &self.properties {
            properties.write_xml_element(writer)?;
        }

        write_close_tag(writer, MODEL_CARD)?;

        Ok(())
    }
}

impl FromXml for ModelCard {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let bom_ref = optional_attribute(attributes, BOM_REF_ATTR);
        let mut model_parameters: Option<ModelParameters> = None;
        let mut quantitative_analysis: Option<QuantitativeAnalysis> = None;
        let mut considerations: Option<Considerations> = None;
        let mut properties: Option<Properties> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == MODEL_PARAMETERS_TAG => {
                    model_parameters = Some(ModelParameters::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?)
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == QUANTITATIVE_ANALYSIS_TAG => {
                    quantitative_analysis = Some(QuantitativeAnalysis::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == CONSIDERATIONS_TAG => {
                    considerations = Some(Considerations::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == PROPERTIES_TAG => {
                    properties = Some(Properties::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                _ => (),
            }
        }

        Ok(Self {
            bom_ref,
            model_parameters,
            quantitative_analysis,
            considerations,
            properties,
        })
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModelParameters {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) approach: Option<ModelParametersApproach>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) task: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) architecture_family: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) model_architecture: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) datasets: Option<Datasets>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) inputs: Option<Inputs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) outputs: Option<Outputs>,
}

impl From<models::modelcard::ModelParameters> for ModelParameters {
    fn from(other: models::modelcard::ModelParameters) -> Self {
        Self {
            approach: convert_optional(other.approach),
            task: other.task,
            architecture_family: other.architecture_family,
            model_architecture: other.model_architecture,
            datasets: convert_optional(other.datasets),
            inputs: convert_optional(other.inputs),
            outputs: convert_optional(other.outputs),
        }
    }
}

impl From<ModelParameters> for models::modelcard::ModelParameters {
    fn from(other: ModelParameters) -> Self {
        Self {
            approach: convert_optional(other.approach),
            task: other.task,
            architecture_family: other.architecture_family,
            model_architecture: other.model_architecture,
            datasets: convert_optional(other.datasets),
            inputs: convert_optional(other.inputs),
            outputs: convert_optional(other.outputs),
        }
    }
}

const APPROACH_TAG: &str = "approach";
const TASK_TAG: &str = "task";
const ARCHITECTURE_FAMILY_TAG: &str = "architectureFamily";
const MODEL_ARCHITECTURE_TAG: &str = "modelArchitecture";
const INPUTS_TAG: &str = "inputs";
const INPUT_TAG: &str = "input";
const OUTPUTS_TAG: &str = "outputs";
const OUTPUT_TAG: &str = "output";
const FORMAT_TAG: &str = "format";

impl ToXml for ModelParameters {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, MODEL_PARAMETERS_TAG)?;

        if let Some(approach) = &self.approach {
            approach.write_xml_element(writer)?;
        }

        if let Some(task) = &self.task {
            write_simple_tag(writer, TASK_TAG, task)?;
        }

        if let Some(architecture_family) = &self.architecture_family {
            write_simple_tag(writer, ARCHITECTURE_FAMILY_TAG, architecture_family)?;
        }

        if let Some(model_architecture) = &self.model_architecture {
            write_simple_tag(writer, MODEL_ARCHITECTURE_TAG, model_architecture)?;
        }

        if let Some(datasets) = &self.datasets {
            datasets.write_xml_element(writer)?;
        }

        if let Some(inputs) = &self.inputs {
            inputs.write_xml_element(writer)?;
        }

        if let Some(outputs) = &self.outputs {
            outputs.write_xml_element(writer)?;
        }

        write_close_tag(writer, MODEL_PARAMETERS_TAG)?;

        Ok(())
    }
}

impl FromXml for ModelParameters {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut approach: Option<ModelParametersApproach> = None;
        let mut task: Option<String> = None;
        let mut architecture_family: Option<String> = None;
        let mut model_architecture: Option<String> = None;
        let mut datasets: Option<Datasets> = None;
        let mut inputs: Option<Inputs> = None;
        let mut outputs: Option<Outputs> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == APPROACH_TAG => {
                    approach = Some(ModelParametersApproach::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?)
                }

                reader::XmlEvent::StartElement { name, .. } if name.local_name == TASK_TAG => {
                    task = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == ARCHITECTURE_FAMILY_TAG =>
                {
                    architecture_family = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == MODEL_ARCHITECTURE_TAG =>
                {
                    model_architecture = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == DATASETS_TAG => {
                    datasets = Some(Datasets::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == INPUTS_TAG => {
                    inputs = Some(Inputs::read_xml_element(event_reader, &name, &attributes)?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == OUTPUTS_TAG => {
                    outputs = Some(Outputs::read_xml_element(event_reader, &name, &attributes)?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                _ => (),
            }
        }

        Ok(Self {
            approach,
            task,
            architecture_family,
            model_architecture,
            datasets,
            inputs,
            outputs,
        })
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModelParametersApproach {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub(crate) approach_type: Option<String>,
}

impl From<models::modelcard::ModelParametersApproach> for ModelParametersApproach {
    fn from(other: models::modelcard::ModelParametersApproach) -> Self {
        Self {
            approach_type: other.approach_type.map(|at| at.to_string()),
        }
    }
}

impl From<ModelParametersApproach> for models::modelcard::ModelParametersApproach {
    fn from(other: ModelParametersApproach) -> Self {
        Self {
            approach_type: other
                .approach_type
                .map(models::modelcard::ApproachType::new_unchecked),
        }
    }
}

const TYPE_TAG: &str = "type";

impl ToXml for ModelParametersApproach {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, APPROACH_TAG)?;

        if let Some(approach_type) = &self.approach_type {
            write_simple_tag(writer, TYPE_TAG, approach_type)?;
        }

        write_close_tag(writer, APPROACH_TAG)?;
        Ok(())
    }
}

impl FromXml for ModelParametersApproach {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut approach_type: Option<String> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement { name, .. } if name.local_name == TYPE_TAG => {
                    approach_type = Some(read_simple_tag(event_reader, &name)?)
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                _ => (),
            }
        }

        Ok(Self { approach_type })
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(transparent)]
pub(crate) struct Datasets(pub Vec<Dataset>);

impl From<models::modelcard::Datasets> for Datasets {
    fn from(other: models::modelcard::Datasets) -> Self {
        Datasets(convert_vec(other.0))
    }
}

impl From<Datasets> for models::modelcard::Datasets {
    fn from(other: Datasets) -> Self {
        models::modelcard::Datasets(convert_vec(other.0))
    }
}

impl ToXml for Datasets {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, DATASETS_TAG)?;

        for dataset in &self.0 {
            dataset.write_xml_element(writer)?;
        }

        write_close_tag(writer, DATASETS_TAG)?;

        Ok(())
    }
}

impl FromXml for Datasets {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut datasets = Vec::new();

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == DATASET_TAG => {
                    datasets.push(Dataset::read_xml_element(event_reader, &name, &attributes)?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                unexpected => return Err(unexpected_element_error(element_name, unexpected)),
            }
        }

        Ok(Self(datasets))
    }
}

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", untagged)]
pub(crate) enum Dataset {
    Component(ComponentData),
    /// A reference to a data component, written as `{"ref": "..."}`
    Reference {
        #[serde(rename = "ref")]
        reference: String,
    },
}

impl From<models::modelcard::Dataset> for Dataset {
    fn from(other: models::modelcard::Dataset) -> Self {
        match other {
            models::modelcard::Dataset::Component(component) => Self::Component(component.into()),
            models::modelcard::Dataset::Reference(reference) => Self::Reference { reference },
        }
    }
}

impl From<Dataset> for models::modelcard::Dataset {
    fn from(other: Dataset) -> Self {
        match other {
            Dataset::Component(component) => {
                models::modelcard::Dataset::Component(component.into())
            }
            Dataset::Reference { reference } => models::modelcard::Dataset::Reference(reference),
        }
    }
}

const DATASETS_TAG: &str = "datasets";
const DATASET_TAG: &str = "dataset";
const GRAPHICS_TAG: &str = "graphics";
const REF_TAG: &str = "ref";

impl ToXml for Dataset {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        match self {
            Dataset::Component(component) => {
                component.write_xml_named_element(writer, DATASET_TAG)?;
            }
            Dataset::Reference { reference } => {
                write_start_tag(writer, DATASET_TAG)?;
                write_simple_tag(writer, REF_TAG, reference)?;
                write_close_tag(writer, DATASET_TAG)?;
            }
        }

        Ok(())
    }
}

impl FromXml for Dataset {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        // TODO: a `<dataset>` holding only a `<ref>` is not read yet; it is parsed as inline
        // component data.
        Ok(Self::Component(ComponentData::read_xml_element(
            event_reader,
            element_name,
            attributes,
        )?))
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct QuantitativeAnalysis {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) performance_metrics: Option<PerformanceMetrics>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) graphics: Option<GraphicsCollection>,
}

impl From<models::modelcard::QuantitativeAnalysis> for QuantitativeAnalysis {
    fn from(other: models::modelcard::QuantitativeAnalysis) -> Self {
        Self {
            performance_metrics: convert_optional(other.performance_metrics),
            graphics: convert_optional(other.graphics),
        }
    }
}

impl From<QuantitativeAnalysis> for models::modelcard::QuantitativeAnalysis {
    fn from(other: QuantitativeAnalysis) -> Self {
        Self {
            performance_metrics: convert_optional(other.performance_metrics),
            graphics: convert_optional(other.graphics),
        }
    }
}

const QUANTITATIVE_ANALYSIS_TAG: &str = "quantitativeAnalysis";
const PERFORMANCE_METRICS_TAG: &str = "performanceMetrics";
const PERFORMANCE_METRIC_TAG: &str = "performanceMetric";

impl ToXml for QuantitativeAnalysis {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, QUANTITATIVE_ANALYSIS_TAG)?;

        if let Some(performance_metrics) = &self.performance_metrics {
            performance_metrics.write_xml_element(writer)?;
        }

        if let Some(graphics) = &self.graphics {
            graphics.write_xml_named_element(writer, GRAPHICS_TAG)?;
        }

        write_close_tag(writer, QUANTITATIVE_ANALYSIS_TAG)?;

        Ok(())
    }
}

impl FromXml for QuantitativeAnalysis {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut performance_metrics: Option<PerformanceMetrics> = None;
        let mut graphics: Option<GraphicsCollection> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == PERFORMANCE_METRICS_TAG => {
                    performance_metrics = Some(PerformanceMetrics::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == GRAPHICS_TAG => {
                    graphics = Some(GraphicsCollection::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                _ => (),
            }
        }

        Ok(Self {
            performance_metrics,
            graphics,
        })
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PerformanceMetrics(pub(crate) Vec<PerformanceMetric>);

impl From<PerformanceMetrics> for models::modelcard::PerformanceMetrics {
    fn from(other: PerformanceMetrics) -> Self {
        Self(convert_vec(other.0))
    }
}

impl From<models::modelcard::PerformanceMetrics> for PerformanceMetrics {
    fn from(other: models::modelcard::PerformanceMetrics) -> Self {
        Self(convert_vec(other.0))
    }
}

impl ToXml for PerformanceMetrics {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, PERFORMANCE_METRICS_TAG)?;

        for metric in self.0.iter() {
            metric.write_xml_element(writer)?;
        }

        write_close_tag(writer, PERFORMANCE_METRICS_TAG)?;

        Ok(())
    }
}

impl FromXml for PerformanceMetrics {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut metrics = Vec::new();

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == PERFORMANCE_METRIC_TAG => {
                    metrics.push(PerformanceMetric::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                _ => (),
            }
        }

        Ok(Self(metrics))
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
pub(crate) struct PerformanceMetric {
    #[serde(skip_serializing_if = "Option::is_none", rename = "type")]
    pub(crate) metric_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) slice: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) confidence_interval: Option<ConfidenceInterval>,
}

impl From<PerformanceMetric> for models::modelcard::PerformanceMetric {
    fn from(other: PerformanceMetric) -> Self {
        Self {
            metric_type: convert_optional(other.metric_type),
            value: convert_optional(other.value),
            slice: convert_optional(other.slice),
            confidence_interval: convert_optional(other.confidence_interval),
        }
    }
}

impl From<models::modelcard::PerformanceMetric> for PerformanceMetric {
    fn from(other: models::modelcard::PerformanceMetric) -> Self {
        Self {
            metric_type: convert_optional(other.metric_type),
            value: convert_optional(other.value),
            slice: convert_optional(other.slice),
            confidence_interval: convert_optional(other.confidence_interval),
        }
    }
}

const VALUE_TAG: &str = "value";
const SLICE_TAG: &str = "slice";
const CONFIDENCE_INTERVAL_TAG: &str = "confidenceInterval";

impl ToXml for PerformanceMetric {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, PERFORMANCE_METRIC_TAG)?;

        if let Some(metric_type) = &self.metric_type {
            write_simple_tag(writer, TYPE_TAG, metric_type)?;
        }

        if let Some(value) = &self.value {
            write_simple_tag(writer, VALUE_TAG, value)?;
        }

        if let Some(slice) = &self.slice {
            write_simple_tag(writer, SLICE_TAG, slice)?;
        }

        if let Some(confidence_interval) = &self.confidence_interval {
            confidence_interval.write_xml_element(writer)?;
        }

        write_close_tag(writer, PERFORMANCE_METRIC_TAG)?;

        Ok(())
    }
}

impl FromXml for PerformanceMetric {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut metric_type: Option<String> = None;
        let mut value: Option<String> = None;
        let mut slice: Option<String> = None;
        let mut confidence_interval: Option<ConfidenceInterval> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement { name, .. } if name.local_name == TYPE_TAG => {
                    metric_type = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. } if name.local_name == VALUE_TAG => {
                    value = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. } if name.local_name == SLICE_TAG => {
                    slice = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == CONFIDENCE_INTERVAL_TAG => {
                    confidence_interval = Some(ConfidenceInterval::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                _ => (),
            }
        }

        Ok(Self {
            metric_type,
            value,
            slice,
            confidence_interval,
        })
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConfidenceInterval {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) lower_bound: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) upper_bound: Option<String>,
}

impl From<ConfidenceInterval> for models::modelcard::ConfidenceInterval {
    fn from(other: ConfidenceInterval) -> Self {
        Self {
            lower_bound: convert_optional(other.lower_bound),
            upper_bound: convert_optional(other.upper_bound),
        }
    }
}

impl From<models::modelcard::ConfidenceInterval> for ConfidenceInterval {
    fn from(other: models::modelcard::ConfidenceInterval) -> Self {
        Self {
            lower_bound: convert_optional(other.lower_bound),
            upper_bound: convert_optional(other.upper_bound),
        }
    }
}

const LOWER_BOUND_TAG: &str = "lowerBound";
const UPPER_BOUND_TAG: &str = "upperBound";

impl ToXml for ConfidenceInterval {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, CONFIDENCE_INTERVAL_TAG)?;

        if let Some(lower_bound) = &self.lower_bound {
            write_simple_tag(writer, LOWER_BOUND_TAG, lower_bound)?;
        }

        if let Some(upper_bound) = &self.upper_bound {
            write_simple_tag(writer, UPPER_BOUND_TAG, upper_bound)?;
        }

        write_close_tag(writer, CONFIDENCE_INTERVAL_TAG)?;

        Ok(())
    }
}

impl FromXml for ConfidenceInterval {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut lower_bound: Option<String> = None;
        let mut upper_bound: Option<String> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == LOWER_BOUND_TAG =>
                {
                    lower_bound = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == UPPER_BOUND_TAG =>
                {
                    upper_bound = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                _ => (),
            }
        }

        Ok(Self {
            lower_bound,
            upper_bound,
        })
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct Considerations {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) users: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) use_cases: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) technical_limitations: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) performance_tradeoffs: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) ethical_considerations: Option<Vec<Risk>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) environmental_considerations: Option<EnvironmentalConsiderations>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) fairness_assessments: Option<Vec<FairnessAssessment>>,
}

impl From<models::modelcard::Considerations> for Considerations {
    fn from(other: models::modelcard::Considerations) -> Self {
        Self {
            users: other.users,
            use_cases: other.use_cases,
            technical_limitations: other.technical_limitations,
            performance_tradeoffs: other.performance_tradeoffs,
            ethical_considerations: convert_optional_vec(other.ethical_considerations),
            environmental_considerations: convert_optional(other.environmental_considerations),
            fairness_assessments: convert_optional_vec(other.fairness_assessments),
        }
    }
}

impl From<Considerations> for models::modelcard::Considerations {
    fn from(other: Considerations) -> Self {
        Self {
            users: other.users,
            use_cases: other.use_cases,
            technical_limitations: other.technical_limitations,
            performance_tradeoffs: other.performance_tradeoffs,
            ethical_considerations: convert_optional_vec(other.ethical_considerations),
            environmental_considerations: convert_optional(other.environmental_considerations),
            fairness_assessments: convert_optional_vec(other.fairness_assessments),
        }
    }
}

const CONSIDERATIONS_TAG: &str = "considerations";
const USERS_TAG: &str = "users";
const USER_TAG: &str = "user";
const USE_CASES_TAG: &str = "useCases";
const USE_CASE_TAG: &str = "useCase";
const TECHNICAL_LIMITATIONS_TAG: &str = "technicalLimitations";
const TECHNICAL_LIMITATION_TAG: &str = "technicalLimitation";
const PERFORMANCE_TRADEOFFS_TAG: &str = "performanceTradeoffs";
const PERFORMANCE_TRADEOFF_TAG: &str = "performanceTradeoff";
const ETHICAL_CONSIDERATIONS_TAG: &str = "ethicalConsiderations";
const ETHICAL_CONSIDERATION_TAG: &str = "ethicalConsideration";
const FAIRNESS_ASSESSMENTS_TAG: &str = "fairnessAssessments";
const FAIRNESS_ASSESSMENT_TAG: &str = "fairnessAssessment";

impl ToXml for Considerations {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, CONSIDERATIONS_TAG)?;

        if let Some(users) = &self.users {
            write_list_string_tag(writer, USERS_TAG, USER_TAG, users)?;
        }

        if let Some(use_cases) = &self.use_cases {
            write_list_string_tag(writer, USE_CASES_TAG, USE_CASE_TAG, use_cases)?;
        }

        if let Some(technical_limitations) = &self.technical_limitations {
            write_list_string_tag(
                writer,
                TECHNICAL_LIMITATIONS_TAG,
                TECHNICAL_LIMITATION_TAG,
                technical_limitations,
            )?;
        }

        if let Some(performance_tradeoffs) = &self.performance_tradeoffs {
            write_list_string_tag(
                writer,
                PERFORMANCE_TRADEOFFS_TAG,
                PERFORMANCE_TRADEOFF_TAG,
                performance_tradeoffs,
            )?;
        }

        if let Some(ethical_considerations) = &self.ethical_considerations {
            write_list_tag(writer, ETHICAL_CONSIDERATIONS_TAG, ethical_considerations)?;
        }

        if let Some(environmental_considerations) = &self.environmental_considerations {
            environmental_considerations.write_xml_element(writer)?;
        }

        if let Some(fairness_assessments) = &self.fairness_assessments {
            write_list_tag(writer, FAIRNESS_ASSESSMENTS_TAG, fairness_assessments)?;
        }

        write_close_tag(writer, CONSIDERATIONS_TAG)?;

        Ok(())
    }
}

impl FromXml for Considerations {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut users: Option<Vec<String>> = None;
        let mut use_cases: Option<Vec<String>> = None;
        let mut technical_limitations: Option<Vec<String>> = None;
        let mut performance_tradeoffs: Option<Vec<String>> = None;
        let mut ethical_considerations: Option<Vec<Risk>> = None;
        let mut environmental_considerations: Option<EnvironmentalConsiderations> = None;
        let mut fairness_assessments: Option<Vec<FairnessAssessment>> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement { name, .. } if name.local_name == USERS_TAG => {
                    users = Some(read_list_tag(event_reader, &name, USER_TAG)?);
                }

                reader::XmlEvent::StartElement { name, .. } if name.local_name == USE_CASES_TAG => {
                    use_cases = Some(read_list_tag(event_reader, &name, USE_CASE_TAG)?);
                }

                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == TECHNICAL_LIMITATIONS_TAG =>
                {
                    technical_limitations = Some(read_list_tag(
                        event_reader,
                        &name,
                        TECHNICAL_LIMITATION_TAG,
                    )?);
                }

                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == PERFORMANCE_TRADEOFFS_TAG =>
                {
                    performance_tradeoffs = Some(read_list_tag(
                        event_reader,
                        &name,
                        PERFORMANCE_TRADEOFF_TAG,
                    )?);
                }

                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == ETHICAL_CONSIDERATIONS_TAG =>
                {
                    ethical_considerations = Some(read_list_tag(
                        event_reader,
                        &name,
                        ETHICAL_CONSIDERATION_TAG,
                    )?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == ENVIRONMENTAL_CONSIDERATIONS_TAG => {
                    environmental_considerations =
                        Some(EnvironmentalConsiderations::read_xml_element(
                            event_reader,
                            &name,
                            &attributes,
                        )?);
                }

                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == FAIRNESS_ASSESSMENTS_TAG =>
                {
                    fairness_assessments =
                        Some(read_list_tag(event_reader, &name, FAIRNESS_ASSESSMENT_TAG)?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                unexpected => return Err(unexpected_element_error(element_name, unexpected)),
            }
        }

        Ok(Self {
            users,
            use_cases,
            technical_limitations,
            performance_tradeoffs,
            ethical_considerations,
            environmental_considerations,
            fairness_assessments,
        })
    }
}

/// An `ethicalConsideration`, the `risk` definition in the JSON schema.
#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
pub(crate) struct Risk {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) mitigation_strategy: Option<String>,
}

impl From<models::modelcard::Risk> for Risk {
    fn from(other: models::modelcard::Risk) -> Self {
        Self {
            name: other.name,
            mitigation_strategy: other.mitigation_strategy,
        }
    }
}

impl From<Risk> for models::modelcard::Risk {
    fn from(other: Risk) -> Self {
        Self {
            name: other.name,
            mitigation_strategy: other.mitigation_strategy,
        }
    }
}

const NAME_TAG: &str = "name";
const MITIGATION_STRATEGY_TAG: &str = "mitigationStrategy";

impl ToXml for Risk {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, ETHICAL_CONSIDERATION_TAG)?;
        write_simple_option_tag(writer, NAME_TAG, &self.name)?;
        write_simple_option_tag(writer, MITIGATION_STRATEGY_TAG, &self.mitigation_strategy)?;
        write_close_tag(writer, ETHICAL_CONSIDERATION_TAG)
    }
}

impl FromXml for Risk {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut risk_name: Option<String> = None;
        let mut mitigation_strategy: Option<String> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement { name, .. } if name.local_name == NAME_TAG => {
                    risk_name = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == MITIGATION_STRATEGY_TAG =>
                {
                    mitigation_strategy = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                unexpected => return Err(unexpected_element_error(element_name, unexpected)),
            }
        }

        Ok(Self {
            name: risk_name,
            mitigation_strategy,
        })
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
pub(crate) struct FairnessAssessment {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) group_at_risk: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) benefits: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) harms: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) mitigation_strategy: Option<String>,
}

impl From<models::modelcard::FairnessAssessment> for FairnessAssessment {
    fn from(other: models::modelcard::FairnessAssessment) -> Self {
        Self {
            group_at_risk: other.group_at_risk,
            benefits: other.benefits,
            harms: other.harms,
            mitigation_strategy: other.mitigation_strategy,
        }
    }
}

impl From<FairnessAssessment> for models::modelcard::FairnessAssessment {
    fn from(other: FairnessAssessment) -> Self {
        Self {
            group_at_risk: other.group_at_risk,
            benefits: other.benefits,
            harms: other.harms,
            mitigation_strategy: other.mitigation_strategy,
        }
    }
}

const GROUP_AT_RISK_TAG: &str = "groupAtRisk";
const BENEFITS_TAG: &str = "benefits";
const HARMS_TAG: &str = "harms";

impl ToXml for FairnessAssessment {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, FAIRNESS_ASSESSMENT_TAG)?;
        write_simple_option_tag(writer, GROUP_AT_RISK_TAG, &self.group_at_risk)?;
        write_simple_option_tag(writer, BENEFITS_TAG, &self.benefits)?;
        write_simple_option_tag(writer, HARMS_TAG, &self.harms)?;
        write_simple_option_tag(writer, MITIGATION_STRATEGY_TAG, &self.mitigation_strategy)?;
        write_close_tag(writer, FAIRNESS_ASSESSMENT_TAG)
    }
}

impl FromXml for FairnessAssessment {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut group_at_risk: Option<String> = None;
        let mut benefits: Option<String> = None;
        let mut harms: Option<String> = None;
        let mut mitigation_strategy: Option<String> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == GROUP_AT_RISK_TAG =>
                {
                    group_at_risk = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. } if name.local_name == BENEFITS_TAG => {
                    benefits = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. } if name.local_name == HARMS_TAG => {
                    harms = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == MITIGATION_STRATEGY_TAG =>
                {
                    mitigation_strategy = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                unexpected => return Err(unexpected_element_error(element_name, unexpected)),
            }
        }

        Ok(Self {
            group_at_risk,
            benefits,
            harms,
            mitigation_strategy,
        })
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub(crate) struct Inputs(pub Vec<MLParameter>);

impl From<models::modelcard::Inputs> for Inputs {
    fn from(other: models::modelcard::Inputs) -> Self {
        Self(convert_vec(other.0))
    }
}

impl From<Inputs> for models::modelcard::Inputs {
    fn from(other: Inputs) -> Self {
        Self(convert_vec(other.0))
    }
}

impl ToXml for Inputs {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, INPUTS_TAG)?;

        for input in self.0.iter() {
            write_start_tag(writer, INPUT_TAG)?;
            input.write_xml_element(writer)?;
            write_close_tag(writer, INPUT_TAG)?;
        }

        write_close_tag(writer, INPUTS_TAG)?;

        Ok(())
    }
}

impl FromXml for Inputs {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut inputs: Vec<MLParameter> = Vec::new();

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == INPUT_TAG => {
                    let parameter =
                        MLParameter::read_xml_element(event_reader, &name, &attributes)?;
                    inputs.push(parameter);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                _ => (),
            }
        }

        Ok(Self(inputs))
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub(crate) struct Outputs(pub Vec<MLParameter>);

impl From<models::modelcard::Outputs> for Outputs {
    fn from(other: models::modelcard::Outputs) -> Self {
        Self(convert_vec(other.0))
    }
}

impl From<Outputs> for models::modelcard::Outputs {
    fn from(other: Outputs) -> Self {
        Self(convert_vec(other.0))
    }
}

impl ToXml for Outputs {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, OUTPUTS_TAG)?;

        for output in self.0.iter() {
            write_start_tag(writer, OUTPUT_TAG)?;
            output.write_xml_element(writer)?;
            write_close_tag(writer, OUTPUT_TAG)?;
        }

        write_close_tag(writer, OUTPUTS_TAG)?;

        Ok(())
    }
}

impl FromXml for Outputs {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut outputs: Vec<MLParameter> = Vec::new();

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == OUTPUT_TAG => {
                    let parameter =
                        MLParameter::read_xml_element(event_reader, &name, &attributes)?;
                    outputs.push(parameter);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                _ => (),
            }
        }

        Ok(Self(outputs))
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
pub(crate) struct MLParameter {
    #[serde(skip_serializing_if = "Option::is_none")]
    format: Option<String>,
}

impl MLParameter {
    #[allow(unused)]
    pub fn new(format: &str) -> Self {
        Self {
            format: Some(format.to_string()),
        }
    }
}

impl From<models::modelcard::MLParameter> for MLParameter {
    fn from(other: models::modelcard::MLParameter) -> Self {
        Self {
            format: convert_optional(other.format),
        }
    }
}

impl From<MLParameter> for models::modelcard::MLParameter {
    fn from(other: MLParameter) -> Self {
        Self {
            format: convert_optional(other.format),
        }
    }
}

impl ToXml for MLParameter {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        if let Some(format) = &self.format {
            write_simple_tag(writer, FORMAT_TAG, format)?;
        }

        Ok(())
    }
}

impl FromXml for MLParameter {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut format: Option<String> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader.next().map_err(to_xml_read_error(OUTPUT_TAG))?;
            match next_element {
                reader::XmlEvent::StartElement { name, .. } if name.local_name == FORMAT_TAG => {
                    format = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                _ => (),
            }
        }

        Ok(Self { format })
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
pub(crate) struct EnvironmentalConsiderations {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) energy_consumptions: Option<Vec<EnergyConsumption>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) properties: Option<Properties>,
}

impl From<models::modelcard::EnvironmentalConsiderations> for EnvironmentalConsiderations {
    fn from(other: models::modelcard::EnvironmentalConsiderations) -> Self {
        Self {
            energy_consumptions: convert_optional_vec(other.energy_consumptions),
            properties: convert_optional(other.properties),
        }
    }
}

impl From<EnvironmentalConsiderations> for models::modelcard::EnvironmentalConsiderations {
    fn from(other: EnvironmentalConsiderations) -> Self {
        Self {
            energy_consumptions: convert_optional_vec(other.energy_consumptions),
            properties: convert_optional(other.properties),
        }
    }
}

const ENVIRONMENTAL_CONSIDERATIONS_TAG: &str = "environmentalConsiderations";
const ENERGY_CONSUMPTIONS_TAG: &str = "energyConsumptions";
const ENERGY_CONSUMPTION_TAG: &str = "energyConsumption";

impl ToXml for EnvironmentalConsiderations {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, ENVIRONMENTAL_CONSIDERATIONS_TAG)?;

        if let Some(energy_consumptions) = &self.energy_consumptions {
            write_list_tag(writer, ENERGY_CONSUMPTIONS_TAG, energy_consumptions)?;
        }

        if let Some(properties) = &self.properties {
            properties.write_xml_element(writer)?;
        }

        write_close_tag(writer, ENVIRONMENTAL_CONSIDERATIONS_TAG)
    }
}

impl FromXml for EnvironmentalConsiderations {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut energy_consumptions: Option<Vec<EnergyConsumption>> = None;
        let mut properties: Option<Properties> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                // The XML schema allows `energyConsumptions` to repeat, the items of all of them
                // are collected into one list.
                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == ENERGY_CONSUMPTIONS_TAG =>
                {
                    energy_consumptions.get_or_insert_with(Vec::new).extend(
                        read_lax_validation_list_tag(event_reader, &name, ENERGY_CONSUMPTION_TAG)?,
                    );
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == PROPERTIES_TAG => {
                    properties = Some(Properties::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                unexpected => return Err(unexpected_element_error(element_name, unexpected)),
            }
        }

        Ok(Self {
            energy_consumptions,
            properties,
        })
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
pub(crate) struct EnergyConsumption {
    pub(crate) activity: String,
    pub(crate) energy_providers: Vec<EnergyProvider>,
    pub(crate) activity_energy_cost: Measure,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) co2_cost_equivalent: Option<Measure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) co2_cost_offset: Option<Measure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) properties: Option<Properties>,
}

impl From<models::modelcard::EnergyConsumption> for EnergyConsumption {
    fn from(other: models::modelcard::EnergyConsumption) -> Self {
        Self {
            activity: other.activity.to_string(),
            energy_providers: convert_vec(other.energy_providers),
            activity_energy_cost: other.activity_energy_cost.into(),
            co2_cost_equivalent: convert_optional(other.co2_cost_equivalent),
            co2_cost_offset: convert_optional(other.co2_cost_offset),
            properties: convert_optional(other.properties),
        }
    }
}

impl From<EnergyConsumption> for models::modelcard::EnergyConsumption {
    fn from(other: EnergyConsumption) -> Self {
        Self {
            activity: models::modelcard::EnergyActivity::new_unchecked(other.activity),
            energy_providers: convert_vec(other.energy_providers),
            activity_energy_cost: other.activity_energy_cost.into(),
            co2_cost_equivalent: convert_optional(other.co2_cost_equivalent),
            co2_cost_offset: convert_optional(other.co2_cost_offset),
            properties: convert_optional(other.properties),
        }
    }
}

const ACTIVITY_TAG: &str = "activity";
const ENERGY_PROVIDERS_TAG: &str = "energyProviders";
const ACTIVITY_ENERGY_COST_TAG: &str = "activityEnergyCost";
const CO2_COST_EQUIVALENT_TAG: &str = "co2CostEquivalent";
const CO2_COST_OFFSET_TAG: &str = "co2CostOffset";

impl ToXml for EnergyConsumption {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, ENERGY_CONSUMPTION_TAG)?;

        write_simple_tag(writer, ACTIVITY_TAG, &self.activity)?;

        // Unlike most lists, the XML schema has no wrapper around the energy providers: each
        // provider is its own `energyProviders` element.
        for energy_provider in &self.energy_providers {
            energy_provider.write_xml_named_element(writer, ENERGY_PROVIDERS_TAG)?;
        }

        self.activity_energy_cost
            .write_xml_named_element(writer, ACTIVITY_ENERGY_COST_TAG)?;

        if let Some(co2_cost_equivalent) = &self.co2_cost_equivalent {
            co2_cost_equivalent.write_xml_named_element(writer, CO2_COST_EQUIVALENT_TAG)?;
        }

        if let Some(co2_cost_offset) = &self.co2_cost_offset {
            co2_cost_offset.write_xml_named_element(writer, CO2_COST_OFFSET_TAG)?;
        }

        if let Some(properties) = &self.properties {
            properties.write_xml_element(writer)?;
        }

        write_close_tag(writer, ENERGY_CONSUMPTION_TAG)
    }
}

impl FromXml for EnergyConsumption {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut activity: Option<String> = None;
        let mut energy_providers: Vec<EnergyProvider> = Vec::new();
        let mut activity_energy_cost: Option<Measure> = None;
        let mut co2_cost_equivalent: Option<Measure> = None;
        let mut co2_cost_offset: Option<Measure> = None;
        let mut properties: Option<Properties> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement { name, .. } if name.local_name == ACTIVITY_TAG => {
                    activity = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == ENERGY_PROVIDERS_TAG => {
                    energy_providers.push(EnergyProvider::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == ACTIVITY_ENERGY_COST_TAG => {
                    activity_energy_cost =
                        Some(Measure::read_xml_element(event_reader, &name, &attributes)?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == CO2_COST_EQUIVALENT_TAG => {
                    co2_cost_equivalent =
                        Some(Measure::read_xml_element(event_reader, &name, &attributes)?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == CO2_COST_OFFSET_TAG => {
                    co2_cost_offset =
                        Some(Measure::read_xml_element(event_reader, &name, &attributes)?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == PROPERTIES_TAG => {
                    properties = Some(Properties::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                unexpected => return Err(unexpected_element_error(element_name, unexpected)),
            }
        }

        let activity = activity
            .ok_or_else(|| XmlReadError::required_data_missing(ACTIVITY_TAG, element_name))?;
        if energy_providers.is_empty() {
            return Err(XmlReadError::required_data_missing(
                ENERGY_PROVIDERS_TAG,
                element_name,
            ));
        }
        let activity_energy_cost = activity_energy_cost.ok_or_else(|| {
            XmlReadError::required_data_missing(ACTIVITY_ENERGY_COST_TAG, element_name)
        })?;

        Ok(Self {
            activity,
            energy_providers,
            activity_energy_cost,
            co2_cost_equivalent,
            co2_cost_offset,
            properties,
        })
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
pub(crate) struct EnergyProvider {
    #[serde(rename = "bom-ref", skip_serializing_if = "Option::is_none")]
    pub(crate) bom_ref: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) description: Option<String>,
    pub(crate) organization: OrganizationalEntity,
    pub(crate) energy_source: String,
    pub(crate) energy_provided: Measure,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) external_references: Option<ExternalReferences>,
}

impl From<models::modelcard::EnergyProvider> for EnergyProvider {
    fn from(other: models::modelcard::EnergyProvider) -> Self {
        Self {
            bom_ref: other.bom_ref.map(|r| r.0),
            description: other.description,
            organization: other.organization.into(),
            energy_source: other.energy_source.to_string(),
            energy_provided: other.energy_provided.into(),
            external_references: convert_optional(other.external_references),
        }
    }
}

impl From<EnergyProvider> for models::modelcard::EnergyProvider {
    fn from(other: EnergyProvider) -> Self {
        Self {
            bom_ref: other.bom_ref.map(models::bom::BomReference::new),
            description: other.description,
            organization: other.organization.into(),
            energy_source: models::modelcard::EnergySource::new_unchecked(other.energy_source),
            energy_provided: other.energy_provided.into(),
            external_references: convert_optional(other.external_references),
        }
    }
}

const DESCRIPTION_TAG: &str = "description";
const ORGANIZATION_TAG: &str = "organization";
const ENERGY_SOURCE_TAG: &str = "energySource";
const ENERGY_PROVIDED_TAG: &str = "energyProvided";
const EXTERNAL_REFERENCES_TAG: &str = "externalReferences";

impl ToInnerXml for EnergyProvider {
    fn write_xml_named_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
        tag: &str,
    ) -> Result<(), crate::errors::XmlWriteError> {
        let mut start_tag = writer::XmlEvent::start_element(tag);
        if let Some(bom_ref) = &self.bom_ref {
            start_tag = start_tag.attr(BOM_REF_ATTR, bom_ref);
        }
        writer.write(start_tag).map_err(to_xml_write_error(tag))?;

        write_simple_option_tag(writer, DESCRIPTION_TAG, &self.description)?;
        self.organization
            .write_xml_named_element(writer, ORGANIZATION_TAG)?;
        write_simple_tag(writer, ENERGY_SOURCE_TAG, &self.energy_source)?;
        self.energy_provided
            .write_xml_named_element(writer, ENERGY_PROVIDED_TAG)?;

        if let Some(external_references) = &self.external_references {
            external_references.write_xml_element(writer)?;
        }

        write_close_tag(writer, tag)
    }
}

impl FromXml for EnergyProvider {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &OwnedName,
        attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let bom_ref = optional_attribute(attributes, BOM_REF_ATTR);
        let mut description: Option<String> = None;
        let mut organization: Option<OrganizationalEntity> = None;
        let mut energy_source: Option<String> = None;
        let mut energy_provided: Option<Measure> = None;
        let mut external_references: Option<ExternalReferences> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == DESCRIPTION_TAG =>
                {
                    description = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == ORGANIZATION_TAG => {
                    organization = Some(OrganizationalEntity::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?);
                }

                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == ENERGY_SOURCE_TAG =>
                {
                    energy_source = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == ENERGY_PROVIDED_TAG => {
                    energy_provided =
                        Some(Measure::read_xml_element(event_reader, &name, &attributes)?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == EXTERNAL_REFERENCES_TAG => {
                    external_references = Some(ExternalReferences::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                unexpected => return Err(unexpected_element_error(element_name, unexpected)),
            }
        }

        let organization = organization
            .ok_or_else(|| XmlReadError::required_data_missing(ORGANIZATION_TAG, element_name))?;
        let energy_source = energy_source
            .ok_or_else(|| XmlReadError::required_data_missing(ENERGY_SOURCE_TAG, element_name))?;
        let energy_provided = energy_provided.ok_or_else(|| {
            XmlReadError::required_data_missing(ENERGY_PROVIDED_TAG, element_name)
        })?;

        Ok(Self {
            bom_ref,
            description,
            organization,
            energy_source,
            energy_provided,
            external_references,
        })
    }
}

/// An `energyMeasure` or a `co2Measure`. Both are a value and a unit, and only differ in which
/// unit is allowed.
#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
pub(crate) struct Measure {
    #[serde(serialize_with = "serialize_measure_value")]
    pub(crate) value: f64,
    pub(crate) unit: String,
}

impl From<models::modelcard::EnergyMeasure> for Measure {
    fn from(other: models::modelcard::EnergyMeasure) -> Self {
        Self {
            value: other.value.0,
            unit: other.unit.to_string(),
        }
    }
}

impl From<Measure> for models::modelcard::EnergyMeasure {
    fn from(other: Measure) -> Self {
        Self {
            value: OrderedFloat(other.value),
            unit: models::modelcard::EnergyUnit::new_unchecked(other.unit),
        }
    }
}

impl From<models::modelcard::Co2Measure> for Measure {
    fn from(other: models::modelcard::Co2Measure) -> Self {
        Self {
            value: other.value.0,
            unit: other.unit.to_string(),
        }
    }
}

impl From<Measure> for models::modelcard::Co2Measure {
    fn from(other: Measure) -> Self {
        Self {
            value: OrderedFloat(other.value),
            unit: models::modelcard::Co2Unit::new_unchecked(other.unit),
        }
    }
}

const UNIT_TAG: &str = "unit";

impl ToInnerXml for Measure {
    fn write_xml_named_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
        tag: &str,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, tag)?;
        write_simple_tag(writer, VALUE_TAG, &self.value.to_string())?;
        write_simple_tag(writer, UNIT_TAG, &self.unit)?;
        write_close_tag(writer, tag)
    }
}

impl FromXml for Measure {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut value: Option<f64> = None;
        let mut unit: Option<String> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement { name, .. } if name.local_name == VALUE_TAG => {
                    let content = read_simple_tag(event_reader, &name)?;
                    value = Some(content.trim().parse::<f64>().map_err(|_| {
                        XmlReadError::InvalidParseError {
                            value: content.clone(),
                            data_type: "xs:decimal".to_string(),
                            element: name.local_name.clone(),
                        }
                    })?);
                }

                reader::XmlEvent::StartElement { name, .. } if name.local_name == UNIT_TAG => {
                    unit = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }

                unexpected => return Err(unexpected_element_error(element_name, unexpected)),
            }
        }

        let value =
            value.ok_or_else(|| XmlReadError::required_data_missing(VALUE_TAG, element_name))?;
        let unit =
            unit.ok_or_else(|| XmlReadError::required_data_missing(UNIT_TAG, element_name))?;

        Ok(Self { value, unit })
    }
}

/// Writes whole numbers without a fractional part, so that a measure written as `100` in the
/// input is written as `100` again, instead of `100.0`.
fn serialize_measure_value<S: serde::Serializer>(
    value: &f64,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    // Integers up to 2^53 are exactly representable, so the conversion loses nothing.
    const MAX_EXACT_INTEGER: f64 = 9_007_199_254_740_992.0;
    if value.fract() == 0.0 && value.abs() <= MAX_EXACT_INTEGER {
        serializer.serialize_i64(*value as i64)
    } else {
        serializer.serialize_f64(*value)
    }
}

#[cfg(test)]
pub(crate) mod test {
    use pretty_assertions::assert_eq;

    use crate::{
        models,
        prelude::{NormalizedString, Uri},
        specs::{
            common::bom_reference::BomReference,
            common::organization::{OrganizationalContact, OrganizationalEntity},
            v1_6::{
                attachment::Attachment,
                component_data::{ComponentData, DataContents, Graphic, GraphicsCollection},
                data_governance::{DataGovernance, DataGovernanceResponsibleParty},
                modelcard::{
                    ConfidenceInterval, Considerations, Dataset, Datasets, EnergyConsumption,
                    EnergyProvider, EnvironmentalConsiderations, FairnessAssessment, Inputs,
                    MLParameter, Measure, ModelCard, ModelParameters, ModelParametersApproach,
                    Outputs, PerformanceMetric, PerformanceMetrics, QuantitativeAnalysis, Risk,
                },
            },
        },
        xml::test::{
            read_element_from_string, write_element_to_string, write_named_element_to_string,
        },
    };

    pub(crate) fn example_modelcard() -> ModelCard {
        ModelCard {
            bom_ref: Some("modelcard-1".to_string()),
            model_parameters: Some(example_model_parameters()),
            quantitative_analysis: Some(super::QuantitativeAnalysis {
                performance_metrics: Some(PerformanceMetrics(vec![PerformanceMetric {
                    metric_type: Some("metric-1".to_string()),
                    value: Some("metric value".to_string()),
                    slice: None,
                    confidence_interval: Some(ConfidenceInterval {
                        lower_bound: Some("low".to_string()),
                        upper_bound: Some("high".to_string()),
                    }),
                }])),
                graphics: Some(GraphicsCollection {
                    description: Some("Graphic Desc".to_string()),
                    collection: Some(
                        vec![Graphic {
                            name: Some("Graphic A".to_string()),
                            image: Some(Attachment {
                                content: "1234".to_string(),
                                content_type: None,
                                encoding: None,
                            }),
                        }]
                        .into(),
                    ),
                }),
            }),
            considerations: None,
            properties: None,
        }
    }

    pub(crate) fn corresponding_modelcard() -> models::modelcard::ModelCard {
        models::modelcard::ModelCard {
            bom_ref: Some(models::bom::BomReference::new("modelcard-1")),
            model_parameters: Some(corresponding_model_parameters()),
            quantitative_analysis: Some(models::modelcard::QuantitativeAnalysis {
                performance_metrics: Some(models::modelcard::PerformanceMetrics(vec![
                    models::modelcard::PerformanceMetric {
                        metric_type: Some("metric-1".to_string()),
                        value: Some("metric value".to_string()),
                        slice: None,
                        confidence_interval: Some(models::modelcard::ConfidenceInterval {
                            lower_bound: Some("low".to_string()),
                            upper_bound: Some("high".to_string()),
                        }),
                    },
                ])),
                graphics: Some(models::component_data::GraphicsCollection {
                    description: Some("Graphic Desc".to_string()),
                    collection: Some(vec![models::component_data::Graphic {
                        name: Some("Graphic A".to_string()),
                        image: Some(models::attachment::Attachment {
                            content: "1234".to_string(),
                            content_type: None,
                            encoding: None,
                        }),
                    }]),
                }),
            }),
            considerations: None,
            properties: None,
        }
    }

    pub(crate) fn example_governance() -> DataGovernance {
        DataGovernance {
            custodians: None,
            stewards: None,
            owners: Some(vec![DataGovernanceResponsibleParty::Contact(
                OrganizationalContact {
                    bom_ref: Some("contact-1".to_string()),
                    name: Some("Contact".to_string()),
                    email: Some("contact@example.com".to_string()),
                    phone: None,
                },
            )]),
        }
    }

    pub(crate) fn corresponding_governance() -> models::data_governance::DataGovernance {
        models::data_governance::DataGovernance {
            custodians: None,
            stewards: None,
            owners: Some(vec![
                models::data_governance::DataGovernanceResponsibleParty::Contact(
                    models::organization::OrganizationalContact {
                        bom_ref: Some(models::bom::BomReference::new("contact-1")),
                        name: Some(NormalizedString::new("Contact")),
                        email: Some(NormalizedString::new("contact@example.com")),
                        phone: None,
                    },
                ),
            ]),
        }
    }

    pub(crate) fn example_model_parameters() -> ModelParameters {
        ModelParameters {
            approach: Some(ModelParametersApproach {
                approach_type: Some("supervised".to_string()),
            }),
            task: Some("Task".to_string()),
            architecture_family: Some("Architecture".to_string()),
            model_architecture: Some("Model".to_string()),
            datasets: Some(Datasets(vec![Dataset::Component(ComponentData {
                bom_ref: Some(BomReference::new("dataset-1")),
                data_type: "dataset".to_string(),
                name: Some("Training Data".to_string()),
                contents: Some(DataContents {
                    attachment: None,
                    url: Some("https://example.com/path/to/dataset".to_string()),
                    properties: None,
                }),
                classification: Some("public".to_string()),
                sensitive_data: None,
                graphics: None,
                description: None,
                governance: Some(example_governance()),
            })])),
            inputs: Some(Inputs(vec![MLParameter::new("string")])),
            outputs: Some(Outputs(vec![MLParameter::new("image")])),
        }
    }

    pub(crate) fn corresponding_model_parameters() -> models::modelcard::ModelParameters {
        models::modelcard::ModelParameters {
            approach: Some(models::modelcard::ModelParametersApproach::new(
                "supervised",
            )),
            task: Some("Task".to_string()),
            architecture_family: Some("Architecture".to_string()),
            model_architecture: Some("Model".to_string()),
            datasets: Some(models::modelcard::Datasets(vec![
                models::modelcard::Dataset::Component(models::component_data::ComponentData {
                    bom_ref: Some(models::bom::BomReference::new("dataset-1")),
                    data_type: models::component_data::ComponentDataType::Dataset,
                    name: Some("Training Data".to_string()),
                    contents: Some(models::component_data::DataContents {
                        attachment: None,
                        url: Some(Uri("https://example.com/path/to/dataset".to_string())),
                        properties: None,
                    }),
                    classification: Some("public".to_string()),
                    sensitive_data: None,
                    graphics: None,
                    description: None,
                    governance: Some(corresponding_governance()),
                }),
            ])),
            inputs: Some(models::modelcard::Inputs(vec![
                models::modelcard::MLParameter::new("string"),
            ])),
            outputs: Some(models::modelcard::Outputs(vec![
                models::modelcard::MLParameter::new("image"),
            ])),
        }
    }

    #[test]
    fn it_should_write_xml_model_card() {
        let xml_output = write_element_to_string(example_modelcard());
        insta::assert_snapshot!(xml_output);
    }

    #[test]
    fn it_should_write_xml_data_governance() {
        const GOVERNANCE_TAG: &str = "governance";
        let xml_output = write_named_element_to_string(example_governance(), GOVERNANCE_TAG);
        insta::assert_snapshot!(xml_output);
    }

    #[test]
    fn it_should_write_xml_model_parameters() {
        let xml_output = write_element_to_string(example_model_parameters());
        insta::assert_snapshot!(xml_output);
    }

    #[test]
    fn it_should_read_confidence_interval() {
        let input = r#"
<confidenceInterval>
  <lowerBound>The lower bound</lowerBound>
  <upperBound>The upper bound</upperBound>
</confidenceInterval>
"#;
        let actual: ConfidenceInterval = read_element_from_string(input);
        let expected = ConfidenceInterval {
            lower_bound: Some("The lower bound".to_string()),
            upper_bound: Some("The upper bound".to_string()),
        };
        assert_eq!(expected, actual);
    }

    #[test]
    fn it_should_read_xml_quantitative_analysis() {
        let input = r#"
<quantitativeAnalysis>
  <performanceMetrics>
    <performanceMetric>
      <type>The type of performance metric</type>
      <value>The value of the performance metric</value>
      <slice>The name of the slice this metric was computed on. By default, assume this metric is not sliced</slice>
      <confidenceInterval>
        <lowerBound>The lower bound of the confidence interval</lowerBound>
        <upperBound>The upper bound of the confidence interval</upperBound>
      </confidenceInterval>
    </performanceMetric>
  </performanceMetrics>
  <graphics>
    <description>Performance images</description>
    <collection>
      <graphic>
        <name>FID vs CLIP Scores on 512x512 samples for different v1-versions</name>
        <image encoding="base64" content-type="image/jpeg">1234</image>
      </graphic>
    </collection>
  </graphics>
</quantitativeAnalysis>
"#;
        let actual: QuantitativeAnalysis = read_element_from_string(input);
        let expected = QuantitativeAnalysis {
            performance_metrics: Some(PerformanceMetrics(vec![PerformanceMetric {
                metric_type: Some("The type of performance metric".to_string()),
                value: Some("The value of the performance metric".to_string()),
                slice: Some("The name of the slice this metric was computed on. By default, assume this metric is not sliced".to_string()),
                confidence_interval: Some(ConfidenceInterval {
                    lower_bound: Some("The lower bound of the confidence interval".to_string()),
                    upper_bound: Some("The upper bound of the confidence interval".to_string())
                })
            }])),
            graphics: Some(GraphicsCollection {
                description: Some("Performance images".to_string()),
                collection: Some(vec![Graphic {
                    name: Some(
                        "FID vs CLIP Scores on 512x512 samples for different v1-versions"
                            .to_string(),
                    ),
                    image: Some(Attachment {
                        content: "1234".to_string(),
                        content_type: Some("image/jpeg".to_string()),
                        encoding: Some("base64".to_string()),
                    }),
                }].into()),
            }),
        };
        assert_eq!(expected, actual);
    }

    #[test]
    fn it_should_read_xml_image_attachment() {
        let input = r#"
<image encoding="base64" content-type="image/jpeg">abcdefgh</image>
"#;
        let actual: Attachment = read_element_from_string(input);
        let expected = Attachment {
            content: "abcdefgh".to_string(),
            content_type: Some("image/jpeg".to_string()),
            encoding: Some("base64".to_string()),
        };
        assert_eq!(expected, actual);
    }

    #[test]
    fn it_should_read_xml_graphic() {
        let input = r#"
<graphic>
  <name>FID vs CLIP Scores on 512x512 samples for different v1-versions</name>
  <image encoding="base64" content-type="image/jpeg">abcdefgh</image>
</graphic>
"#;
        let actual: Graphic = read_element_from_string(input);
        let expected = Graphic {
            name: Some(
                "FID vs CLIP Scores on 512x512 samples for different v1-versions".to_string(),
            ),
            image: Some(Attachment {
                content: "abcdefgh".to_string(),
                content_type: Some("image/jpeg".to_string()),
                encoding: Some("base64".to_string()),
            }),
        };
        assert_eq!(expected, actual);
    }

    #[test]
    fn it_should_read_xml_graphics() {
        let input = r#"
<graphics>
  <description>Performance images</description>
  <collection>
    <graphic>
      <name>FID vs CLIP Scores on 512x512 samples for different v1-versions</name>
      <image encoding="base64" content-type="image/jpeg">abcdefgh</image>
    </graphic>
  </collection>
</graphics>
"#;
        let actual: GraphicsCollection = read_element_from_string(input);
        let expected = GraphicsCollection {
            description: Some("Performance images".to_string()),
            collection: Some(
                vec![Graphic {
                    name: Some(
                        "FID vs CLIP Scores on 512x512 samples for different v1-versions"
                            .to_string(),
                    ),
                    image: Some(Attachment {
                        content: "abcdefgh".to_string(),
                        content_type: Some("image/jpeg".to_string()),
                        encoding: Some("base64".to_string()),
                    }),
                }]
                .into(),
            ),
        };
        assert_eq!(expected, actual);
    }

    #[test]
    fn it_should_read_xml_ml_parameter() {
        let input = r#"
<input>
  <format>string</format>
</input>
"#;
        let actual: MLParameter = read_element_from_string(input);
        let expected = MLParameter::new("string");
        assert_eq!(expected, actual);
    }

    #[test]
    fn it_should_parse_xml_inputs() {
        let input = r#"
<inputs>
  <input>
    <format>string</format>
  </input>
  <input>
    <format>input</format>
  </input>
</inputs>
"#;
        let actual: Inputs = read_element_from_string(input);
        let expected = Inputs(vec![MLParameter::new("string"), MLParameter::new("input")]);
        assert_eq!(expected, actual);
    }

    #[test]
    fn it_should_read_xml_governance() {
        let input = r#"
<governance>
  <owners>
    <owner>
      <organization>
        <name>Organization 1</name>
      </organization>
    </owner>
  </owners>
  <custodians>
    <custodian>
      <contact bom-ref="custodian-1">
        <name>Custodian 1</name>
        <email>custodian@example.com</email>
      </contact>
    </custodian>
  </custodians>
</governance>
"#;
        let actual: DataGovernance = read_element_from_string(input);
        let expected = DataGovernance {
            custodians: Some(vec![DataGovernanceResponsibleParty::Contact(
                OrganizationalContact {
                    bom_ref: Some("custodian-1".to_string()),
                    name: Some("Custodian 1".to_string()),
                    email: Some("custodian@example.com".to_string()),
                    phone: None,
                },
            )]),
            stewards: None,
            owners: Some(vec![DataGovernanceResponsibleParty::Organization(
                OrganizationalEntity::new("Organization 1"),
            )]),
        };
        assert_eq!(expected, actual);
    }

    #[test]
    fn it_should_read_xml_dataset() {
        let input = r#"
<dataset bom-ref="dataset-a">
  <type>dataset</type>
  <name>Training Data</name>
  <contents>
    <url>https://example.com/path/to/dataset</url>
  </contents>
  <classification>public</classification>
  <description>data description</description>
  <governance>
    <owners>
      <owner>
        <organization>
          <name>Organization name</name>
        </organization>
      </owner>
    </owners>
  </governance>
</dataset>
"#;
        let actual: Dataset = read_element_from_string(input);
        let expected = Dataset::Component(ComponentData {
            bom_ref: Some(BomReference::new("dataset-a")),
            data_type: "dataset".to_string(),
            name: Some("Training Data".to_string()),
            contents: Some(DataContents {
                attachment: None,
                url: Some("https://example.com/path/to/dataset".to_string()),
                properties: None,
            }),
            sensitive_data: None,
            classification: Some("public".to_string()),
            graphics: None,
            description: Some("data description".to_string()),
            governance: Some(DataGovernance {
                custodians: None,
                stewards: None,
                owners: Some(vec![DataGovernanceResponsibleParty::Organization(
                    OrganizationalEntity::new("Organization name"),
                )]),
            }),
        });
        assert_eq!(expected, actual);
    }

    #[test]
    fn it_should_read_json_datasets() {
        let input = r#"
[
  {
    "type": "dataset",
    "name": "Training Data",
    "contents": {
      "url": "https://example.com/path/to/dataset"
    },
    "classification": "public"
  }
]
"#;
        let actual: Datasets = serde_json::from_str(input).expect("Failed to parse JSON");
        let expected = Datasets(vec![Dataset::Component(ComponentData {
            bom_ref: None,
            data_type: "dataset".to_string(),
            name: Some("Training Data".to_string()),
            contents: Some(DataContents {
                attachment: None,
                url: Some("https://example.com/path/to/dataset".to_string()),
                properties: None,
            }),
            classification: Some("public".to_string()),
            sensitive_data: None,
            graphics: None,
            description: None,
            governance: None,
        })]);
        assert_eq!(expected, actual);
    }

    #[test]
    fn it_should_read_xml_model_parameters_approach() {
        let input = r#"
<approach>
  <type>supervised</type>
</approach>
"#;
        let actual: ModelParametersApproach = read_element_from_string(input);
        let expected = ModelParametersApproach {
            approach_type: Some("supervised".to_string()),
        };
        assert_eq!(expected, actual);
    }

    #[test]
    fn it_should_read_xml_model_parameters() {
        let input = r#"
<modelParameters>
  <approach>
    <type>supervised</type>
  </approach>
  <task>Task</task>
  <architectureFamily>Architecture</architectureFamily>
  <modelArchitecture>Model</modelArchitecture>
</modelParameters>
"#;
        let actual: ModelParameters = read_element_from_string(input);
        let expected = ModelParameters {
            approach: Some(ModelParametersApproach {
                approach_type: Some("supervised".to_string()),
            }),
            task: Some("Task".to_string()),
            architecture_family: Some("Architecture".to_string()),
            model_architecture: Some("Model".to_string()),
            datasets: None,
            inputs: None,
            outputs: None,
        };
        assert_eq!(expected, actual);
    }

    #[test]
    fn it_should_read_xml_model_card() {
        let input = r#"
<modelCard>
  <modelParameters>
    <approach>
      <type>supervised</type>
    </approach>
    <task>Task</task>
    <architectureFamily>Architecture</architectureFamily>
    <modelArchitecture>Model</modelArchitecture>
    <datasets>
      <dataset>
        <type>dataset</type>
        <name>Training Data</name>
        <contents>
          <url>https://example.com/path/to/dataset</url>
        </contents>
        <classification>public</classification>
      </dataset>
    </datasets>
    <inputs>
      <input><format>string</format></input>
    </inputs>
    <outputs>
      <output><format>image</format></output>
    </outputs>
  </modelParameters>
</modelCard>
"#;
        let actual: ModelCard = read_element_from_string(input);
        let expected = ModelCard {
            bom_ref: None,
            model_parameters: Some(ModelParameters {
                approach: Some(ModelParametersApproach {
                    approach_type: Some("supervised".to_string()),
                }),
                task: Some("Task".to_string()),
                architecture_family: Some("Architecture".to_string()),
                model_architecture: Some("Model".to_string()),
                datasets: Some(Datasets(vec![Dataset::Component(ComponentData {
                    bom_ref: None,
                    data_type: "dataset".to_string(),
                    name: Some("Training Data".to_string()),
                    contents: Some(DataContents {
                        attachment: None,
                        url: Some("https://example.com/path/to/dataset".to_string()),
                        properties: None,
                    }),
                    classification: Some("public".to_string()),
                    sensitive_data: None,
                    graphics: None,
                    description: None,
                    governance: None,
                })])),
                inputs: Some(Inputs(vec![MLParameter::new("string")])),
                outputs: Some(Outputs(vec![MLParameter::new("image")])),
            }),
            quantitative_analysis: None,
            considerations: None,
            properties: None,
        };
        assert_eq!(expected, actual);
    }

    #[test]
    fn it_should_read_xml_bom_ref_attribute_in_modelcard() {
        let input = r#"
<modelCard bom-ref="modelcard-1">
</modelCard>
        "#;
        let actual: ModelCard = read_element_from_string(input);
        let expected = ModelCard {
            bom_ref: Some("modelcard-1".to_string()),
            model_parameters: None,
            quantitative_analysis: None,
            considerations: None,
            properties: None,
        };
        assert_eq!(expected, actual);
    }
    pub(crate) fn example_considerations() -> Considerations {
        Considerations {
            users: Some(vec!["Data scientists".to_string()]),
            use_cases: Some(vec!["Image generation".to_string()]),
            technical_limitations: Some(vec!["Limited resolution".to_string()]),
            performance_tradeoffs: Some(vec!["Speed over accuracy".to_string()]),
            ethical_considerations: Some(vec![Risk {
                name: Some("Bias".to_string()),
                mitigation_strategy: Some("Balanced training data".to_string()),
            }]),
            environmental_considerations: None,
            fairness_assessments: Some(vec![FairnessAssessment {
                group_at_risk: Some("Minorities".to_string()),
                benefits: Some("Representation".to_string()),
                harms: Some("Stereotyping".to_string()),
                mitigation_strategy: Some("Review".to_string()),
            }]),
        }
    }

    pub(crate) fn corresponding_considerations() -> models::modelcard::Considerations {
        models::modelcard::Considerations {
            users: Some(vec!["Data scientists".to_string()]),
            use_cases: Some(vec!["Image generation".to_string()]),
            technical_limitations: Some(vec!["Limited resolution".to_string()]),
            performance_tradeoffs: Some(vec!["Speed over accuracy".to_string()]),
            ethical_considerations: Some(vec![models::modelcard::Risk {
                name: Some("Bias".to_string()),
                mitigation_strategy: Some("Balanced training data".to_string()),
            }]),
            environmental_considerations: None,
            fairness_assessments: Some(vec![models::modelcard::FairnessAssessment {
                group_at_risk: Some("Minorities".to_string()),
                benefits: Some("Representation".to_string()),
                harms: Some("Stereotyping".to_string()),
                mitigation_strategy: Some("Review".to_string()),
            }]),
        }
    }

    const CONSIDERATIONS_JSON: &str = r#"{
  "users": ["Data scientists"],
  "useCases": ["Image generation"],
  "technicalLimitations": ["Limited resolution"],
  "performanceTradeoffs": ["Speed over accuracy"],
  "ethicalConsiderations": [
    { "name": "Bias", "mitigationStrategy": "Balanced training data" }
  ],
  "fairnessAssessments": [
    {
      "groupAtRisk": "Minorities",
      "benefits": "Representation",
      "harms": "Stereotyping",
      "mitigationStrategy": "Review"
    }
  ]
}"#;

    #[test]
    fn it_should_read_json_considerations() {
        let actual: Considerations =
            serde_json::from_str(CONSIDERATIONS_JSON).expect("Failed to parse JSON");
        assert_eq!(example_considerations(), actual);
    }

    #[test]
    fn it_should_write_json_considerations() {
        let actual = serde_json::to_value(example_considerations()).unwrap();
        let expected: serde_json::Value = serde_json::from_str(CONSIDERATIONS_JSON).unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    fn it_should_convert_considerations_to_and_from_the_model() {
        let model: models::modelcard::Considerations = example_considerations().into();
        assert_eq!(corresponding_considerations(), model);
        assert_eq!(example_considerations(), Considerations::from(model));
    }
    const CONSIDERATIONS_XML: &str = r#"
<considerations>
  <users>
    <user>Data scientists</user>
  </users>
  <useCases>
    <useCase>Image generation</useCase>
  </useCases>
  <technicalLimitations>
    <technicalLimitation>Limited resolution</technicalLimitation>
  </technicalLimitations>
  <performanceTradeoffs>
    <performanceTradeoff>Speed over accuracy</performanceTradeoff>
  </performanceTradeoffs>
  <ethicalConsiderations>
    <ethicalConsideration>
      <name>Bias</name>
      <mitigationStrategy>Balanced training data</mitigationStrategy>
    </ethicalConsideration>
  </ethicalConsiderations>
  <fairnessAssessments>
    <fairnessAssessment>
      <groupAtRisk>Minorities</groupAtRisk>
      <benefits>Representation</benefits>
      <harms>Stereotyping</harms>
      <mitigationStrategy>Review</mitigationStrategy>
    </fairnessAssessment>
  </fairnessAssessments>
</considerations>
"#;

    #[test]
    fn it_should_read_xml_considerations() {
        let actual: Considerations = read_element_from_string(CONSIDERATIONS_XML);
        assert_eq!(example_considerations(), actual);
    }

    #[test]
    fn it_should_write_xml_considerations() {
        let xml_output = write_element_to_string(example_considerations());
        insta::assert_snapshot!(xml_output);
        let actual: Considerations = read_element_from_string(xml_output);
        assert_eq!(example_considerations(), actual);
    }

    #[test]
    fn it_should_read_xml_considerations_in_model_card() {
        let input = format!("<modelCard>{CONSIDERATIONS_XML}</modelCard>");
        let actual: ModelCard = read_element_from_string(input);
        assert_eq!(Some(example_considerations()), actual.considerations);
    }
    #[test]
    fn it_should_read_xml_properties_in_model_card() {
        let input = r#"
<modelCard>
  <properties>
    <property name="modelcard:custom-property">custom-value</property>
  </properties>
</modelCard>
"#;
        let actual: ModelCard = read_element_from_string(input);
        let expected = crate::specs::common::property::Properties(vec![
            crate::specs::common::property::Property {
                name: "modelcard:custom-property".to_string(),
                value: Some("custom-value".to_string()),
            },
        ]);
        assert_eq!(Some(expected), actual.properties);
    }
    pub(crate) fn example_environmental_considerations() -> EnvironmentalConsiderations {
        EnvironmentalConsiderations {
            energy_consumptions: Some(vec![EnergyConsumption {
                activity: "training".to_string(),
                energy_providers: vec![EnergyProvider {
                    bom_ref: Some("provider-1".to_string()),
                    description: Some("Data center, US-East".to_string()),
                    organization: OrganizationalEntity::new("Energy Inc"),
                    energy_source: "natural-gas".to_string(),
                    energy_provided: Measure {
                        value: 0.4,
                        unit: "kWh".to_string(),
                    },
                    external_references: None,
                }],
                activity_energy_cost: Measure {
                    value: 100.0,
                    unit: "kWh".to_string(),
                },
                co2_cost_equivalent: Some(Measure {
                    value: 31.22,
                    unit: "tCO2eq".to_string(),
                }),
                co2_cost_offset: Some(Measure {
                    value: 3.0,
                    unit: "tCO2eq".to_string(),
                }),
                properties: Some(crate::specs::common::property::Properties(vec![
                    crate::specs::common::property::Property {
                        name: "region".to_string(),
                        value: Some("us-east".to_string()),
                    },
                ])),
            }]),
            properties: None,
        }
    }

    pub(crate) fn corresponding_environmental_considerations(
    ) -> models::modelcard::EnvironmentalConsiderations {
        models::modelcard::EnvironmentalConsiderations {
            energy_consumptions: Some(vec![models::modelcard::EnergyConsumption {
                activity: models::modelcard::EnergyActivity::Training,
                energy_providers: vec![models::modelcard::EnergyProvider {
                    bom_ref: Some(models::bom::BomReference::new("provider-1")),
                    description: Some("Data center, US-East".to_string()),
                    organization: models::organization::OrganizationalEntity::new("Energy Inc"),
                    energy_source: models::modelcard::EnergySource::NaturalGas,
                    energy_provided: models::modelcard::EnergyMeasure::kilowatt_hours(0.4),
                    external_references: None,
                }],
                activity_energy_cost: models::modelcard::EnergyMeasure::kilowatt_hours(100.0),
                co2_cost_equivalent: Some(models::modelcard::Co2Measure::tonnes_co2_equivalent(
                    31.22,
                )),
                co2_cost_offset: Some(models::modelcard::Co2Measure::tonnes_co2_equivalent(3.0)),
                properties: Some(models::property::Properties(vec![
                    models::property::Property {
                        name: "region".to_string(),
                        value: Some(NormalizedString::new("us-east")),
                    },
                ])),
            }]),
            properties: None,
        }
    }

    const ENVIRONMENTAL_CONSIDERATIONS_JSON: &str = r#"{
  "energyConsumptions": [
    {
      "activity": "training",
      "energyProviders": [
        {
          "bom-ref": "provider-1",
          "description": "Data center, US-East",
          "organization": { "name": "Energy Inc" },
          "energySource": "natural-gas",
          "energyProvided": { "value": 0.4, "unit": "kWh" }
        }
      ],
      "activityEnergyCost": { "value": 100, "unit": "kWh" },
      "co2CostEquivalent": { "value": 31.22, "unit": "tCO2eq" },
      "co2CostOffset": { "value": 3, "unit": "tCO2eq" },
      "properties": [{ "name": "region", "value": "us-east" }]
    }
  ]
}"#;

    const ENVIRONMENTAL_CONSIDERATIONS_XML: &str = r#"
<environmentalConsiderations>
  <energyConsumptions>
    <energyConsumption>
      <activity>training</activity>
      <energyProviders bom-ref="provider-1">
        <description>Data center, US-East</description>
        <organization>
          <name>Energy Inc</name>
        </organization>
        <energySource>natural-gas</energySource>
        <energyProvided>
          <value>0.4</value>
          <unit>kWh</unit>
        </energyProvided>
      </energyProviders>
      <activityEnergyCost>
        <value>100</value>
        <unit>kWh</unit>
      </activityEnergyCost>
      <co2CostEquivalent>
        <value>31.22</value>
        <unit>tCO2eq</unit>
      </co2CostEquivalent>
      <co2CostOffset>
        <value>3</value>
        <unit>tCO2eq</unit>
      </co2CostOffset>
      <properties>
        <property name="region">us-east</property>
      </properties>
    </energyConsumption>
  </energyConsumptions>
</environmentalConsiderations>
"#;

    #[test]
    fn it_should_read_json_environmental_considerations() {
        let actual: EnvironmentalConsiderations =
            serde_json::from_str(ENVIRONMENTAL_CONSIDERATIONS_JSON).expect("Failed to parse JSON");
        assert_eq!(example_environmental_considerations(), actual);
    }

    #[test]
    fn it_should_write_json_environmental_considerations() {
        // Whole numbers are written back without a fractional part, as they were read.
        let actual = serde_json::to_value(example_environmental_considerations()).unwrap();
        let expected: serde_json::Value =
            serde_json::from_str(ENVIRONMENTAL_CONSIDERATIONS_JSON).unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    fn it_should_convert_environmental_considerations_to_and_from_the_model() {
        let model: models::modelcard::EnvironmentalConsiderations =
            example_environmental_considerations().into();
        assert_eq!(corresponding_environmental_considerations(), model);
        assert_eq!(
            example_environmental_considerations(),
            EnvironmentalConsiderations::from(model)
        );
    }

    #[test]
    fn it_should_reject_json_energy_consumption_without_required_fields() {
        for missing in ["activity", "energyProviders", "activityEnergyCost"] {
            let mut input: serde_json::Value =
                serde_json::from_str(ENVIRONMENTAL_CONSIDERATIONS_JSON).unwrap();
            input["energyConsumptions"][0]
                .as_object_mut()
                .unwrap()
                .remove(missing);
            let result = serde_json::from_value::<EnvironmentalConsiderations>(input);
            assert!(result.is_err(), "accepted a consumption without {missing}");
        }
    }

    #[test]
    fn it_should_reject_json_energy_provider_without_required_fields() {
        for missing in ["organization", "energySource", "energyProvided"] {
            let mut input: serde_json::Value =
                serde_json::from_str(ENVIRONMENTAL_CONSIDERATIONS_JSON).unwrap();
            input["energyConsumptions"][0]["energyProviders"][0]
                .as_object_mut()
                .unwrap()
                .remove(missing);
            let result = serde_json::from_value::<EnvironmentalConsiderations>(input);
            assert!(result.is_err(), "accepted a provider without {missing}");
        }
    }

    #[test]
    fn it_should_read_xml_environmental_considerations() {
        let actual: EnvironmentalConsiderations =
            read_element_from_string(ENVIRONMENTAL_CONSIDERATIONS_XML);
        assert_eq!(example_environmental_considerations(), actual);
    }

    #[test]
    fn it_should_write_xml_environmental_considerations() {
        let xml_output = write_element_to_string(example_environmental_considerations());
        insta::assert_snapshot!(xml_output);
        let actual: EnvironmentalConsiderations = read_element_from_string(xml_output);
        assert_eq!(example_environmental_considerations(), actual);
    }

    #[test]
    fn it_should_read_xml_energy_consumptions_spread_over_several_wrappers() {
        let input = r#"
<environmentalConsiderations>
  <energyConsumptions>
    <energyConsumption>
      <activity>training</activity>
      <energyProviders>
        <organization><name>A</name></organization>
        <energySource>wind</energySource>
        <energyProvided><value>1</value><unit>kWh</unit></energyProvided>
      </energyProviders>
      <activityEnergyCost><value>1</value><unit>kWh</unit></activityEnergyCost>
    </energyConsumption>
  </energyConsumptions>
  <energyConsumptions>
    <energyConsumption>
      <activity>inference</activity>
      <energyProviders>
        <organization><name>B</name></organization>
        <energySource>solar</energySource>
        <energyProvided><value>2</value><unit>kWh</unit></energyProvided>
      </energyProviders>
      <energyProviders>
        <organization><name>C</name></organization>
        <energySource>hydropower</energySource>
        <energyProvided><value>3</value><unit>kWh</unit></energyProvided>
      </energyProviders>
      <activityEnergyCost><value>5</value><unit>kWh</unit></activityEnergyCost>
    </energyConsumption>
  </energyConsumptions>
</environmentalConsiderations>
"#;
        let actual: EnvironmentalConsiderations = read_element_from_string(input);
        let consumptions = actual.energy_consumptions.unwrap();
        assert_eq!(
            vec!["training", "inference"],
            consumptions
                .iter()
                .map(|c| c.activity.as_str())
                .collect::<Vec<_>>()
        );
        assert_eq!(2, consumptions[1].energy_providers.len());
    }

    #[test]
    fn it_should_reject_xml_energy_consumption_without_a_provider() {
        use crate::xml::FromXml;

        let input = r#"
<energyConsumption>
  <activity>training</activity>
  <activityEnergyCost><value>1</value><unit>kWh</unit></activityEnergyCost>
</energyConsumption>
"#;
        let mut event_reader = xml::EventReader::new_with_config(
            input.as_bytes(),
            xml::ParserConfig::default().trim_whitespace(true),
        );
        event_reader.next().unwrap();
        let xml::reader::XmlEvent::StartElement {
            name, attributes, ..
        } = event_reader.next().unwrap()
        else {
            panic!("expected a start element");
        };
        let result = EnergyConsumption::read_xml_element(&mut event_reader, &name, &attributes);
        assert!(matches!(
            result,
            Err(crate::errors::XmlReadError::RequiredDataMissing { .. })
        ));
    }

    #[test]
    fn it_should_read_and_write_xml_considerations_with_environmental_considerations() {
        let considerations = Considerations {
            environmental_considerations: Some(example_environmental_considerations()),
            ..example_considerations()
        };
        let xml_output = write_element_to_string(considerations);
        // The XSD puts `environmentalConsiderations` between ethical considerations and fairness
        // assessments.
        let ethical = xml_output.find("<ethicalConsiderations>").unwrap();
        let environmental = xml_output.find("<environmentalConsiderations>").unwrap();
        let fairness = xml_output.find("<fairnessAssessments>").unwrap();
        assert!(ethical < environmental && environmental < fairness);

        let actual: Considerations = read_element_from_string(xml_output);
        assert_eq!(
            Some(example_environmental_considerations()),
            actual.environmental_considerations
        );
    }
}
