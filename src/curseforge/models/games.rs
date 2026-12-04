use crate::util::deserialize_optional_url;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;

use super::common::define_u8_enum;
use super::minecraft::GameVersionTypeStatus;

/// A game entry returned by `/v1/games`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: u32,
    pub name: String,
    pub slug: String,
    pub date_modified: DateTime<Utc>,
    pub assets: GameAssets,
    pub status: CoreStatus,
    pub api_status: CoreApiStatus,
}

/// Asset URLs associated with a [`Game`].
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAssets {
    #[serde(default, deserialize_with = "deserialize_optional_url")]
    pub icon_url: Option<Url>,
    #[serde(default, deserialize_with = "deserialize_optional_url")]
    pub tile_url: Option<Url>,
    #[serde(default, deserialize_with = "deserialize_optional_url")]
    pub cover_url: Option<Url>,
}

define_u8_enum! {
    /// Publishing status of a game on CurseForge.
    pub enum CoreStatus {
        Draft = 1,
        Test = 2,
        PendingReview = 3,
        Rejected = 4,
        Approved = 5,
        Live = 6,
    }
}

define_u8_enum! {
    /// API visibility status of a game on CurseForge.
    pub enum CoreApiStatus {
        Private = 1,
        Public = 2,
    }
}

/// Game version type metadata returned by `/v1/games/{gameId}/version-types`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameVersionType {
    pub id: u32,
    pub game_id: u32,
    pub name: String,
    pub slug: String,
    #[serde(default)]
    pub is_syncable: Option<bool>,
    #[serde(default)]
    pub status: Option<GameVersionTypeStatus>,
}

/// Game versions grouped by type returned by `/v1/games/{gameId}/versions`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameVersionsByType {
    #[serde(rename = "type")]
    pub version_type: u32,
    pub versions: Vec<String>,
}

/// Detailed game versions grouped by type returned by `/v2/games/{gameId}/versions`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameVersionsByTypeV2 {
    #[serde(rename = "type")]
    pub version_type: u32,
    pub versions: Vec<GameVersion>,
}

/// Individual version item inside [`GameVersionsByTypeV2`].
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameVersion {
    pub id: u32,
    pub slug: String,
    pub name: String,
}
