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

use crate::{
    prelude::{Validate, ValidationResult},
    validation::{ValidationContext, ValidationError},
};

use super::{
    bom::{BomReference, SpecVersion},
    component_data::{ComponentData, GraphicsCollection},
    external_reference::ExternalReferences,
    organization::OrganizationalEntity,
    property::Properties,
};

/// This model was added in spec version 1.5
///
/// For more details see: https://cyclonedx.org/docs/1.5/json/#metadata_component_modelCard
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ModelCard {
    pub bom_ref: Option<BomReference>,
    pub model_parameters: Option<ModelParameters>,
    pub quantitative_analysis: Option<QuantitativeAnalysis>,
    pub considerations: Option<Considerations>,
    pub properties: Option<Properties>,
}

impl Validate for ModelCard {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_struct_option("model_parameters", self.model_parameters.as_ref(), version)
            .add_struct_option(
                "quantitative_analysis",
                self.quantitative_analysis.as_ref(),
                version,
            )
            .add_struct_option("considerations", self.considerations.as_ref(), version)
            .add_struct_option("properties", self.properties.as_ref(), version)
            .into()
    }
}

/// This model was added in spec version 1.5.
///
/// For more details see: https://cyclonedx.org/docs/1.5/json/#metadata_component_modelCard_modelParameters
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ModelParameters {
    pub approach: Option<ModelParametersApproach>,
    pub task: Option<String>,
    pub architecture_family: Option<String>,
    pub model_architecture: Option<String>,
    pub datasets: Option<Datasets>,
    pub inputs: Option<Inputs>,
    pub outputs: Option<Outputs>,
}

impl Validate for ModelParameters {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_struct_option("approach", self.approach.as_ref(), version)
            .add_struct_option("datasets", self.datasets.as_ref(), version)
            .add_struct_option("inputs", self.inputs.as_ref(), version)
            .add_struct_option("outputs", self.outputs.as_ref(), version)
            .into()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ModelParametersApproach {
    pub approach_type: Option<ApproachType>,
}

impl Validate for ModelParametersApproach {
    fn validate_version(&self, _version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_field_option("type", self.approach_type.as_ref(), validate_approach_type)
            .into()
    }
}

impl ModelParametersApproach {
    pub fn new(approach_type: &str) -> Self {
        Self {
            approach_type: Some(ApproachType::new_unchecked(approach_type)),
        }
    }
}

/// Checks the given [`ApproachType`] is valid.
pub fn validate_approach_type(approach_type: &ApproachType) -> Result<(), ValidationError> {
    if let ApproachType::Unknown(unknown) = approach_type {
        return Err(format!("Unknown approach type '{unknown}'").into());
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ApproachType {
    Supervised,
    Unsupervised,
    ReinforcementLearning,
    SemiSupervised,
    SelfSupervised,
    #[doc(hidden)]
    Unknown(String),
}

impl ApproachType {
    pub fn new_unchecked<A: AsRef<str>>(value: A) -> Self {
        match value.as_ref() {
            "supervised" => Self::Supervised,
            "unsupervised" => Self::Unsupervised,
            "reinforcement-learning" => Self::ReinforcementLearning,
            "semi-supervised" => Self::SemiSupervised,
            "self-supervised" => Self::SelfSupervised,
            unknown => Self::Unknown(unknown.to_string()),
        }
    }
}

impl std::fmt::Display for ApproachType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            ApproachType::Supervised => "supervised",
            ApproachType::Unsupervised => "unsupervised",
            ApproachType::ReinforcementLearning => "reinforcement-learning",
            ApproachType::SemiSupervised => "semi-supervised",
            ApproachType::SelfSupervised => "self-supervised",
            ApproachType::Unknown(unknown) => unknown,
        };
        write!(f, "{}", s)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Datasets(pub Vec<Dataset>);

impl Validate for Datasets {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_list("inner", &self.0, |dataset| {
                dataset.validate_version(version)
            })
            .into()
    }
}

#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Dataset {
    Component(ComponentData),
    Reference(String),
}

