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

//! `releaseNotes`, shared by components and services from version 1.4.
//! Its shape is the same in every version that has it.

use serde::{Deserialize, Serialize};
use xml::reader;

use crate::{
    errors::XmlReadError,
    external_models::{date_time::DateTime, normalized_string::NormalizedString, uri::Uri},
    models,
    specs::common::{attached_text::AttachedText, code::Issue, property::Properties},
    utilities::{convert_optional, convert_optional_vec},
    xml::{
        read_lax_validation_tag, read_list_tag, read_simple_tag, to_xml_read_error,
        unexpected_element_error, write_close_tag, write_list_string_tag, write_list_tag,
        write_simple_tag, write_start_tag, FromXml, ToInnerXml, ToXml,
    },
};

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
pub(crate) struct ReleaseNotes {
    #[serde(rename = "type")]
    release_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    featured_image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    social_image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    timestamp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    aliases: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    resolves: Option<Vec<Issue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    notes: Option<Vec<Note>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    properties: Option<Properties>,
}

impl From<models::release_notes::ReleaseNotes> for ReleaseNotes {
    fn from(other: models::release_notes::ReleaseNotes) -> Self {
        Self {
            release_type: other.release_type.to_string(),
            title: other.title,
            featured_image: other.featured_image.map(|uri| uri.to_string()),
            social_image: other.social_image.map(|uri| uri.to_string()),
            description: other.description,
            timestamp: other.timestamp.map(|timestamp| timestamp.to_string()),
            aliases: other
                .aliases
                .map(|aliases| aliases.into_iter().map(|alias| alias.to_string()).collect()),
            tags: other.tags,
            resolves: convert_optional_vec(other.resolves),
            notes: convert_optional_vec(other.notes),
            properties: convert_optional(other.properties),
        }
    }
}

impl From<ReleaseNotes> for models::release_notes::ReleaseNotes {
    fn from(other: ReleaseNotes) -> Self {
        Self {
            release_type: NormalizedString::new_unchecked(other.release_type),
            title: other.title,
            featured_image: other.featured_image.map(Uri),
            social_image: other.social_image.map(Uri),
            description: other.description,
            timestamp: other.timestamp.map(DateTime),
            aliases: other.aliases.map(|aliases| {
                aliases
                    .into_iter()
                    .map(NormalizedString::new_unchecked)
                    .collect()
            }),
            tags: other.tags,
            resolves: convert_optional_vec(other.resolves),
            notes: convert_optional_vec(other.notes),
            properties: convert_optional(other.properties),
        }
    }
}

const RELEASE_NOTES_TAG: &str = "releaseNotes";
const TYPE_TAG: &str = "type";
const TITLE_TAG: &str = "title";
const FEATURED_IMAGE_TAG: &str = "featuredImage";
const SOCIAL_IMAGE_TAG: &str = "socialImage";
const DESCRIPTION_TAG: &str = "description";
const TIMESTAMP_TAG: &str = "timestamp";
const ALIASES_TAG: &str = "aliases";
const ALIAS_TAG: &str = "alias";
const TAGS_TAG: &str = "tags";
const TAG_TAG: &str = "tag";
const RESOLVES_TAG: &str = "resolves";
const ISSUE_TAG: &str = "issue";
const NOTES_TAG: &str = "notes";
const NOTE_TAG: &str = "note";
const LOCALE_TAG: &str = "locale";
const TEXT_TAG: &str = "text";
const PROPERTIES_TAG: &str = "properties";

