use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;

use super::common::MINECRAFT_GAME_ID;
use crate::util::deserialize_optional_url;

/// A CurseForge mod/resource category returned by `/v1/categories`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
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

/// Fluent query builder for `GET /v1/categories`.
#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoriesQuery {
    pub game_id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classes_only: Option<bool>,
}

impl CategoriesQuery {
    /// Creates a category query scoped to `game_id`.
    #[must_use]
    pub fn new(game_id: u32) -> Self {
        Self {
            game_id,
            class_id: None,
            classes_only: None,
        }
    }

    /// Creates a category query scoped to Minecraft (`432`).
    #[must_use]
    pub fn minecraft() -> Self {
        Self::new(MINECRAFT_GAME_ID)
    }

    /// Filters subcategories belonging to `class_id`.
    #[must_use]
    pub fn class_id(mut self, class_id: u32) -> Self {
        self.class_id = Some(class_id);
        self
    }

    /// Requests only top-level class categories when `true`.
    #[must_use]
    pub fn classes_only(mut self, classes_only: bool) -> Self {
        self.classes_only = Some(classes_only);
        self
    }
}
