//! Data models for Fabric, Quilt, Forge, NeoForge, LiteLoader, and Maven metadata.

/// Shared launch profile and library models for Fabric and Quilt.
pub mod common;
/// Fabric Meta v2 response models.
pub mod fabric;
/// Forge promotions and Maven version parsing models.
pub mod forge;
/// LiteLoader `versions.json` manifest models.
pub mod liteloader;
/// Maven `maven-metadata.xml` and artifact coordinate models.
pub mod maven;
/// NeoForge version parsing and stability selection helpers.
pub mod neoforge;
/// Quilt Meta v3 response models.
pub mod quilt;

pub use common::{LoaderLaunchProfile, LoaderLibrary, LoaderMainClass};
pub use fabric::{
    FabricAllVersions, FabricGameVersion, FabricInstallerVersion, FabricIntermediaryVersion,
    FabricLoaderEntry, FabricLoaderVersion, FabricYarnVersion,
};
pub use forge::{ForgeArtifactVersion, ForgePromotions};
pub use liteloader::{LiteLoaderArtifact, LiteLoaderManifest, LiteLoaderMcVersions};
pub use maven::{MavenMetadata, MavenVersionList, MavenVersioning};
pub use neoforge::NeoForgeVersion;
pub use quilt::{
    QuiltAllVersions, QuiltGameVersion, QuiltHashedVersion, QuiltInstallerVersion,
    QuiltLoaderEntry, QuiltLoaderVersion,
};
