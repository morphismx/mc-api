//! Modrinth Labrinth v2 API data models and query/request builders.

/// Instance statistics and Forge update-checker models.
pub mod misc;
/// Project, gallery, license, and project mutation request models.
pub mod project;
/// Search facet builder, query, and hit result models.
pub mod search;
/// Category, loader, game version, license, and donation tag models.
pub mod tag;
/// Project team member and member mutation request models.
pub mod team;
/// User account, payout history, and user mutation request models.
pub mod user;
/// Version, file hash, dependency, and version mutation request models.
pub mod version;

pub use misc::{ForgePromos, ForgeUpdates, Statistics};
#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
pub use project::{
    AddGalleryImageRequest, BulkEditProjectsRequest, CreateProjectRequest,
    ModifyGalleryImageRequest, ModifyProjectRequest, ScheduleProjectRequest, UploadFile,
};
pub use project::{
    DonationLink, GalleryImage, LicenseRef, ModeratorMessage, Project, ProjectDependencies,
    ProjectStatus, ProjectType, ProjectValidity, RequestedStatus, SideSupport,
};
pub use search::{
    Facet, FacetBuilder, FacetOperator, SearchHit, SearchIndex, SearchQuery, SearchResults,
};
pub use tag::{
    CategoryTag, DonationPlatformTag, FullLicense, GameVersionTag, LicenseTag, LoaderTag,
};
#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
pub use team::ModifyTeamMemberRequest;
pub use team::TeamMember;
#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
pub use user::ModifyUserRequest;
pub use user::{PayoutData, PayoutEntry, PayoutHistory, User, UserRole};
#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
pub use version::{CreateVersionRequest, ModifyVersionRequest, ScheduleVersionRequest};
pub use version::{
    Dependency, DependencyType, FileHashes, FileType, HashAlgorithm, LatestVersionRequest,
    LatestVersionsRequest, Version, VersionFile, VersionStatus, VersionType, VersionsQuery,
};
