use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::util::serialize_option_json;

/// Release channel of a Modrinth version.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum VersionType {
    Release,
    Beta,
    Alpha,
    #[serde(other)]
    Unknown,
}

/// Moderation status of a Modrinth version.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum VersionStatus {
    Listed,
    Archived,
    Draft,
    Unlisted,
    Scheduled,
    #[serde(other)]
    Unknown,
}

/// File hashes embedded in [`VersionFile`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct FileHashes {
    pub sha512: String,
    pub sha1: String,
}

/// Special file role inside a version.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum FileType {
    RequiredResourcePack,
    OptionalResourcePack,
    SourcesJar,
    DevJar,
    JavadocJar,
    Signature,
    #[serde(other)]
    Unknown,
}

/// Downloadable file belonging to a [`Version`].
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct VersionFile {
    pub hashes: FileHashes,
    pub url: Url,
    pub filename: String,
    pub primary: bool,
    pub size: u64,
    #[serde(default)]
    pub file_type: Option<FileType>,
}

/// Dependency relationship declared by a [`Version`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct Dependency {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    pub dependency_type: DependencyType,
}

/// Dependency kind in [`Dependency`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DependencyType {
    Required,
    Optional,
    Incompatible,
    Embedded,
    #[serde(other)]
    Unknown,
}

/// Complete Modrinth project version object.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Version {
    pub id: String,
    pub project_id: String,
    pub author_id: String,
    pub featured: bool,
    pub name: String,
    pub version_number: String,
    #[serde(default)]
    pub changelog: Option<String>,
    #[serde(default)]
    pub changelog_url: Option<Url>,
    pub date_published: DateTime<Utc>,
    pub downloads: u64,
    pub version_type: VersionType,
    pub status: VersionStatus,
    #[serde(default)]
    pub requested_status: Option<VersionStatus>,
    #[serde(default)]
    pub files: Vec<VersionFile>,
    #[serde(default)]
    pub dependencies: Vec<Dependency>,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub loaders: Vec<String>,
}

impl Version {
    /// Returns the primary downloadable file, falling back to the first file if none is
    /// explicitly marked `primary`.
    pub fn primary_file(&self) -> Option<&VersionFile> {
        self.files
            .iter()
            .find(|f| f.primary)
            .or_else(|| self.files.first())
    }
}

/// Hash algorithm accepted by Modrinth `/v2/version_file` endpoints.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum HashAlgorithm {
    Sha1,
    Sha512,
}

impl HashAlgorithm {
    /// Returns the query/URL string (`"sha1"` or `"sha512"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            HashAlgorithm::Sha1 => "sha1",
            HashAlgorithm::Sha512 => "sha512",
        }
    }
}

/// Fluent query builder for `GET /v2/project/{id|slug}/version`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct VersionListQuery {
    #[serde(serialize_with = "serialize_option_json")]
    pub loaders: Option<Vec<String>>,
    #[serde(serialize_with = "serialize_option_json")]
    pub game_versions: Option<Vec<String>>,
    pub featured: Option<bool>,
}

impl VersionListQuery {
    pub fn new() -> Self {
        Self::default()
    }

    /// Filters by loader IDs (e.g. `["fabric"]`).
    pub fn loaders(mut self, loaders: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.loaders = Some(loaders.into_iter().map(Into::into).collect());
        self
    }

    /// Filters by Minecraft game versions (e.g. `["1.20.1"]`).
    pub fn game_versions(
        mut self,
        game_versions: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.game_versions = Some(game_versions.into_iter().map(Into::into).collect());
        self
    }

    pub fn featured(mut self, featured: bool) -> Self {
        self.featured = Some(featured);
        self
    }
}

/// Request body for `POST /v2/version_file/{hash}/update`.
#[derive(Clone, Debug, Serialize)]
pub struct LatestVersionRequest {
    pub loaders: Vec<String>,
    pub game_versions: Vec<String>,
}

/// Request body for `POST /v2/version_files/update`.
#[derive(Clone, Debug, Serialize)]
pub struct LatestVersionsRequest {
    pub hashes: Vec<String>,
    pub algorithm: HashAlgorithm,
    pub loaders: Vec<String>,
    pub game_versions: Vec<String>,
}

/// JSON metadata part (`data`) for `POST /v2/version`.
#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
#[derive(Clone, Debug, Serialize)]
pub struct CreateVersionRequest {
    pub name: String,
    pub version_number: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changelog: Option<String>,
    pub dependencies: Vec<Dependency>,
    pub game_versions: Vec<String>,
    pub version_type: VersionType,
    pub loaders: Vec<String>,
    pub featured: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<VersionStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_status: Option<VersionStatus>,
    pub project_id: String,
    pub file_parts: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_file: Option<String>,
}

/// Patch payload for `PATCH /v2/version/{id}`.
#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
#[derive(Clone, Debug, Default, Serialize)]
pub struct ModifyVersionRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changelog: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dependencies: Option<Vec<Dependency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_versions: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_type: Option<VersionType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loaders: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub featured: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<VersionStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_status: Option<VersionStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_file: Option<Vec<String>>,
}

/// Request payload for `POST /v2/version/{id}/schedule`.
#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
#[derive(Clone, Debug, Serialize)]
pub struct ScheduleVersionRequest {
    pub time: DateTime<Utc>,
    pub requested_status: VersionStatus,
}