impl Validate for Dataset {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        match self {
            Dataset::Component(component) => component.validate_version(version),
            Dataset::Reference(_) => ValidationContext::new().into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Inputs(pub Vec<MLParameter>);

impl Validate for Inputs {
    fn validate_version(&self, _version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_list("inner", &self.0, validate_mlparameter)
            .into()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Outputs(pub Vec<MLParameter>);

impl Validate for Outputs {
    fn validate_version(&self, _version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_list("inner", &self.0, validate_mlparameter)
            .into()
    }
}

pub fn validate_mlparameter(_parameter: &MLParameter) -> Result<(), ValidationError> {
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MLParameter {
    pub format: Option<String>,
}

impl MLParameter {
    pub fn new(format: &str) -> Self {
        Self {
            format: Some(format.to_string()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct QuantitativeAnalysis {
    pub performance_metrics: Option<PerformanceMetrics>,
    pub graphics: Option<GraphicsCollection>,
}

impl Validate for QuantitativeAnalysis {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_struct_option(
                "performance_metrics",
                self.performance_metrics.as_ref(),
                version,
            )
            .add_struct_option("graphics", self.graphics.as_ref(), version)
            .into()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PerformanceMetrics(pub Vec<PerformanceMetric>);

impl Validate for PerformanceMetrics {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_list("inner", &self.0, |metric| metric.validate_version(version))
            .into()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PerformanceMetric {
    pub metric_type: Option<String>,
    pub value: Option<String>,
    pub slice: Option<String>,
    pub confidence_interval: Option<ConfidenceInterval>,
}

impl Validate for PerformanceMetric {
    fn validate_version(&self, _version: SpecVersion) -> ValidationResult {
        ValidationContext::new().into()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ConfidenceInterval {
    pub lower_bound: Option<String>,
    pub upper_bound: Option<String>,
}

/// Considerations that should be taken into account regarding the model's construction,
/// training, and application.
///
/// This model was added in spec version 1.5.
///
/// For more details see: https://cyclonedx.org/docs/1.5/json/#components_items_modelCard_considerations
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Considerations {
    /// Who are the intended users of the model?
    pub users: Option<Vec<String>>,
    /// What are the intended use cases of the model?
    pub use_cases: Option<Vec<String>>,
    /// What are the known technical limitations of the model?
    pub technical_limitations: Option<Vec<String>>,
    /// What are the known tradeoffs in accuracy/performance of the model?
    pub performance_tradeoffs: Option<Vec<String>>,
    /// What are the ethical risks involved in the application of this model?
    pub ethical_considerations: Option<Vec<Risk>>,
    /// The environmental impacts the model has exhibited across its lifecycle.
    ///
    /// Added in spec version 1.6. It is not written for earlier versions, and fails validation
    /// for them.
    pub environmental_considerations: Option<EnvironmentalConsiderations>,
    /// How does the model affect groups at risk of being systematically disadvantaged?
    pub fairness_assessments: Option<Vec<FairnessAssessment>>,
}

impl Validate for Considerations {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        let mut ctx = ValidationContext::new();
        if version < SpecVersion::V1_6 {
            ctx.add_field_option(
                "environmental_considerations",
                self.environmental_considerations.as_ref(),
                |_| {
                    Err(ValidationError::new(
                        "Environmental considerations require spec version 1.6 or later",
                    ))
                },
            );
        } else {
            ctx.add_struct_option(
                "environmental_considerations",
                self.environmental_considerations.as_ref(),
                version,
            );
        }
        ctx.into()
    }
}

/// An ethical risk involved in the application of a model, and how it is addressed.
///
/// Written as an `ethicalConsideration`.
///
/// For more details see: https://cyclonedx.org/docs/1.5/json/#components_items_modelCard_considerations_ethicalConsiderations
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Risk {
    /// The name of the risk.
    pub name: Option<String>,
    /// Strategy used to address this risk.
    pub mitigation_strategy: Option<String>,
}

/// Information about the benefits and harms of the model to an identified at risk group.
///
/// For more details see: https://cyclonedx.org/docs/1.5/json/#components_items_modelCard_considerations_fairnessAssessments
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct FairnessAssessment {
    /// The groups or individuals at risk of being systematically disadvantaged by the model.
    pub group_at_risk: Option<String>,
    /// Expected benefits to the identified groups.
    pub benefits: Option<String>,
    /// Expected harms to the identified groups.
    pub harms: Option<String>,
    /// With respect to the benefits and harms outlined, any mitigation strategy implemented.
    pub mitigation_strategy: Option<String>,
}

/// The environmental impacts a machine learning model has exhibited across its lifecycle.
///
/// This model was added in spec version 1.6.
///
/// For more details see: https://cyclonedx.org/docs/1.6/json/#components_items_modelCard_considerations_environmentalConsiderations
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct EnvironmentalConsiderations {
    /// The energy consumed by the model, per lifecycle activity.
    pub energy_consumptions: Option<Vec<EnergyConsumption>>,
    pub properties: Option<Properties>,
}

impl Validate for EnvironmentalConsiderations {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_list_option(
                "energy_consumptions",
                self.energy_consumptions.as_ref(),
                |consumption| consumption.validate_version(version),
            )
            .add_struct_option("properties", self.properties.as_ref(), version)
            .into()
    }
}

/// The energy consumed by one lifecycle activity of a model.
///
/// This model was added in spec version 1.6.
///
/// For more details see: https://cyclonedx.org/docs/1.6/json/#components_items_modelCard_considerations_environmentalConsiderations_energyConsumptions
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EnergyConsumption {
    /// The type of activity that is part of a machine learning model development or operational
    /// lifecycle.
    pub activity: EnergyActivity,
    /// The providers of the energy consumed by the activity. At least one is required.
    pub energy_providers: Vec<EnergyProvider>,
    /// The total energy cost associated with the model lifecycle activity.
    pub activity_energy_cost: EnergyMeasure,
    /// The CO2 cost (debit) equivalent to the total energy cost.
    pub co2_cost_equivalent: Option<Co2Measure>,
    /// The CO2 offset (credit) for the CO2 equivalent cost.
    pub co2_cost_offset: Option<Co2Measure>,
    pub properties: Option<Properties>,
}

impl Validate for EnergyConsumption {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_enum("activity", &self.activity, validate_energy_activity)
            .add_field(
                "energy_providers",
                self.energy_providers.as_slice(),
                validate_energy_providers_not_empty,
            )
            .add_list("energy_providers", &self.energy_providers, |provider| {
                provider.validate_version(version)
            })
            .add_struct("activity_energy_cost", &self.activity_energy_cost, version)
            .add_struct_option(
                "co2_cost_equivalent",
                self.co2_cost_equivalent.as_ref(),
                version,
            )
            .add_struct_option("co2_cost_offset", self.co2_cost_offset.as_ref(), version)
            .add_struct_option("properties", self.properties.as_ref(), version)
            .into()
    }
}

/// The XML schema requires at least one energy provider, and an energy consumption without a
/// provider says nothing about where the energy came from.
fn validate_energy_providers_not_empty(
    providers: &[EnergyProvider],
) -> Result<(), ValidationError> {
    if providers.is_empty() {
        return Err("At least one energy provider is required".into());
    }
    Ok(())
}

/// Checks the given [`EnergyActivity`] is valid.
pub fn validate_energy_activity(activity: &EnergyActivity) -> Result<(), ValidationError> {
    if let EnergyActivity::Unknown(unknown) = activity {
        return Err(format!("Unknown energy activity '{unknown}'").into());
    }
    Ok(())
}

/// A lifecycle activity of a machine learning model.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum EnergyActivity {
    /// Problem framing, goal definition and algorithm selection.
    Design,
    /// Data acquisition including search, selection and transfer.
    DataCollection,
    /// Data cleaning, labeling and conversion.
    DataPreparation,
    /// Model building, training and generalized tuning.
    Training,
    /// Refining a trained model to produce desired outputs for a given problem space.
    FineTuning,
    /// Model output evaluation and testing.
    Validation,
    /// Explicit deployment to a target hosting infrastructure.
    Deployment,
    /// Generating an output response from a hosted model from a set of inputs.
    Inference,
    /// An activity that does not match any of the other values.
    Other,
    #[doc(hidden)]
    Unknown(String),
}

impl EnergyActivity {
    pub fn new_unchecked<A: AsRef<str>>(value: A) -> Self {
        match value.as_ref() {
            "design" => Self::Design,
            "data-collection" => Self::DataCollection,
            "data-preparation" => Self::DataPreparation,
            "training" => Self::Training,
            "fine-tuning" => Self::FineTuning,
            "validation" => Self::Validation,
            "deployment" => Self::Deployment,
            "inference" => Self::Inference,
            "other" => Self::Other,
            unknown => Self::Unknown(unknown.to_string()),
        }
    }
}

impl std::fmt::Display for EnergyActivity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            EnergyActivity::Design => "design",
            EnergyActivity::DataCollection => "data-collection",
            EnergyActivity::DataPreparation => "data-preparation",
            EnergyActivity::Training => "training",
            EnergyActivity::FineTuning => "fine-tuning",
            EnergyActivity::Validation => "validation",
            EnergyActivity::Deployment => "deployment",
            EnergyActivity::Inference => "inference",
            EnergyActivity::Other => "other",
            EnergyActivity::Unknown(unknown) => unknown,
        };
        write!(f, "{s}")
    }
}

/// A provider of the energy consumed by a model lifecycle activity.
///
/// This model was added in spec version 1.6.
///
/// For more details see: https://cyclonedx.org/docs/1.6/json/#components_items_modelCard_considerations_environmentalConsiderations_energyConsumptions_items_energyProviders
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EnergyProvider {
    pub bom_ref: Option<BomReference>,
    /// A description of the energy provider.
    pub description: Option<String>,
    /// The organization that provides the energy.
    pub organization: OrganizationalEntity,
    /// The energy source for the energy provider.
    pub energy_source: EnergySource,
    /// The energy provided by the energy source for an associated activity.
    pub energy_provided: EnergyMeasure,
    pub external_references: Option<ExternalReferences>,
}

impl Validate for EnergyProvider {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_struct("organization", &self.organization, version)
            .add_enum("energy_source", &self.energy_source, validate_energy_source)
            .add_struct("energy_provided", &self.energy_provided, version)
            .add_struct_option(
                "external_references",
                self.external_references.as_ref(),
                version,
            )
            .into()
    }
}

/// Checks the given [`EnergySource`] is valid.
pub fn validate_energy_source(source: &EnergySource) -> Result<(), ValidationError> {
    if let EnergySource::UnknownEnergySource(unknown) = source {
        return Err(format!("Unknown energy source '{unknown}'").into());
    }
    Ok(())
}

/// The source of the energy provided by an [`EnergyProvider`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum EnergySource {
    Coal,
    Oil,
    NaturalGas,
    Nuclear,
    Wind,
    Solar,
    Geothermal,
    Hydropower,
    Biofuel,
    /// The energy source is unknown.
    Unknown,
    /// An energy source that is not listed.
    Other,
    #[doc(hidden)]
    UnknownEnergySource(String),
}

impl EnergySource {
    pub fn new_unchecked<A: AsRef<str>>(value: A) -> Self {
        match value.as_ref() {
            "coal" => Self::Coal,
            "oil" => Self::Oil,
            "natural-gas" => Self::NaturalGas,
            "nuclear" => Self::Nuclear,
            "wind" => Self::Wind,
            "solar" => Self::Solar,
            "geothermal" => Self::Geothermal,
            "hydropower" => Self::Hydropower,
            "biofuel" => Self::Biofuel,
            "unknown" => Self::Unknown,
            "other" => Self::Other,
            unknown => Self::UnknownEnergySource(unknown.to_string()),
        }
    }
}

impl std::fmt::Display for EnergySource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            EnergySource::Coal => "coal",
            EnergySource::Oil => "oil",
            EnergySource::NaturalGas => "natural-gas",
            EnergySource::Nuclear => "nuclear",
            EnergySource::Wind => "wind",
            EnergySource::Solar => "solar",
            EnergySource::Geothermal => "geothermal",
            EnergySource::Hydropower => "hydropower",
            EnergySource::Biofuel => "biofuel",
            EnergySource::Unknown => "unknown",
            EnergySource::Other => "other",
            EnergySource::UnknownEnergySource(unknown) => unknown,
        };
        write!(f, "{s}")
    }
}

/// A quantity of energy.
///
/// This model was added in spec version 1.6.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EnergyMeasure {
    /// The amount of energy, in `unit`.
    pub value: OrderedFloat<f64>,
    pub unit: EnergyUnit,
}

