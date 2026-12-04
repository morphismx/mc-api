use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::util::deserialize_optional_url;

/// A CurseForge mod/resource category returned by `/v1/categories`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: u32,
    pub game_id: u32,
    pub name: String,
    pub slug: String,
    #[serde(default, deserialize_with = "deserialize_optional_url")]
    pub url: Option<Url>,
    #[serde(default, deserialize_with = "deserialize_optional_url")]
    pub icon_url: Option<Url>,
    pub date_modified: DateTime<Utc>,
    #[serde(default)]
    pub is_class: Option<bool>,
    #[serde(default)]
    pub class_id: Option<u32>,
    #[serde(default)]
    pub parent_category_id: Option<u32>,
    #[serde(default)]
    pub display_index: Option<i32>,
}
