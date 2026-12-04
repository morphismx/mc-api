pub mod adoptium;
pub mod azul;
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
