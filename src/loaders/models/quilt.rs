use serde::{Deserialize, Serialize};
use url::Url;

/// Complete `/v3/versions` response from Quilt Meta.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct QuiltAllVersions {
    #[serde(default)]
    pub game: Vec<QuiltGameVersion>,
    #[serde(default)]
    pub loader: Vec<QuiltLoaderVersion>,
    #[serde(default)]
    pub installer: Vec<QuiltInstallerVersion>,
    #[serde(default)]
    pub hashed: Vec<QuiltHashedVersion>,
}

/// Minecraft game version entry in Quilt Meta.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct QuiltGameVersion {
    pub version: String,
    pub stable: bool,
}

/// Quilt Loader version entry.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct QuiltLoaderVersion {
    pub separator: String,
    pub build: u32,
    pub maven: String,
    pub version: String,
}

/// Quilt Hashed Mojmap version entry.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct QuiltHashedVersion {
    pub maven: String,
    pub version: String,
}

/// Quilt Installer version entry.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct QuiltInstallerVersion {
    pub url: Url,
    pub maven: String,
    pub version: String,
}

/// Combined loader + hashed + launcher metadata returned by
/// `/v3/versions/loader/{game_version}`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QuiltLoaderEntry {
    pub loader: QuiltLoaderVersion,
    pub hashed: QuiltHashedVersion,
    #[serde(default)]
    pub launcher_meta: Option<serde_json::Value>,
}