impl EnergyMeasure {
    /// An amount of energy in kilowatt-hours.
    pub fn kilowatt_hours(value: f64) -> Self {
        Self {
            value: OrderedFloat(value),
            unit: EnergyUnit::KilowattHour,
        }
    }
}

impl Validate for EnergyMeasure {
    fn validate_version(&self, _version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_field("value", self.value.0, validate_measure_value)
            .add_enum("unit", &self.unit, validate_energy_unit)
            .into()
    }
}

/// The unit of an [`EnergyMeasure`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum EnergyUnit {
    /// Kilowatt-hour (kWh), the energy delivered by one kilowatt of power for one hour.
    KilowattHour,
    #[doc(hidden)]
    Unknown(String),
}

impl EnergyUnit {
    pub fn new_unchecked<A: AsRef<str>>(value: A) -> Self {
        match value.as_ref() {
            "kWh" => Self::KilowattHour,
            unknown => Self::Unknown(unknown.to_string()),
        }
    }
}

impl std::fmt::Display for EnergyUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            EnergyUnit::KilowattHour => "kWh",
            EnergyUnit::Unknown(unknown) => unknown,
        };
        write!(f, "{s}")
    }
}

/// Checks the given [`EnergyUnit`] is valid.
pub fn validate_energy_unit(unit: &EnergyUnit) -> Result<(), ValidationError> {
    if let EnergyUnit::Unknown(unknown) = unit {
        return Err(format!("Unknown energy unit '{unknown}'").into());
    }
    Ok(())
}

