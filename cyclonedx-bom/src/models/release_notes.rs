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

use crate::{
    external_models::{
        date_time::DateTime,
        normalized_string::{validate_normalized_string, NormalizedString},
        uri::{validate_uri, Uri},
        validate_date_time,
    },
    validation::{Validate, ValidationContext, ValidationResult},
};

use super::{attached_text::AttachedText, bom::SpecVersion, code::Issue, property::Properties};

/// Release notes for a component or service.
///
/// Defined via the [CycloneDX JSON schema](https://cyclonedx.org/docs/1.4/json/#components_items_releaseNotes).
/// Added in version 1.4.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReleaseNotes {
    /// The type of release, for example `major`, `minor`, `patch`, `pre-release` or `internal`
    pub release_type: NormalizedString,
    pub title: Option<String>,
    pub featured_image: Option<Uri>,
    pub social_image: Option<Uri>,
    pub description: Option<String>,
    pub timestamp: Option<DateTime>,
    pub aliases: Option<Vec<NormalizedString>>,
    pub tags: Option<Vec<String>>,
    pub resolves: Option<Vec<Issue>>,
    pub notes: Option<Vec<Note>>,
    pub properties: Option<Properties>,
}

impl ReleaseNotes {
    /// Constructs release notes of the given type, with every other field empty
    pub fn new(release_type: &str) -> Self {
        Self {
            release_type: NormalizedString::new(release_type),
            title: None,
            featured_image: None,
            social_image: None,
            description: None,
            timestamp: None,
            aliases: None,
            tags: None,
            resolves: None,
            notes: None,
            properties: None,
        }
    }
}

impl Validate for ReleaseNotes {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_field(
                "release_type",
                &self.release_type,
                validate_normalized_string,
            )
            .add_field_option("featured_image", self.featured_image.as_ref(), validate_uri)
            .add_field_option("social_image", self.social_image.as_ref(), validate_uri)
            .add_field_option("timestamp", self.timestamp.as_ref(), validate_date_time)
            .add_list_option("aliases", self.aliases.as_ref(), validate_normalized_string)
            .add_list_option("resolves", self.resolves.as_ref(), |issue| {
                issue.validate_version(version)
            })
            .add_list_option("notes", self.notes.as_ref(), |note| {
                note.validate_version(version)
            })
            .add_struct_option("properties", self.properties.as_ref(), version)
            .into()
    }
}

/// A note within [`ReleaseNotes`], optionally in a specific locale
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Note {
    /// An ISO-639 language code, optionally followed by an ISO-3166 country code, such as `en-US`
    pub locale: Option<String>,
    pub text: AttachedText,
}

impl Validate for Note {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_struct("text", &self.text, version)
            .into()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::models::code::IssueClassification;

    #[test]
    fn it_should_pass_validation() {
        let mut notes = ReleaseNotes::new("major");
        notes.featured_image = Some(Uri::new("https://example.com/featured.png"));
        notes.timestamp = Some(DateTime("2021-01-01T00:00:00Z".to_string()));
        notes.resolves = Some(vec![Issue {
            issue_type: IssueClassification::Security,
            id: None,
            name: None,
            description: None,
            source: None,
            references: None,
        }]);
        notes.notes = Some(vec![Note {
            locale: Some("en-US".to_string()),
            text: AttachedText::new(None, "Some notes"),
        }]);

        assert!(notes.validate_version(SpecVersion::V1_4).passed());
    }

    #[test]
    fn it_should_fail_validation_for_an_invalid_timestamp() {
        let mut notes = ReleaseNotes::new("major");
        notes.timestamp = Some(DateTime("not a timestamp".to_string()));

        assert!(!notes.validate_version(SpecVersion::V1_4).passed());
    }
}
