use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use url::Url;

use crate::error::Result;

/// Official LiteLoader `versions.json` manifest.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct LiteLoaderManifest {
    #[serde(default)]
    pub meta: serde_json::Value,
    #[serde(default)]
    pub versions: HashMap<String, LiteLoaderMcVersions>,
}

/// LiteLoader builds grouped under a single Minecraft version.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct LiteLoaderMcVersions {
    #[serde(default)]
    pub artefacts: HashMap<String, HashMap<String, LiteLoaderArtifact>>,
    #[serde(default)]
    pub snapshots: Option<serde_json::Value>,
    #[serde(default)]
    pub repo: Option<serde_json::Value>,
}

/// Individual LiteLoader build descriptor.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiteLoaderArtifact {
    pub file: String,
    pub version: String,
    pub md5: String,
    pub timestamp: String,
    #[serde(default)]
    pub tweak_class: Option<String>,
    #[serde(default)]
    pub libraries: Vec<serde_json::Value>,
}

/// LiteLoader build entry returned by BMCLAPI `/liteloader/list`
/// (<https://bmclapidoc.bangbang93.com/>).
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BmclapiLiteLoaderEntry {
    pub version: String,
    pub mcversion: String,
    #[serde(default)]
    pub build: Option<serde_json::Value>,
    #[serde(rename = "type", default)]
    pub type_field: Option<String>,
}

/// OptiFine version entry returned by BMCLAPI `/optifine/{mcversion}` and `/optifine/versionlist`.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct OptiFineVersionEntry {
    #[serde(rename = "_id", default)]
    pub id: Option<String>,
    pub mcversion: String,
    pub patch: String,
    #[serde(rename = "type")]
    pub optifine_type: String,
    pub filename: String,
}

impl OptiFineVersionEntry {
    /// Builds the BMCLAPI download URL (`<bmclapi_base>/optifine/{mcversion}/{type}/{patch}`).
    pub fn bmclapi_download_url(&self, bmclapi_base: &str) -> Result<Url> {
        let base = bmclapi_base.trim_end_matches('/');
        let mc = crate::util::encode_path_segment(&self.mcversion)?;
        let kind = crate::util::encode_path_segment(&self.optifine_type)?;
        let patch = crate::util::encode_path_segment(&self.patch)?;
        Ok(Url::parse(&format!("{base}/optifine/{mc}/{kind}/{patch}"))?)
    }
}
