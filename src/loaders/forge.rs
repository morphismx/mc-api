use url::Url;

use super::models::{
    BmclapiForgeEntry, ForgeArtifactVersion, ForgePromotions, MavenMetadata,
    build_maven_artifact_url,
};
use super::{DEFAULT_BMCLAPI_URL, DEFAULT_FORGE_FILES_URL, DEFAULT_FORGE_MAVEN_URL, LoadersClient};
use crate::error::Result;
use crate::util::encode_path_segment;

impl LoadersClient {
    /// Fetches and parses Forge's `maven-metadata.xml` via `quick-xml`.
    pub async fn forge_maven_metadata(&self) -> Result<MavenMetadata> {
        let url = self.url(
            DEFAULT_FORGE_MAVEN_URL,
            "/net/minecraftforge/forge/maven-metadata.xml",
        );
        self.get_maven_metadata(&url).await
    }

    /// Lists parsed Forge versions matching `mc_version` from Forge Maven metadata.
    pub async fn forge_versions_for_mc(
        &self,
        mc_version: &str,
    ) -> Result<Vec<ForgeArtifactVersion>> {
        let meta = self.forge_maven_metadata().await?;
        Ok(meta
            .versions()
            .iter()
            .filter_map(|v| ForgeArtifactVersion::parse(v))
            .filter(|parsed| parsed.mc_version == mc_version)
            .collect())
    }

    /// Fetches Forge `promotions_slim.json` (rewritten to `/forge/promos` when `Mirror::Bmclapi` is active).
    pub async fn forge_promotions(&self) -> Result<ForgePromotions> {
        let url = self.url(
            DEFAULT_FORGE_FILES_URL,
            "/net/minecraftforge/forge/promotions_slim.json",
        );
        self.http.get_json(&url).await
    }

    /// Builds the Forge installer JAR URL for `mc_version` and `forge_version`,
    /// routed through the active mirror.
    pub fn forge_installer_url(&self, mc_version: &str, forge_version: &str) -> Result<Url> {
        self.forge_installer_url_with_branch(mc_version, forge_version, None)
    }

    /// Builds the Forge installer JAR URL with an optional legacy Maven branch suffix
    /// (e.g. `1.7.10-10.13.4.1614-1.7.10`), routed through the active mirror.
    pub fn forge_installer_url_with_branch(
        &self,
        mc_version: &str,
        forge_version: &str,
        branch: Option<&str>,
    ) -> Result<Url> {
        let mc = encode_path_segment(mc_version)?;
        let forge = encode_path_segment(forge_version)?;
        let full_ver = match branch.filter(|b| !b.is_empty()) {
            Some(b) => format!("{mc}-{forge}-{}", encode_path_segment(b)?),
            None => format!("{mc}-{forge}"),
        };
        let official = build_maven_artifact_url(
            self.host(DEFAULT_FORGE_MAVEN_URL),
            "net.minecraftforge",
            "forge",
            &full_ver,
            Some("installer"),
            "jar",
        )?;
        Ok(Url::parse(&self.http.resolve_url(official.as_str()))?)
    }

    /// Builds the Forge installer JAR URL directly from a parsed [`ForgeArtifactVersion`],
    /// preserving any legacy branch suffix.
    pub fn forge_artifact_installer_url(&self, artifact: &ForgeArtifactVersion) -> Result<Url> {
        self.forge_installer_url_with_branch(
            &artifact.mc_version,
            &artifact.forge_version,
            artifact.branch.as_deref(),
        )
    }

    /// Lists Forge builds for `mc_version` from BMCLAPI `/forge/minecraft/{mcversion}`.
    pub async fn forge_bmclapi_list(&self, mc_version: &str) -> Result<Vec<BmclapiForgeEntry>> {
        let mc = encode_path_segment(mc_version)?;
        let url = self.url(DEFAULT_BMCLAPI_URL, &format!("/forge/minecraft/{mc}"));
        self.http.get_json(&url).await
    }

    /// Lists Minecraft versions supported by BMCLAPI Forge index via `/forge/minecraft`.
    pub async fn forge_bmclapi_supported_mc_versions(&self) -> Result<Vec<String>> {
        let url = self.url(DEFAULT_BMCLAPI_URL, "/forge/minecraft");
        self.http.get_json(&url).await
    }
}
