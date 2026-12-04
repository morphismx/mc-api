//! Java runtime metadata models for Adoptium, Azul Zulu, and Mojang runtimes.

/// Eclipse Adoptium Temurin v3 models.
pub mod adoptium;
/// Azul Zulu Metadata v1 models.
pub mod azul;
/// Mojang official Java runtime manifest models.
pub mod mojang;

pub use adoptium::{
    AdoptiumAssetQuery, AdoptiumAvailableReleases, AdoptiumBinary, AdoptiumBinaryAsset,
    AdoptiumImageType, AdoptiumPackage, AdoptiumRelease, AdoptiumReleaseType, AdoptiumVersionData,
};
pub use azul::{AzulPackage, AzulPackageDetail, AzulPackageQuery};
pub use mojang::{
    MojangAvailability, MojangJavaRuntimes, MojangManifestRef, MojangPlatform,
    MojangRuntimeArtifact, MojangRuntimeDownloads, MojangRuntimeEntry, MojangRuntimeFile,
    MojangRuntimeFileManifest, MojangRuntimeVersion,
};
