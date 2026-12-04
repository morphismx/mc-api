use serde::{Deserialize, Serialize};
use url::Url;

/// Complete `/v2/versions` response from Fabric Meta.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct FabricAllVersions {
    #[serde(default)]
    pub game: Vec<FabricGameVersion>,
    #[serde(default)]
    pub loader: Vec<FabricLoaderVersion>,
    #[serde(default)]
    pub installer: Vec<FabricInstallerVersion>,
    #[serde(default)]
    pub mappings: Vec<FabricYarnVersion>,
    #[serde(default)]
    pub intermediary: Vec<FabricIntermediaryVersion>,
}

/// Minecraft game version entry in Fabric Meta.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct FabricGameVersion {
    pub version: String,
    pub stable: bool,
}

/// Fabric Loader version entry.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct FabricLoaderVersion {
    pub separator: String,
    pub build: u32,
    pub maven: String,
    pub version: String,
    pub stable: bool,
}

/// Fabric Intermediary mapping version entry.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct FabricIntermediaryVersion {
    pub maven: String,
    pub version: String,
    pub stable: bool,
}

/// Fabric Yarn mapping version entry.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FabricYarnVersion {
    pub game_version: String,
    pub separator: String,
    pub build: u32,
    pub maven: String,
    pub version: String,
    pub stable: bool,
}

/// Fabric Installer version entry.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct FabricInstallerVersion {
    pub url: Url,
    pub maven: String,
    pub version: String,
    pub stable: bool,
}

/// Combined loader + intermediary + launcher metadata returned by
/// `/v2/versions/loader/{game_version}`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FabricLoaderEntry {
    pub loader: FabricLoaderVersion,
    pub intermediary: FabricIntermediaryVersion,
    #[serde(default)]
    pub launcher_meta: Option<serde_json::Value>,
}
