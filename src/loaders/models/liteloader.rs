use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Official LiteLoader `versions.json` manifest.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct LiteLoaderManifest {
    #[serde(default)]
    pub meta: serde_json::Value,
    #[serde(default)]
    pub versions: HashMap<String, LiteLoaderMcVersions>,
}

/// LiteLoader builds grouped under a single Minecraft version.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct LiteLoaderMcVersions {
    #[serde(default)]
    pub artefacts: HashMap<String, HashMap<String, LiteLoaderArtifact>>,
    #[serde(default)]
    pub snapshots: Option<serde_json::Value>,
    #[serde(default)]
    pub repo: Option<serde_json::Value>,
}

/// Individual LiteLoader build descriptor.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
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