impl ToXml for ReleaseNotes {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, RELEASE_NOTES_TAG)?;

        write_simple_tag(writer, TYPE_TAG, &self.release_type)?;
        if let Some(title) = &self.title {
            write_simple_tag(writer, TITLE_TAG, title)?;
        }
        if let Some(featured_image) = &self.featured_image {
            write_simple_tag(writer, FEATURED_IMAGE_TAG, featured_image)?;
        }
        if let Some(social_image) = &self.social_image {
            write_simple_tag(writer, SOCIAL_IMAGE_TAG, social_image)?;
        }
        if let Some(description) = &self.description {
            write_simple_tag(writer, DESCRIPTION_TAG, description)?;
        }
        if let Some(timestamp) = &self.timestamp {
            write_simple_tag(writer, TIMESTAMP_TAG, timestamp)?;
        }
        if let Some(aliases) = &self.aliases {
            write_list_string_tag(writer, ALIASES_TAG, ALIAS_TAG, aliases)?;
        }
        if let Some(tags) = &self.tags {
            write_list_string_tag(writer, TAGS_TAG, TAG_TAG, tags)?;
        }
        if let Some(resolves) = &self.resolves {
            write_list_tag(writer, RESOLVES_TAG, resolves)?;
        }
        if let Some(notes) = &self.notes {
            write_list_tag(writer, NOTES_TAG, notes)?;
        }
        if let Some(properties) = &self.properties {
            properties.write_xml_element(writer)?;
        }

        write_close_tag(writer, RELEASE_NOTES_TAG)?;

        Ok(())
    }
}

impl FromXml for ReleaseNotes {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut release_type: Option<String> = None;
        let mut title: Option<String> = None;
        let mut featured_image: Option<String> = None;
        let mut social_image: Option<String> = None;
        let mut description: Option<String> = None;
        let mut timestamp: Option<String> = None;
        let mut aliases: Option<Vec<String>> = None;
        let mut tags: Option<Vec<String>> = None;
        let mut resolves: Option<Vec<Issue>> = None;
        let mut notes: Option<Vec<Note>> = None;
        let mut properties: Option<Properties> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(RELEASE_NOTES_TAG))?;
            match next_element {
                reader::XmlEvent::StartElement { name, .. } if name.local_name == TYPE_TAG => {
                    release_type = Some(read_simple_tag(event_reader, &name)?)
                }
                reader::XmlEvent::StartElement { name, .. } if name.local_name == TITLE_TAG => {
                    title = Some(read_simple_tag(event_reader, &name)?)
                }
                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == FEATURED_IMAGE_TAG =>
                {
                    featured_image = Some(read_simple_tag(event_reader, &name)?)
                }
                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == SOCIAL_IMAGE_TAG =>
                {
                    social_image = Some(read_simple_tag(event_reader, &name)?)
                }
                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == DESCRIPTION_TAG =>
                {
                    description = Some(read_simple_tag(event_reader, &name)?)
                }
                reader::XmlEvent::StartElement { name, .. } if name.local_name == TIMESTAMP_TAG => {
                    timestamp = Some(read_simple_tag(event_reader, &name)?)
                }
                reader::XmlEvent::StartElement { name, .. } if name.local_name == ALIASES_TAG => {
                    aliases = Some(read_list_tag(event_reader, &name, ALIAS_TAG)?)
                }
                reader::XmlEvent::StartElement { name, .. } if name.local_name == TAGS_TAG => {
                    tags = Some(read_list_tag(event_reader, &name, TAG_TAG)?)
                }
                reader::XmlEvent::StartElement { name, .. } if name.local_name == RESOLVES_TAG => {
                    resolves = Some(read_list_tag(event_reader, &name, ISSUE_TAG)?)
                }
                reader::XmlEvent::StartElement { name, .. } if name.local_name == NOTES_TAG => {
                    notes = Some(read_list_tag(event_reader, &name, NOTE_TAG)?)
                }
                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == PROPERTIES_TAG => {
                    properties = Some(Properties::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?)
                }
                // lax validation of any elements from a different schema
                reader::XmlEvent::StartElement { name, .. } => {
                    read_lax_validation_tag(event_reader, &name)?
                }
                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }
                unexpected => return Err(unexpected_element_error(element_name, unexpected)),
            }
        }

        let release_type = release_type.ok_or_else(|| XmlReadError::RequiredDataMissing {
            required_field: TYPE_TAG.to_string(),
            element: element_name.local_name.to_string(),
        })?;

        Ok(Self {
            release_type,
            title,
            featured_image,
            social_image,
            description,
            timestamp,
            aliases,
            tags,
            resolves,
            notes,
            properties,
        })
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "strict-deserialization", serde(deny_unknown_fields))]
pub(crate) struct Note {
    #[serde(skip_serializing_if = "Option::is_none")]
    locale: Option<String>,
    text: AttachedText,
}

