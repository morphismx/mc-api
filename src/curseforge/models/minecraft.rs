use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;

use super::common::define_u8_enum;
use super::mods::ModLoaderType;
use crate::util::deserialize_optional_url;

define_u8_enum! {
    /// Status of a Minecraft game version entry (`1 = Approved, 2 = Deleted, 3 = New`).
    pub enum GameVersionStatus {
        Approved = 1,
        Deleted = 2,
        New = 3,
    }
}

define_u8_enum! {
    /// Status of a game version type (`1 = Normal, 2 = Deleted`).
    pub enum GameVersionTypeStatus {
        Normal = 1,
        Deleted = 2,
    }
}

/// Minecraft game version metadata returned by `GET /v1/minecraft/version`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MinecraftGameVersion {
    pub id: u32,
    pub game_version_id: u32,
    pub version_string: String,
    #[serde(default, deserialize_with = "deserialize_optional_url")]
    pub jar_download_url: Option<Url>,
    #[serde(default, deserialize_with = "deserialize_optional_url")]
    pub json_download_url: Option<Url>,
    #[serde(default)]
    pub approved: bool,
    pub date_modified: DateTime<Utc>,
    pub game_version_type_id: u32,
    pub game_version_status: GameVersionStatus,
    pub game_version_type_status: GameVersionTypeStatus,
}

/// Summary mod loader entry returned by `/v1/minecraft/modloader`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MinecraftModLoaderIndex {
    pub name: String,
    pub game_version: String,
    pub latest: bool,
    pub recommended: bool,
    pub date_modified: DateTime<Utc>,
    #[serde(rename = "type")]
    pub loader_type: ModLoaderType,
}

/// Detailed mod loader metadata returned by `/v1/minecraft/modloader/{modLoaderName}`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MinecraftModLoaderVersion {
    pub id: u32,
    pub game_version_id: u32,
    pub minecraft_game_version_id: u32,
    pub forge_version: String,
    pub name: String,
    #[serde(rename = "type")]
    pub loader_type: ModLoaderType,
    #[serde(default, deserialize_with = "deserialize_optional_url")]
    pub download_url: Option<Url>,
    pub filename: String,
    pub install_method: u32,
    pub latest: bool,
    pub recommended: bool,
    pub approved: bool,
    pub date_modified: DateTime<Utc>,
    #[serde(default)]
    pub maven_version_string: Option<String>,
    #[serde(default)]
    pub version_json: Option<String>,
    #[serde(default)]
    pub libraries_install_location: Option<String>,
    #[serde(default)]
    pub minecraft_version: Option<String>,
    #[serde(default)]
    pub additional_files_json: Option<String>,
    #[serde(default)]
    pub mod_loader_game_version_id: Option<u32>,
    #[serde(default)]
    pub mod_loader_game_version_type_id: Option<u32>,
    #[serde(default)]
    pub mod_loader_game_version_status: Option<GameVersionStatus>,
    #[serde(default)]
    pub mod_loader_game_version_type_status: Option<GameVersionTypeStatus>,
    #[serde(default)]
    pub mc_game_version_id: Option<u32>,
    #[serde(default)]
    pub mc_game_version_type_id: Option<u32>,
    #[serde(default)]
    pub mc_game_version_status: Option<GameVersionStatus>,
    #[serde(default)]
    pub mc_game_version_type_status: Option<GameVersionTypeStatus>,
    #[serde(default)]
    pub install_profile_json: Option<String>,
}

/// Fluent query builder for `GET /v1/minecraft/modloader`.
#[non_exhaustive]
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModLoadersQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_all: Option<bool>,
}

impl ModLoadersQuery {
    /// Creates an empty [`ModLoadersQuery`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Filters mod loaders compatible with the given Minecraft `version` string.
    #[must_use]
    pub fn version(mut self, version: impl Into<String>) -> Self {
        self.version = Some(version.into());
        self
    }

    /// Includes all loader versions rather than only latest/recommended entries when `true`.
    #[must_use]
    pub fn include_all(mut self, include_all: bool) -> Self {
        self.include_all = Some(include_all);
        self
    }
}
