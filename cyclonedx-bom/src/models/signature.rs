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
    prelude::{SpecVersion, Validate, ValidationResult},
    validation::{ValidationContext, ValidationError},
};

/// Enveloped signature in [JSON Signature Format (JSF)](https://cyberphone.github.io/doc/security/jsf.html)
///
/// Signatures are preserved in JSON output and omitted from XML output.
/// JSF signatures cannot be converted to XML signatures; the emitted XML is unsigned.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Signature {
    /// Multiple signatures
    Signers(Vec<Signer>),
    /// A signature chain consisting of multiple signatures
    Chain(Vec<Signer>),
    /// A single signature
    Single(Box<Signer>),
}

impl Validate for Signature {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        let mut context = ValidationContext::new();
        match self {
            Signature::Signers(signers) => context
                .add_list("Signers", signers, |signer| {
                    signer.validate_version(version)
                })
                .into(),
            Signature::Chain(signers) => context
                .add_list("Chain", signers, |signer| signer.validate_version(version))
                .into(),
            Signature::Single(signer) => context
                .add_struct("Single", signer.as_ref(), version)
                .into(),
        }
    }
}

/// A signer in a [JSON Signature Format (JSF)](https://cyberphone.github.io/doc/security/jsf.html) signature
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Signer {
    /// Signature algorithm.
    pub algorithm: Algorithm,
    /// Application specific string identifying the signature key.
    pub key_id: Option<String>,
    /// The public key used to verify the signature.
    pub public_key: Option<PublicKey>,
    /// A certificate path, the signing certificate first, as base64 encoded X.509 certificates.
    pub certificate_path: Option<Vec<String>>,
    /// Names of the properties excluded from the signature.
    pub excludes: Option<Vec<String>>,
    /// The signature data.
    pub value: String,
}

impl Signer {
    pub fn new(algorithm: Algorithm, value: &str) -> Self {
        Self {
            algorithm,
            key_id: None,
            public_key: None,
            certificate_path: None,
            excludes: None,
            value: value.to_string(),
        }
    }
}

impl Validate for Signer {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_field("algorithm", &self.algorithm, validate_algorithm)
            .add_struct_option("public_key", self.public_key.as_ref(), version)
            .into()
    }
}

/// A JSF public key: a JWK holding only the public key parameters
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PublicKey {
    /// The key type.
    pub kty: KeyType,
    /// The curve, for `EC` and `OKP` keys.
    pub crv: Option<String>,
    /// The x coordinate, for `EC` and `OKP` keys.
    pub x: Option<String>,
    /// The y coordinate, for `EC` keys.
    pub y: Option<String>,
    /// The modulus, for `RSA` keys.
    pub n: Option<String>,
    /// The exponent, for `RSA` keys.
    pub e: Option<String>,
}

impl Validate for PublicKey {
    fn validate_version(&self, _version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_field("kty", &self.kty, validate_key_type)
            .into()
    }
}

/// The JWK key types JSF allows.
#[derive(Clone, Debug, PartialEq, Eq, strum::Display, Hash)]
pub enum KeyType {
    EC,
    OKP,
    RSA,
    #[doc(hidden)]
    #[strum(default)]
    Unknown(String),
}

impl KeyType {
    pub fn new_unchecked<A: AsRef<str>>(value: A) -> Self {
        match value.as_ref() {
            "EC" => Self::EC,
            "OKP" => Self::OKP,
            "RSA" => Self::RSA,
            unknown => Self::Unknown(unknown.to_string()),
        }
    }
}

pub fn validate_key_type(key_type: &KeyType) -> Result<(), ValidationError> {
    if let KeyType::Unknown(unknown) = key_type {
        return Err(format!("Unknown key type '{unknown}'").into());
    }
    Ok(())
}

impl Signature {
    /// Creates a single signature.
    pub fn single(algorithm: Algorithm, value: &str) -> Self {
        Self::Single(Box::new(Signer::new(algorithm, value)))
    }

    /// Creates a chain of multiple signatures
    pub fn chain(chain: &[(Algorithm, &str)]) -> Self {
        Self::Chain(
            chain
                .iter()
                .map(|(algorithm, value)| Signer::new(algorithm.clone(), value))
                .collect(),
        )
    }

    /// Creates a list of multiple signatures.
    pub fn signers(signers: &[(Algorithm, &str)]) -> Self {
        Self::Signers(
            signers
                .iter()
                .map(|(algorithm, value)| Signer::new(algorithm.clone(), value))
                .collect(),
        )
    }
}

/// Supported signature algorithms.
#[derive(Clone, Debug, PartialEq, Eq, strum::Display, Hash)]
pub enum Algorithm {
    RS256,
    RS384,
    RS512,
    PS256,
    PS384,
    PS512,
    ES256,
    ES384,
    ES512,
    Ed25519,
    Ed448,
    HS256,
    HS384,
    HS512,
    #[strum(default)]
    Unknown(String),
}

pub fn validate_algorithm(algorithm: &Algorithm) -> Result<(), ValidationError> {
    if let Algorithm::Unknown(unknown) = algorithm {
        // JSF also allows any absolute URI as the algorithm
        if fluent_uri::Uri::parse(unknown.as_str()).is_err() {
            return Err(format!("Unknown algorithm '{unknown}'").into());
        }
    }
    Ok(())
}

impl Algorithm {
    #[allow(unused)]
    pub fn new_unchecked<A: AsRef<str>>(value: A) -> Self {
        match value.as_ref() {
            "RS256" => Algorithm::RS256,
            "RS384" => Algorithm::RS384,
            "RS512" => Algorithm::RS512,
            "PS256" => Algorithm::PS256,
            "PS384" => Algorithm::PS384,
            "PS512" => Algorithm::PS512,
            "ES256" => Algorithm::ES256,
            "ES384" => Algorithm::ES384,
            "ES512" => Algorithm::ES512,
            "Ed25519" => Algorithm::Ed25519,
            "Ed448" => Algorithm::Ed448,
            "HS256" => Algorithm::HS256,
            "HS384" => Algorithm::HS384,
            "HS512" => Algorithm::HS512,
            unknown => Algorithm::Unknown(unknown.to_string()),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn it_should_accept_named_and_uri_algorithms() {
        assert!(validate_algorithm(&Algorithm::ES256).is_ok());
        assert!(
            validate_algorithm(&Algorithm::new_unchecked("https://example.com/alg#custom")).is_ok()
        );
    }

    #[test]
    fn it_should_reject_unknown_algorithms_that_are_not_uris() {
        assert!(validate_algorithm(&Algorithm::new_unchecked("NOT-AN-ALG")).is_err());
    }

    #[test]
    fn it_should_validate_public_key_types() {
        for (kty, valid) in [("EC", true), ("OKP", true), ("RSA", true), ("oct", false)] {
            assert_eq!(
                validate_key_type(&KeyType::new_unchecked(kty)).is_ok(),
                valid,
                "{kty}"
            );
            assert_eq!(KeyType::new_unchecked(kty).to_string(), kty);
        }
    }
}
