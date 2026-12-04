use serde::{Deserialize, Serialize};
use url::Url;

use super::piston::ReleaseType;
use crate::util::deserialize_optional_url;

/// Pixel dimensions attached to a launcher content image.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct ImageDimensions {
    pub width: u32,
    pub height: u32,
}

/// Image descriptor embedded in launcher news and patch note entries.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct ContentImage {
    #[serde(default)]
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub dimensions: Option<ImageDimensions>,
}

impl ContentImage {
    /// Resolves `self.url` (which is typically a relative path like `"/v2/images/..."`)
    /// against `base_url` (e.g. [`crate::mojang::DEFAULT_LAUNCHER_CONTENT_URL`]).
    #[must_use]
    pub fn resolved_url(&self, base_url: &str) -> Option<Url> {
        Url::parse(base_url).ok()?.join(&self.url).ok()
    }
}

/// Index returned by `GET /v2/javaPatchNotes.json`.
#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct JavaPatchNotes {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub entries: Vec<JavaPatchNoteSummary>,
}

/// Summary entry inside [`JavaPatchNotes`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct JavaPatchNoteSummary {
    pub id: String,
    pub title: String,
    pub version: String,
    #[serde(rename = "type")]
    pub patch_type: ReleaseType,
    #[serde(default)]
    pub image: Option<ContentImage>,
    pub content_path: String,
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default)]
    pub short_text: Option<String>,
    #[serde(default)]
    pub needs_translation: Option<bool>,
}

/// Full HTML patch-note detail fetched from `/v2/{contentPath}`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct JavaPatchNoteDetail {
    pub id: String,
    pub title: String,
    pub version: String,
    #[serde(rename = "type")]
    pub patch_type: ReleaseType,
    #[serde(default)]
    pub image: Option<ContentImage>,
    pub body: String,
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default)]
    pub needs_translation: Option<bool>,
}

/// News feed returned by `GET /v2/news.json`.
#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LauncherNews {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub entries: Vec<LauncherNewsEntry>,
}

/// Individual news card inside [`LauncherNews`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LauncherNewsEntry {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub play_page_image: Option<ContentImage>,
    #[serde(default)]
    pub news_page_image: Option<ContentImage>,
    #[serde(default, deserialize_with = "deserialize_optional_url")]
    pub read_more_link: Option<Url>,
    #[serde(default)]
    pub card_border: Option<bool>,
    #[serde(default)]
    pub article_body: Option<String>,
    #[serde(default)]
    pub news_type: Vec<String>,
    #[serde(default)]
    pub needs_translation: Option<bool>,
}
