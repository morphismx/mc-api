use serde::{Deserialize, Serialize};
use url::Url;

/// Fluent query builder for Azul Zulu `GET /zulu/packages/`.
#[non_exhaustive]
#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
pub struct AzulPackageQuery {
    pub java_version: Option<String>,
    pub os: Option<String>,
    pub arch: Option<String>,
    pub hw_bitness: Option<String>,
    pub archive_type: Option<String>,
    pub java_package_type: Option<String>,
    pub javafx_bundled: Option<bool>,
    pub latest: Option<bool>,
    pub release_status: Option<String>,
    pub availability_types: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

impl AzulPackageQuery {
    /// Creates an empty [`AzulPackageQuery`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Filters by Java major/version string (e.g. `"21"` or `"17"`).
    #[must_use]
    pub fn java_version(mut self, version: impl Into<String>) -> Self {
        self.java_version = Some(version.into());
        self
    }

    /// Filters by OS (e.g. `"windows"`, `"linux"`, `"macos"`).
    #[must_use]
    pub fn os(mut self, os: impl Into<String>) -> Self {
        self.os = Some(os.into());
        self
    }

    /// Filters by CPU architecture (e.g. `"x86"`, `"arm"`).
    #[must_use]
    pub fn arch(mut self, arch: impl Into<String>) -> Self {
        self.arch = Some(arch.into());
        self
    }

    /// Filters by hardware bitness (`"64"`, `"32"`).
    #[must_use]
    pub fn hw_bitness(mut self, bitness: impl Into<String>) -> Self {
        self.hw_bitness = Some(bitness.into());
        self
    }

    /// Filters by archive format (`"zip"`, `"tar.gz"`, `"msi"`).
    #[must_use]
    pub fn archive_type(mut self, archive_type: impl Into<String>) -> Self {
        self.archive_type = Some(archive_type.into());
        self
    }

    /// Filters by package type (`"jdk"`, `"jre"`).
    #[must_use]
    pub fn java_package_type(mut self, package_type: impl Into<String>) -> Self {
        self.java_package_type = Some(package_type.into());
        self
    }

    /// Filters by whether OpenJFX is bundled in the package.
    #[must_use]
    pub fn javafx_bundled(mut self, bundled: bool) -> Self {
        self.javafx_bundled = Some(bundled);
        self
    }

    /// Requests only the latest matching package per variant.
    #[must_use]
    pub fn latest(mut self, latest: bool) -> Self {
        self.latest = Some(latest);
        self
    }

    /// Filters by release status (e.g. `"ga"`, `"ea"`).
    #[must_use]
    pub fn release_status(mut self, status: impl Into<String>) -> Self {
        self.release_status = Some(status.into());
        self
    }

    /// Filters by availability types (e.g. `"CA"` for Community Availability).
    #[must_use]
    pub fn availability_types(mut self, availability: impl Into<String>) -> Self {
        self.availability_types = Some(availability.into());
        self
    }

    /// Sets the page number (1-indexed).
    #[must_use]
    pub fn page(mut self, page: u32) -> Self {
        self.page = Some(page);
        self
    }

    /// Sets the maximum number of results per page.
    #[must_use]
    pub fn page_size(mut self, page_size: u32) -> Self {
        self.page_size = Some(page_size);
        self
    }
}

/// Summary package entry returned by `GET /zulu/packages/`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct AzulPackage {
    pub package_uuid: String,
    pub name: String,
    #[serde(default)]
    pub java_version: Vec<u32>,
    #[serde(default)]
    pub openjdk_build_number: Option<u32>,
    pub download_url: Url,
    #[serde(default)]
    pub latest: Option<bool>,
}

/// Detailed package metadata returned by `GET /zulu/packages/{package_uuid}`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct AzulPackageDetail {
    pub package_uuid: String,
    pub name: String,
    #[serde(default)]
    pub java_version: Vec<u32>,
    #[serde(default)]
    pub openjdk_build_number: Option<u32>,
    pub download_url: Url,
    #[serde(default)]
    pub sha256_hash: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
    #[serde(default)]
    pub os: Option<String>,
    #[serde(default)]
    pub arch: Option<String>,
    #[serde(default)]
    pub hw_bitness: Option<u32>,
    #[serde(default)]
    pub java_package_type: Option<String>,
}