/// A quantity of carbon dioxide (CO2) equivalent.
///
/// This model was added in spec version 1.6.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Co2Measure {
    /// The amount of CO2 equivalent, in `unit`.
    pub value: OrderedFloat<f64>,
    pub unit: Co2Unit,
}

impl Co2Measure {
    /// An amount of CO2 equivalent in tonnes.
    pub fn tonnes_co2_equivalent(value: f64) -> Self {
        Self {
            value: OrderedFloat(value),
            unit: Co2Unit::TonnesCo2Equivalent,
        }
    }
}

impl Validate for Co2Measure {
    fn validate_version(&self, _version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_field("value", self.value.0, validate_measure_value)
            .add_enum("unit", &self.unit, validate_co2_unit)
            .into()
    }
}

/// The unit of a [`Co2Measure`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Co2Unit {
    /// Tonnes (t) of carbon dioxide (CO2) equivalent (eq).
    TonnesCo2Equivalent,
    #[doc(hidden)]
    Unknown(String),
}

impl Co2Unit {
    pub fn new_unchecked<A: AsRef<str>>(value: A) -> Self {
        match value.as_ref() {
            "tCO2eq" => Self::TonnesCo2Equivalent,
            unknown => Self::Unknown(unknown.to_string()),
        }
    }
}

