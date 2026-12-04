use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;

use super::common::define_u8_enum;
use super::mods::ModLoaderType;
use crate::util::deserialize_optional_url;

/// A CurseForge mod file returned by `/v1/mods/{modId}/files` and `/v1/mods/files`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct File {
    pub id: u32,
    pub game_id: u32,
    pub mod_id: u32,
    pub is_available: bool,
    pub display_name: String,
    pub file_name: String,
    pub release_type: FileReleaseType,
    pub file_status: FileStatus,
    #[serde(default)]
    pub hashes: Vec<FileHash>,
    pub file_date: DateTime<Utc>,
    pub file_length: u64,
    pub download_count: u64,
    #[serde(default)]
    pub file_size_on_disk: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_optional_url")]
    pub download_url: Option<Url>,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub sortable_game_versions: Vec<SortableGameVersion>,
    #[serde(default)]
    pub dependencies: Vec<FileDependency>,
    #[serde(default)]
    pub expose_as_alternative: Option<bool>,
    #[serde(default)]
    pub parent_project_file_id: Option<u32>,
    #[serde(default)]
    pub alternate_file_id: Option<u32>,
    #[serde(default)]
    pub is_server_pack: Option<bool>,
    #[serde(default)]
    pub server_pack_file_id: Option<u32>,
    #[serde(default)]
    pub is_early_access_content: Option<bool>,
    #[serde(default)]
    pub early_access_end_date: Option<DateTime<Utc>>,
    pub file_fingerprint: u32,
    #[serde(default)]
    pub modules: Vec<FileModule>,
}

#[cfg(feature = "curseforge-cdn-fallback")]
#[cfg_attr(docsrs, doc(cfg(feature = "curseforge-cdn-fallback")))]
impl File {
    /// Returns `download_url` when provided, or synthesizes an unofficial `edge.forgecdn.net`
    /// fallback URL (`https://edge.forgecdn.net/files/{id/1000}/{id%1000}/{file_name}`) when
    /// `download_url` is omitted.
    ///
    /// # Risks
    ///
    /// - **Undocumented endpoint**: This URL layout is not part of the official CurseForge Core
    ///   REST API contract and may break or return errors without notice.
    /// - **Author distribution opt-out / ToS risk**: CurseForge omits `download_url` when a mod
    ///   author disables third-party distribution. Synthesizing a direct CDN URL bypasses that
    ///   opt-out and may violate CurseForge Terms of Service or API guidelines; prefer
    ///   [`File::download_url`] or directing users to the CurseForge website.
    #[must_use]
    pub fn edge_download_url(&self) -> Option<Url> {
        if let Some(ref url) = self.download_url {
            return Some(url.clone());
        }
        let major = self.id / 1000;
        let minor = self.id % 1000;
        let encoded_name = crate::util::encode_path_segment(&self.file_name).ok()?;
        Url::parse(&format!(
            "https://edge.forgecdn.net/files/{major}/{minor}/{encoded_name}"
        ))
        .ok()
    }
}

define_u8_enum! {
    /// Release stability channel for a CurseForge [`File`].
    pub enum FileReleaseType {
        Release = 1,
        Beta = 2,
        Alpha = 3,
    }
}

define_u8_enum! {
    /// Moderation/processing status of a [`File`].
    pub enum FileStatus {
        Processing = 1,
        ChangesRequired = 2,
        UnderReview = 3,
        Approved = 4,
        Rejected = 5,
        MalwareDetected = 6,
        Deleted = 7,
        Archived = 8,
        Testing = 9,
        Released = 10,
        ReadyForReview = 11,
        Deprecated = 12,
        Baking = 13,
        AwaitingPublishing = 14,
        FailedPublishing = 15,
    }
}

/// Cryptographic hash entry for a [`File`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct FileHash {
    pub value: String,
    pub algo: HashAlgorithm,
}

define_u8_enum! {
    /// Hash algorithm identifier in CurseForge [`FileHash`].
    pub enum HashAlgorithm {
        Sha1 = 1,
        Md5 = 2,
    }
}

/// Sortable version tag attached to a [`File`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SortableGameVersion {
    pub game_version_name: String,
    pub game_version_padded: String,
    pub game_version: String,
    pub game_version_release_date: DateTime<Utc>,
    #[serde(default)]
    pub game_version_type_id: Option<u32>,
}

/// Dependency relation attached to a [`File`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileDependency {
    pub mod_id: u32,
    pub relation_type: FileRelationType,
}

define_u8_enum! {
    /// CurseForge dependency relation kind.
    pub enum FileRelationType {
        EmbeddedLibrary = 1,
        OptionalDependency = 2,
        RequiredDependency = 3,
        Tool = 4,
        Incompatible = 5,
        Include = 6,
    }
}

/// Archive module descriptor inside a [`File`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct FileModule {
    pub name: String,
    pub fingerprint: u32,
}

/// Query parameters for `GET /v1/mods/{modId}/files`.
#[non_exhaustive]
#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModFilesQuery {
    pub game_version: Option<String>,
    pub mod_loader_type: Option<ModLoaderType>,
    pub game_version_type_id: Option<u32>,
    pub index: Option<u32>,
    pub page_size: Option<u32>,
}

impl ModFilesQuery {
    /// Creates an empty [`ModFilesQuery`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Filters files by Minecraft game version string (e.g. `"1.20.1"`).
    #[must_use]
    pub fn game_version(mut self, version: impl Into<String>) -> Self {
        self.game_version = Some(version.into());
        self
    }

    /// Filters files by mod loader type.
    #[must_use]
    pub fn mod_loader_type(mut self, loader: ModLoaderType) -> Self {
        self.mod_loader_type = Some(loader);
        self
    }

    /// Filters files by CurseForge game version type ID.
    #[must_use]
    pub fn game_version_type_id(mut self, game_version_type_id: u32) -> Self {
        self.game_version_type_id = Some(game_version_type_id);
        self
    }

    /// Sets the zero-based pagination offset (`index`).
    #[must_use]
    pub fn index(mut self, index: u32) -> Self {
        self.index = Some(index);
        self
    }

    /// Sets the maximum number of files per page (`pageSize`).
    #[must_use]
    pub fn page_size(mut self, page_size: u32) -> Self {
        self.page_size = Some(page_size);
        self
    }
}
