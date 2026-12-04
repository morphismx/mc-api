use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;

use super::common::define_u8_enum;
use super::mods::ModLoaderType;

/// A CurseForge mod file returned by `/v1/mods/{modId}/files` and `/v1/mods/files`.
#[derive(Clone, Debug, Deserialize, Serialize)]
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
    #[serde(default)]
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
    pub file_fingerprint: u64,
    #[serde(default)]
    pub modules: Vec<FileModule>,
}

impl File {
    /// Returns `download_url` when provided, or constructs the fallback `edge.forgecdn.net`
    /// CDN URL from `id` and `file_name` when distribution is blocked/omitted.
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
    pub algo: HashAlgo,
}

define_u8_enum! {
    /// Hash algorithm identifier in CurseForge [`FileHash`].
    pub enum HashAlgo {
        Sha1 = 1,
        Md5 = 2,
    }
}

/// Sortable version tag attached to a [`File`].
#[derive(Clone, Debug, Deserialize, Serialize)]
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
    pub fingerprint: u64,
}

/// Query parameters for `GET /v1/mods/{modId}/files`.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModFilesQuery {
    pub game_version: Option<String>,
    pub mod_loader_type: Option<ModLoaderType>,
    pub game_version_type_id: Option<u32>,
    pub index: Option<u32>,
    pub page_size: Option<u32>,
}

impl ModFilesQuery {
    /// Creates an empty file filter query.
    pub fn new() -> Self {
        Self::default()
    }

    /// Filters files matching `game_version`.
    pub fn game_version(mut self, version: impl Into<String>) -> Self {
        self.game_version = Some(version.into());
        self
    }

    /// Filters files targeting `loader`.
    pub fn mod_loader_type(mut self, loader: ModLoaderType) -> Self {
        self.mod_loader_type = Some(loader);
        self
    }

    /// Sets pagination offset.
    pub fn index(mut self, index: u32) -> Self {
        self.index = Some(index);
        self
    }

    /// Sets page size.
    pub fn page_size(mut self, page_size: u32) -> Self {
        self.page_size = Some(page_size);
        self
    }
}