impl std::fmt::Display for Co2Unit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Co2Unit::TonnesCo2Equivalent => "tCO2eq",
            Co2Unit::Unknown(unknown) => unknown,
        };
        write!(f, "{s}")
    }
}

/// Checks the given [`Co2Unit`] is valid.
pub fn validate_co2_unit(unit: &Co2Unit) -> Result<(), ValidationError> {
    if let Co2Unit::Unknown(unknown) = unit {
        return Err(format!("Unknown CO2 unit '{unknown}'").into());
    }
    Ok(())
}

/// Energy and CO2 amounts are physical quantities: they must be finite, and they cannot be
/// negative. Offsets are recorded separately in `co2_cost_offset`, not as negative costs.
fn validate_measure_value(value: f64) -> Result<(), ValidationError> {
    if !value.is_finite() {
        return Err("Value must be a finite number".into());
    }
    if value < 0.0 {
        return Err("Value must not be negative".into());
    }
    Ok(())
}

#[cfg(test)]
mod test {
    use ordered_float::OrderedFloat;

    use crate::{
        models::{
            attachment::Attachment,
            bom::BomReference,
            component_data::{
                ComponentData, ComponentDataType, DataContents, Graphic, GraphicsCollection,
            },
            data_governance::{DataGovernance, DataGovernanceResponsibleParty},
            modelcard::{
                ApproachType, Co2Measure, Co2Unit, ConfidenceInterval, Considerations, Dataset,
                Datasets, EnergyActivity, EnergyConsumption, EnergyMeasure, EnergyProvider,
                EnergySource, EnergyUnit, EnvironmentalConsiderations, FairnessAssessment, Inputs,
                MLParameter, ModelCard, ModelParameters, ModelParametersApproach, Outputs,
                PerformanceMetric, PerformanceMetrics, QuantitativeAnalysis, Risk,
            },
            organization::{OrganizationalContact, OrganizationalEntity},
            property::{Properties, Property},
        },
        prelude::{NormalizedString, SpecVersion, Uri, Validate},
    };

