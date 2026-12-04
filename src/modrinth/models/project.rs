use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;

/// Modrinth project kind.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ProjectType {
    Mod,
    Modpack,
    Resourcepack,
    Shader,
    Plugin,
    Datapack,
    #[serde(other)]
    Unknown,
}

impl ProjectType {
    pub const fn as_str(self) -> &'static str {
        match self {
            ProjectType::Mod => "mod",
            ProjectType::Modpack => "modpack",
            ProjectType::Resourcepack => "resourcepack",
            ProjectType::Shader => "shader",
            ProjectType::Plugin => "plugin",
            ProjectType::Datapack => "datapack",
            ProjectType::Unknown => "unknown",
        }
    }
}

/// Publication status of a Modrinth project.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Approved,
    Archived,
    Rejected,
    Draft,
    Unlisted,
    Processing,
    Withheld,
    Scheduled,
    Private,
    #[serde(other)]
    Unknown,
}

/// Requested status when submitting or creating a project.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum RequestedStatus {
    Approved,
    Archived,
    Unlisted,
    Private,
    Draft,
    #[serde(other)]
    Unknown,
}

/// Client/server side compatibility level.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SideSupport {
    Required,
    Optional,
    Unsupported,
    #[serde(other)]
    Unknown,
}

impl SideSupport {
    pub const fn as_str(self) -> &'static str {
        match self {
            SideSupport::Required => "required",
            SideSupport::Optional => "optional",
            SideSupport::Unsupported => "unsupported",
            SideSupport::Unknown => "unknown",
        }
    }
}

/// Donation link attached to a project.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct DonationLink {
    pub id: String,
    pub platform: String,
    pub url: Url,
}

/// Gallery image attached to a project.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct GalleryImage {
    pub url: Url,
    pub featured: bool,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    pub created: DateTime<Utc>,
    #[serde(default)]
    pub ordering: Option<i32>,
}

/// License reference embedded in [`Project`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct LicenseRef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub url: Option<Url>,
}

/// Moderation notice attached to a Modrinth [`Project`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct ModeratorMessage {
    pub message: String,
    #[serde(default)]
    pub body: Option<String>,
}

/// Complete Modrinth project object returned by `/v2/project/{id|slug}`.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Project {
    pub id: String,
    pub slug: String,
    pub project_type: ProjectType,
    pub team: String,
    pub title: String,
    pub description: String,
    pub body: String,
    #[serde(default)]
    pub body_url: Option<Url>,
    pub published: DateTime<Utc>,
    pub updated: DateTime<Utc>,
    #[serde(default)]
    pub approved: Option<DateTime<Utc>>,
    #[serde(default)]
    pub queued: Option<DateTime<Utc>>,
    pub status: ProjectStatus,
    #[serde(default)]
    pub requested_status: Option<RequestedStatus>,
    #[serde(default)]
    pub moderator_message: Option<ModeratorMessage>,
    pub license: LicenseRef,
    pub client_side: SideSupport,
    pub server_side: SideSupport,
    pub downloads: u64,
    pub followers: u64,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub additional_categories: Vec<String>,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub loaders: Vec<String>,
    #[serde(default)]
    pub versions: Vec<String>,
    #[serde(default)]
    pub icon_url: Option<Url>,
    #[serde(default)]
    pub issues_url: Option<Url>,
    #[serde(default)]
    pub source_url: Option<Url>,
    #[serde(default)]
    pub wiki_url: Option<Url>,
    #[serde(default)]
    pub discord_url: Option<Url>,
    #[serde(default)]
    pub donation_urls: Vec<DonationLink>,
    #[serde(default)]
    pub gallery: Vec<GalleryImage>,
    #[serde(default)]
    pub color: Option<u32>,
    #[serde(default)]
    pub thread_id: Option<String>,
    #[serde(default)]
    pub monetization_status: Option<String>,
}

/// Response returned by `GET /v2/project/{id|slug}/check`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct ProjectValidity {
    pub id: String,
}

/// Response returned by `GET /v2/project/{id|slug}/dependencies`.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProjectDependencies {
    pub projects: Vec<Project>,
    pub versions: Vec<super::Version>,
}

/// In-memory file payload for multipart upload endpoints (project creation icon and version files).
#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
#[derive(Clone, Debug)]
pub struct UploadFile {
    pub file_name: String,
    pub mime_type: String,
    pub bytes: Vec<u8>,
}

#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
impl UploadFile {
    pub fn new(file_name: impl Into<String>, mime_type: impl Into<String>, bytes: Vec<u8>) -> Self {
        Self {
            file_name: file_name.into(),
            mime_type: mime_type.into(),
            bytes,
        }
    }
}

/// Payload for creating a new project via `POST /v2/project`.
#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
#[derive(Clone, Debug, Serialize)]
pub struct CreateProjectRequest {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub categories: Vec<String>,
    pub client_side: SideSupport,
    pub server_side: SideSupport,
    pub body: String,
    pub project_type: ProjectType,
    pub license_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issues_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wiki_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discord_url: Option<String>,
    #[serde(default)]
    pub is_draft: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_versions: Option<Vec<serde_json::Value>>,
}

/// Patch payload for `PATCH /v2/project/{id|slug}`.
#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
#[derive(Clone, Debug, Default, Serialize)]
pub struct ModifyProjectRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub categories: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_categories: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_side: Option<SideSupport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server_side: Option<SideSupport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<RequestedStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issues_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wiki_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discord_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub donation_urls: Option<Vec<DonationLink>>,
}

/// Bulk patch payload for `PATCH /v2/projects`.
#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
#[derive(Clone, Debug, Default, Serialize)]
pub struct BulkEditProjectsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub categories: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add_categories: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_categories: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub donation_urls: Option<Vec<DonationLink>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issues_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wiki_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discord_url: Option<String>,
}

/// Query parameters for `POST /v2/project/{id|slug}/gallery`.
#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
#[derive(Clone, Debug, Serialize)]
pub struct AddGalleryImageRequest {
    pub ext: String,
    pub featured: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ordering: Option<i32>,
}

#[cfg(feature = "modrinth-write")]
impl AddGalleryImageRequest {
    pub fn new(ext: impl Into<String>, featured: bool) -> Self {
        Self {
            ext: ext.into(),
            featured,
            title: None,
            description: None,
            ordering: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn ordering(mut self, ordering: i32) -> Self {
        self.ordering = Some(ordering);
        self
    }
}

/// Query parameters for `PATCH /v2/project/{id|slug}/gallery`.
#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
#[derive(Clone, Debug, Serialize)]
pub struct ModifyGalleryImageRequest {
    pub url: Url,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub featured: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ordering: Option<i32>,
}

#[cfg(feature = "modrinth-write")]
impl ModifyGalleryImageRequest {
    pub fn new(url: Url) -> Self {
        Self {
            url,
            featured: None,
            title: None,
            description: None,
            ordering: None,
        }
    }

    pub fn featured(mut self, featured: bool) -> Self {
        self.featured = Some(featured);
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn ordering(mut self, ordering: i32) -> Self {
        self.ordering = Some(ordering);
        self
    }
}

/// Request payload for `POST /v2/project/{id|slug}/schedule`.
#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
#[derive(Clone, Debug, Serialize)]
pub struct ScheduleProjectRequest {
    pub time: DateTime<Utc>,
    pub requested_status: RequestedStatus,
}
