use url::Url;

use super::models::{
    BmclapiNeoForgeEntry, MavenMetadata, NeoForgeVersion, build_maven_artifact_url,
};
use super::{DEFAULT_BMCLAPI_URL, DEFAULT_NEOFORGE_MAVEN_URL, LoadersClient};
use crate::error::Result;
use crate::util::encode_path_segment;

/// Builds the canonical NeoForge installer JAR URL on NeoForged Maven, automatically
/// selecting `net.neoforged:forge` for legacy 1.20.1 versions (`1.20.1-*` / `47.1.*`)
/// and `net.neoforged:neoforge` for modern versions.
///
/// Apply [`crate::Mirror::rewrite_url`] / [`crate::Mirror::candidate_urls`] or pass directly
/// to [`crate::HttpCore::get_stream`] for mirror routing and fallback.
pub fn neoforge_installer_url(neoforge_version: &str) -> Result<Url> {
    let artifact =
        if neoforge_version.starts_with("1.20.1-") || neoforge_version.starts_with("47.1.") {
            "forge"
        } else {
            "neoforge"
        };
    build_maven_artifact_url(
        DEFAULT_NEOFORGE_MAVEN_URL,
        "net.neoforged",
        artifact,
        neoforge_version,
        Some("installer"),
        "jar",
    )
}

impl LoadersClient {
    /// Fetches and parses NeoForge's modern `maven-metadata.xml`
    /// (`net/neoforged/neoforge/maven-metadata.xml`).
    pub async fn neoforge_maven_metadata(&self) -> Result<MavenMetadata> {
        let url = self.url(
            DEFAULT_NEOFORGE_MAVEN_URL,
            "/net/neoforged/neoforge/maven-metadata.xml",
        );
        self.get_maven_metadata(&url).await
    }

    /// Fetches and parses NeoForge's legacy 1.20.1 `maven-metadata.xml`
    /// (`net/neoforged/forge/maven-metadata.xml`).
    pub async fn neoforge_legacy_1_20_1_metadata(&self) -> Result<MavenMetadata> {
        let url = self.url(
            DEFAULT_NEOFORGE_MAVEN_URL,
            "/net/neoforged/forge/maven-metadata.xml",
        );
        self.get_maven_metadata(&url).await
    }

    /// Lists NeoForge versions matching `mc_version` (using `neoforge` for 1.20.2+ and `forge` for 1.20.1).
    pub async fn neoforge_versions_for_mc(&self, mc_version: &str) -> Result<Vec<NeoForgeVersion>> {
        let meta = if mc_version == "1.20.1" {
            self.neoforge_legacy_1_20_1_metadata().await?
        } else {
            self.neoforge_maven_metadata().await?
        };

        Ok(meta
            .versions()
            .iter()
            .map(NeoForgeVersion::new)
            .filter(|v| v.matches_mc_version(mc_version))
            .collect())
    }

    /// Lists NeoForge builds for `mc_version` from BMCLAPI `/neoforge/list/{mcversion}`.
    pub async fn neoforge_bmclapi_list(
        &self,
        mc_version: &str,
    ) -> Result<Vec<BmclapiNeoForgeEntry>> {
        let mc = encode_path_segment(mc_version)?;
        let url = self.url(DEFAULT_BMCLAPI_URL, &format!("/neoforge/list/{mc}"));
        self.http.get_json(&url).await
    }
}