    #[test]
    fn valid_modelcard_should_pass_validation() {
        let modelcard = ModelCard {
            bom_ref: None,
            model_parameters: Some(ModelParameters {
                approach: Some(ModelParametersApproach {
                    approach_type: Some(ApproachType::Supervised),
                }),
                task: Some("task".to_string()),
                architecture_family: Some("architecture family".to_string()),
                model_architecture: Some("model architecture".to_string()),
                datasets: Some(Datasets(vec![Dataset::Component(ComponentData {
                    bom_ref: None,
                    data_type: ComponentDataType::SourceCode,
                    name: Some("dataset".to_string()),
                    contents: Some(DataContents {
                        attachment: Some(Attachment {
                            content: "data content".to_string(),
                            content_type: Some("text/plain".to_string()),
                            encoding: Some("base64".to_string()),
                        }),
                        url: Some(Uri("https://example.com".to_string())),
                        properties: Some(Properties(vec![])),
                    }),
                    classification: Some("data classification".to_string()),
                    sensitive_data: Some(vec!["sensitive".to_string()]),
                    graphics: Some(GraphicsCollection {
                        description: Some("All graphics".to_string()),
                        collection: Some(vec![Graphic {
                            name: Some("graphic-1".to_string()),
                            image: Some(Attachment {
                                content_type: Some("image/jpeg".to_string()),
                                encoding: Some("base64".to_string()),
                                content: "imagebytes".to_string(),
                            }),
                        }]),
                    }),
                    description: Some("Component data description".to_string()),
                    governance: Some(DataGovernance {
                        custodians: Some(vec![DataGovernanceResponsibleParty::Contact(
                            OrganizationalContact {
                                bom_ref: Some(BomReference::new("custodian-1")),
                                name: Some("custodian".into()),
                                email: None,
                                phone: None,
                            },
                        )]),
                        stewards: None,
                        owners: None,
                    }),
                })])),
                inputs: Some(Inputs(vec![MLParameter::new("string")])),
                outputs: Some(Outputs(vec![MLParameter::new("image")])),
            }),
            quantitative_analysis: Some(QuantitativeAnalysis {
                performance_metrics: Some(PerformanceMetrics(vec![PerformanceMetric {
                    metric_type: Some("performance".to_string()),
                    value: Some("value".to_string()),
                    slice: Some("slice".to_string()),
                    confidence_interval: Some(ConfidenceInterval {
                        lower_bound: Some("lower".to_string()),
                        upper_bound: Some("upper".to_string()),
                    }),
                }])),
                graphics: Some(GraphicsCollection {
                    description: Some("graphics".to_string()),
                    collection: None,
                }),
            }),
            considerations: Some(Considerations {
                users: Some(vec!["data scientists".to_string()]),
                ethical_considerations: Some(vec![Risk {
                    name: Some("bias".to_string()),
                    mitigation_strategy: Some("balanced data".to_string()),
                }]),
                fairness_assessments: Some(vec![FairnessAssessment {
                    group_at_risk: Some("group".to_string()),
                    ..Default::default()
                }]),
                ..Default::default()
            }),
            properties: Some(Properties(vec![Property {
                name: "property-a".to_string(),
                value: Some(NormalizedString::new("value")),
            }])),
        };

        let validation_result = modelcard.validate_version(SpecVersion::V1_5);
        assert!(validation_result.passed());
    }
    fn example_energy_consumption() -> EnergyConsumption {
        EnergyConsumption {
            activity: EnergyActivity::Training,
            energy_providers: vec![EnergyProvider {
                bom_ref: None,
                description: Some("Data center".to_string()),
                organization: OrganizationalEntity::new("Energy Inc"),
                energy_source: EnergySource::Unknown,
                energy_provided: EnergyMeasure::kilowatt_hours(0.4),
                external_references: None,
            }],
            activity_energy_cost: EnergyMeasure::kilowatt_hours(0.4),
            co2_cost_equivalent: Some(Co2Measure::tonnes_co2_equivalent(31.22)),
            co2_cost_offset: None,
            properties: None,
        }
    }

