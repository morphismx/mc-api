//! RSA-SHA1 (`SHA1withRSA`) signature verification for Yggdrasil profile properties
//! per the authlib-injector specification
//! (<https://github.com/yushijinhun/authlib-injector/wiki/Yggdrasil-%E6%9C%8D%E5%8A%A1%E7%AB%AF%E6%8A%80%E6%9C%AF%E8%A7%84%E8%8C%83>).

use base64::{Engine as _, engine::general_purpose::STANDARD};
use rsa::PublicKey;
use rsa::pkcs1::DecodeRsaPublicKey;
use rsa::pkcs8::DecodePublicKey;
use sha1::Sha1;

use super::models::{GameProfile, ProfileProperty, TexturesPayload};
use crate::error::{Error, Result};
use crate::profile::decode_textures_value;

/// Parses an X.509 SubjectPublicKeyInfo (`PUBLIC KEY`) or PKCS#1 (`RSA PUBLIC KEY`) PEM
/// into an RSA [`PublicKey`].
pub fn parse_public_key_pem(pem: &str) -> Result<PublicKey> {
    let trimmed = pem.trim();
    if let Ok(key) = PublicKey::from_public_key_pem(trimmed) {
        return Ok(key);
    }
    if let Ok(key) = PublicKey::from_pkcs1_pem(trimmed) {
        return Ok(key);
    }
    Err(Error::InvalidSignature(
        "invalid RSA public key PEM (expected SubjectPublicKeyInfo or PKCS#1)".to_string(),
    ))
}

/// Verifies a [`ProfileProperty`]'s Base64 `SHA1withRSA` signature over `property.value`
/// using `public_key_pem`.
pub fn verify_property_signature(property: &ProfileProperty, public_key_pem: &str) -> Result<()> {
    let sig_b64 = property
        .signature
        .as_deref()
        .ok_or_else(|| Error::MissingSignature(property.name.clone()))?;
    let signature = STANDARD
        .decode(sig_b64.trim().as_bytes())
        .map_err(Error::base64)?;
    let public_key = parse_public_key_pem(public_key_pem)?;
    public_key
        .pkcs1v15_verify::<Sha1>(property.value.as_bytes(), &signature)
        .map_err(|err| {
            Error::InvalidSignature(format!(
                "signature verification failed for property '{}': {err}",
                property.name
            ))
        })
}

impl ProfileProperty {
    /// Verifies this property's Base64 `SHA1withRSA` signature against `public_key_pem`.
    #[cfg_attr(docsrs, doc(cfg(feature = "yggdrasil-verify")))]
    pub fn verify_signature(&self, public_key_pem: &str) -> Result<()> {
        verify_property_signature(self, public_key_pem)
    }
}

impl GameProfile {
    /// Verifies all signed properties on this profile against `public_key_pem`.
    #[cfg_attr(docsrs, doc(cfg(feature = "yggdrasil-verify")))]
    pub fn verify_properties(&self, public_key_pem: &str) -> Result<()> {
        for prop in &self.properties {
            if prop.signature.is_some() {
                prop.verify_signature(public_key_pem)?;
            }
        }
        Ok(())
    }

    /// Requires a valid RSA-SHA1 signature on the `"textures"` property, verifies it against
    /// `public_key_pem`, and decodes the [`TexturesPayload`].
    #[cfg_attr(docsrs, doc(cfg(feature = "yggdrasil-verify")))]
    pub fn decode_and_verify_textures(&self, public_key_pem: &str) -> Result<TexturesPayload> {
        let prop = self
            .properties
            .iter()
            .find(|p| p.name == "textures")
            .ok_or(Error::MissingTexturesProperty)?;
        prop.verify_signature(public_key_pem)?;
        decode_textures_value(&prop.value)
    }
}
