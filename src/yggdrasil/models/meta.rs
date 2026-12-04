use std::collections::HashMap;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};

/// Metadata returned by `GET /` on an authlib-injector / Yggdrasil API root.
#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ServerMetadata {
    #[serde(default)]
    pub meta: MetaInfo,
    #[serde(default)]
    pub skin_domains: Vec<String>,
    #[serde(rename = "signaturePublickey", default)]
    pub signature_public_key: String,
}

/// Descriptive server metadata nested under `ServerMetadata::meta`.
#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MetaInfo {
    #[serde(default)]
    pub server_name: Option<String>,
    #[serde(default)]
    pub implementation_name: Option<String>,
    #[serde(default)]
    pub implementation_version: Option<String>,
    #[serde(default)]
    pub links: Option<MetaLinks>,
    #[serde(rename = "feature.non_email_login")]
    #[serde(default)]
    pub feature_non_email_login: Option<bool>,
    #[serde(rename = "feature.legacy_skin_api")]
    #[serde(default)]
    pub feature_legacy_skin_api: Option<bool>,
    #[serde(rename = "feature.no_mojang_namespace")]
    #[serde(default)]
    pub feature_no_mojang_namespace: Option<bool>,
    #[serde(rename = "feature.enable_mojang_anti_features")]
    #[serde(default)]
    pub feature_enable_mojang_anti_features: Option<bool>,
    #[serde(rename = "feature.enable_profile_key")]
    #[serde(default)]
    pub feature_enable_profile_key: Option<bool>,
    #[serde(rename = "feature.username_check")]
    #[serde(default)]
    pub feature_username_check: Option<bool>,
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Optional links advertised by the Yggdrasil server.
#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MetaLinks {
    #[serde(default)]
    pub homepage: Option<String>,
    #[serde(default)]
    pub register: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, String>,
}

/// Parsed server metadata paired with the exact raw JSON string returned by the server
/// (useful for `authlib-injector`'s `prefetched` JVM parameter).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetadataDocument {
    pub metadata: ServerMetadata,
    pub raw_json: String,
}

impl MetadataDocument {
    /// Encodes the raw metadata JSON document as Base64 for `-Dauthlibinjector.yggdrasil.prefetched`.
    #[must_use]
    pub fn to_prefetched_base64(&self) -> String {
        STANDARD.encode(self.raw_json.as_bytes())
    }
}