impl From<models::release_notes::Note> for Note {
    fn from(other: models::release_notes::Note) -> Self {
        Self {
            locale: other.locale,
            text: other.text.into(),
        }
    }
}

impl From<Note> for models::release_notes::Note {
    fn from(other: Note) -> Self {
        Self {
            locale: other.locale,
            text: other.text.into(),
        }
    }
}

impl ToXml for Note {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, NOTE_TAG)?;
        if let Some(locale) = &self.locale {
            write_simple_tag(writer, LOCALE_TAG, locale)?;
        }
        self.text.write_xml_named_element(writer, TEXT_TAG)?;
        write_close_tag(writer, NOTE_TAG)?;
        Ok(())
    }
}

impl FromXml for Note {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut locale: Option<String> = None;
        let mut text: Option<AttachedText> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader.next().map_err(to_xml_read_error(NOTE_TAG))?;
            match next_element {
                reader::XmlEvent::StartElement { name, .. } if name.local_name == LOCALE_TAG => {
                    locale = Some(read_simple_tag(event_reader, &name)?)
                }
                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == TEXT_TAG => {
                    text = Some(AttachedText::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?)
                }
                // lax validation of any elements from a different schema
                reader::XmlEvent::StartElement { name, .. } => {
                    read_lax_validation_tag(event_reader, &name)?
                }
                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }
                unexpected => return Err(unexpected_element_error(element_name, unexpected)),
            }
        }

        let text = text.ok_or_else(|| XmlReadError::RequiredDataMissing {
            required_field: TEXT_TAG.to_string(),
            element: element_name.local_name.to_string(),
        })?;

        Ok(Self { locale, text })
    }
}

#[cfg(test)]
pub(crate) mod test {
    use super::*;
    use crate::xml::test::{read_element_from_string, write_element_to_string};
    use pretty_assertions::assert_eq;

    pub(crate) fn example_release_notes() -> ReleaseNotes {
        ReleaseNotes {
            release_type: "major".to_string(),
            title: Some("My new release".to_string()),
            featured_image: Some("https://example.com/featured.png".to_string()),
            social_image: Some("https://example.com/social.png".to_string()),
            description: Some("This release is great".to_string()),
            timestamp: Some("2021-01-01T00:00:00Z".to_string()),
            aliases: Some(vec!["First release".to_string()]),
            tags: Some(vec!["beta".to_string()]),
            resolves: None,
            notes: Some(vec![Note {
                locale: Some("en-US".to_string()),
                text: models::attached_text::AttachedText {
                    content_type: Some(NormalizedString::new("text/plain")),
                    encoding: None,
                    content: "Some notes".to_string(),
                }
                .into(),
            }]),
            properties: None,
        }
    }

    #[test]
    fn it_should_round_trip_json() {
        let expected = serde_json::json!({
            "type": "major",
            "title": "My new release",
            "featuredImage": "https://example.com/featured.png",
            "socialImage": "https://example.com/social.png",
            "description": "This release is great",
            "timestamp": "2021-01-01T00:00:00Z",
            "aliases": ["First release"],
            "tags": ["beta"],
            "notes": [{
                "locale": "en-US",
                "text": { "contentType": "text/plain", "content": "Some notes" }
            }]
        });
        assert_eq!(
            serde_json::to_value(example_release_notes()).unwrap(),
            expected
        );

        let parsed: ReleaseNotes = serde_json::from_value(expected).unwrap();
        assert_eq!(parsed, example_release_notes());
    }

    #[test]
    fn it_should_round_trip_xml() {
        let xml = write_element_to_string(example_release_notes());
        let parsed: ReleaseNotes = read_element_from_string(xml);
        assert_eq!(parsed, example_release_notes());
    }

    #[test]
    fn it_should_round_trip_through_the_model() {
        let model: models::release_notes::ReleaseNotes = example_release_notes().into();
        assert_eq!(ReleaseNotes::from(model), example_release_notes());
    }
}
