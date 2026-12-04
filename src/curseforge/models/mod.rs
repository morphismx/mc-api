//! CurseForge Core REST API data models and query/request builders.

/// Mod and resource category models.
pub mod categories;
/// Shared pagination, envelope, and enum helper models.
pub mod common;
/// Mod file and download metadata models.
pub mod files;
/// Exact and fuzzy Murmur2 fingerprint matching models.
pub mod fingerprints;
/// Supported game and version-type models.
pub mod games;
/// Minecraft game version and mod loader metadata models.
pub mod minecraft;
/// Mod project, search, description, and featured mod models.
pub mod mods;

pub use categories::{CategoriesQuery, Category};
pub(crate) use common::DataEnvelope;
pub use common::{MINECRAFT_GAME_ID, PaginatedData, Pagination, SortOrder};
pub use files::{
    File, FileDependency, FileHash, FileModule, FileRelationType, FileReleaseType, FileStatus,
    HashAlgorithm, ModFilesQuery, SortableGameVersion,
};
pub use fingerprints::{
    FingerprintFuzzyMatch, FingerprintFuzzyMatchResult, FingerprintMatch, FingerprintMatchesResult,
    FolderFingerprint, FuzzyFingerprintRequest,
};
pub use games::{
    CoreApiStatus, CoreStatus, Game, GameAssets, GameVersion, GameVersionType, GameVersionsByType,
    GameVersionsByTypeV2, GamesQuery,
};
pub use minecraft::{
    GameVersionStatus, GameVersionTypeStatus, MinecraftGameVersion, MinecraftModLoaderIndex,
    MinecraftModLoaderVersion, ModLoadersQuery,
};
pub use mods::{
    FeaturedModsRequest, FeaturedModsResponse, FileIndex, Mod, ModAsset, ModAuthor,
    ModDescriptionQuery, ModLinks, ModLoaderType, ModSearchQuery, ModStatus, ModsSearchSortField,
};