    fn considerations_with(consumption: EnergyConsumption) -> Considerations {
        Considerations {
            environmental_considerations: Some(EnvironmentalConsiderations {
                energy_consumptions: Some(vec![consumption]),
                properties: None,
            }),
            ..Default::default()
        }
    }

    #[test]
    fn environmental_considerations_should_pass_validation_from_1_6() {
        let considerations = considerations_with(example_energy_consumption());
        for version in [SpecVersion::V1_6, SpecVersion::V1_7] {
            assert!(considerations.validate_version(version).passed());
        }
    }

    #[test]
    fn environmental_considerations_should_fail_validation_before_1_6() {
        let result =
            considerations_with(example_energy_consumption()).validate_version(SpecVersion::V1_5);
        assert!(result.has_error("environmental_considerations"));
    }

    #[test]
    fn unknown_energy_enums_should_fail_validation() {
        let mut consumption = example_energy_consumption();
        consumption.activity = EnergyActivity::new_unchecked("sleeping");
        consumption.energy_providers[0].energy_source =
            EnergySource::new_unchecked("perpetual-motion");
        consumption.activity_energy_cost.unit = EnergyUnit::new_unchecked("J");
        consumption.co2_cost_equivalent = Some(Co2Measure {
            value: OrderedFloat(1.0),
            unit: Co2Unit::new_unchecked("kgCO2"),
        });
        let result = consumption.validate_version(SpecVersion::V1_6);
        assert!(result.has_error("activity"));
        assert!(result.has_error("energy_providers"));
        assert!(result.has_error("activity_energy_cost"));
        assert!(result.has_error("co2_cost_equivalent"));
    }

    #[test]
    fn energy_consumption_without_a_provider_should_fail_validation() {
        let mut consumption = example_energy_consumption();
        consumption.energy_providers.clear();
        let result = consumption.validate_version(SpecVersion::V1_6);
        assert!(result.has_error("energy_providers"));
    }

    #[test]
    fn negative_or_non_finite_measures_should_fail_validation() {
        for value in [-1.0, f64::NAN, f64::INFINITY] {
            assert!(EnergyMeasure::kilowatt_hours(value)
                .validate_version(SpecVersion::V1_6)
                .has_error("value"));
            assert!(Co2Measure::tonnes_co2_equivalent(value)
                .validate_version(SpecVersion::V1_6)
                .has_error("value"));
        }
        assert!(EnergyMeasure::kilowatt_hours(0.0)
            .validate_version(SpecVersion::V1_6)
            .passed());
    }

    #[test]
    fn energy_enums_should_display_their_specification_values() {
        assert_eq!(
            "data-collection",
            EnergyActivity::DataCollection.to_string()
        );
        assert_eq!("fine-tuning", EnergyActivity::FineTuning.to_string());
        assert_eq!("natural-gas", EnergySource::NaturalGas.to_string());
        assert_eq!("unknown", EnergySource::Unknown.to_string());
        assert_eq!(
            EnergySource::Unknown,
            EnergySource::new_unchecked("unknown")
        );
        assert_eq!("kWh", EnergyUnit::KilowattHour.to_string());
        assert_eq!("tCO2eq", Co2Unit::TonnesCo2Equivalent.to_string());
    }
}
