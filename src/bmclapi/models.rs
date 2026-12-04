use serde::{Deserialize, Serialize};
use url::Url;

use crate::error::Result;

/// Forge build entry returned by BMCLAPI `/forge/minecraft/{mcversion}`.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BmclapiForgeEntry {
    #[serde(rename = "_id", default)]
    pub id: Option<String>,
    pub build: u32,
    #[serde(rename = "mcversion")]
    pub mc_version: String,
    pub version: String,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub modified: Option<String>,
    #[serde(default)]
    pub files: Vec<BmclapiForgeFile>,
}

/// Individual downloadable artifact entry inside [`BmclapiForgeEntry`].
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BmclapiForgeFile {
    pub format: String,
    pub category: String,
    #[serde(default)]
    pub hash: Option<String>,
}

/// NeoForge build entry returned by BMCLAPI `/neoforge/list/{mcversion}`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BmclapiNeoForgeEntry {
    #[serde(rename = "_id", default)]
    pub id: Option<String>,
    pub raw_version: String,
    pub version: String,
    #[serde(rename = "mcversion")]
    pub mc_version: String,
    #[serde(default)]
    pub installer_path: Option<String>,
}

/// LiteLoader build entry returned by BMCLAPI `/liteloader/list`.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BmclapiLiteLoaderEntry {
    pub version: String,
    #[serde(rename = "mcversion")]
    pub mc_version: String,
    #[serde(default)]
    pub build: Option<serde_json::Value>,
    #[serde(rename = "type", default)]
    pub release_type: Option<String>,
}

/// OptiFine version entry returned by BMCLAPI `/optifine/{mcversion}` and `/optifine/versionlist`.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct OptiFineVersionEntry {
    #[serde(rename = "_id", default)]
    pub id: Option<String>,
    #[serde(rename = "mcversion")]
    pub mc_version: String,
    pub patch: String,
    #[serde(rename = "type")]
    pub optifine_type: String,
    pub filename: String,
}

impl OptiFineVersionEntry {
    /// Builds the BMCLAPI download URL (`<bmclapi_base>/optifine/{mcversion}/{type}/{patch}`).
    pub fn bmclapi_download_url(&self, bmclapi_base: &str) -> Result<Url> {
        let base = bmclapi_base.trim_end_matches('/');
        let mc = crate::util::encode_path_segment(&self.mc_version)?;
        let kind = crate::util::encode_path_segment(&self.optifine_type)?;
        let patch = crate::util::encode_path_segment(&self.patch)?;
        Ok(Url::parse(&format!("{base}/optifine/{mc}/{kind}/{patch}"))?)
    }
}
