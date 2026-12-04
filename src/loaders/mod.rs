//! Mod loader metadata API clients (Fabric, Quilt, Forge, NeoForge, and LiteLoader).

mod fabric;
mod forge;
mod liteloader;
/// Data models for Fabric, Quilt, Forge, NeoForge, LiteLoader, and Maven metadata.
pub mod models;
mod neoforge;
mod quilt;

pub use fabric::fabric_server_jar_url;
pub use forge::{forge_installer_url, forge_installer_url_with_branch};
pub use models::maven::maven_artifact_url;
pub use neoforge::neoforge_installer_url;

use serde::de::DeserializeOwned;

use self::models::MavenMetadata;
use crate::error::{Error, Result};
use crate::http::HttpClient;
use crate::util::{encode_path_segment, trim_trailing_slash};

/// Default Fabric Meta API base URL.
pub const DEFAULT_FABRIC_META_URL: &str = "https://meta.fabricmc.net";
/// Default Quilt Meta API base URL.
pub const DEFAULT_QUILT_META_URL: &str = "https://meta.quiltmc.org";
/// Default Minecraft Forge Maven repository base URL.
pub const DEFAULT_FORGE_MAVEN_URL: &str = "https://maven.minecraftforge.net";
/// Default Minecraft Forge files / promotions base URL.
pub const DEFAULT_FORGE_FILES_URL: &str = "https://files.minecraftforge.net";
/// Default NeoForge Maven repository base URL.
pub const DEFAULT_NEOFORGE_MAVEN_URL: &str = "https://maven.neoforged.net/releases";
/// Default LiteLoader metadata repository base URL.
pub const DEFAULT_LITELOADER_URL: &str = "https://dl.liteloader.com";

/// Async client for Minecraft mod loader metadata APIs (Fabric, Quilt, Forge, NeoForge,
/// and LiteLoader).
#[derive(Clone, Debug)]
pub struct LoadersClient {
    pub(crate) http: HttpClient,
    base_url: Option<String>,
}

impl LoadersClient {
    /// Creates a new [`LoadersClient`] with default [`HttpClient`] settings.
    pub fn new() -> Result<Self> {
        Ok(Self::from_http(HttpClient::new()?))
    }

    /// Creates a new [`LoadersClient`] sharing an existing [`HttpClient`].
    #[must_use]
    pub const fn from_http(http: HttpClient) -> Self {
        Self {
            http,
            base_url: None,
        }
    }

    /// Points all loader API roots to a custom base URL (primarily for mock tests or proxies).
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(trim_trailing_slash(base_url));
        self
    }

    /// Returns a reference to the underlying shared [`HttpClient`].
    #[must_use]
    pub fn http(&self) -> &HttpClient {
        &self.http
    }

    pub(crate) fn host<'a>(&'a self, official: &'a str) -> &'a str {
        self.base_url.as_deref().unwrap_or(official)
    }

    pub(crate) fn url(&self, official_base: &str, path: &str) -> String {
        format!("{}{path}", self.host(official_base))
    }

    pub(crate) async fn get_maven_metadata(&self, url: &str) -> Result<MavenMetadata> {
        self.http
            .get_text_parsed(url, |xml| quick_xml::de::from_str(xml).map_err(Error::xml))
            .await
    }

    pub(crate) async fn get_meta_opt_segment<T: DeserializeOwned>(
        &self,
        official_base: &str,
        prefix: &str,
        segment: Option<&str>,
    ) -> Result<T> {
        let base = self.host(official_base);
        let url = match segment {
            Some(seg) => format!("{base}{prefix}/{}", encode_path_segment(seg)?),
            None => format!("{base}{prefix}"),
        };
        self.http.get_json(&url).await
    }

    pub(crate) async fn get_meta_loader_path<T: DeserializeOwned>(
        &self,
        official_base: &str,
        api_ver: &str,
        game_version: &str,
        loader_version: &str,
        suffix: &str,
    ) -> Result<T> {
        let base = self.host(official_base);
        let gv = encode_path_segment(game_version)?;
        let lv = encode_path_segment(loader_version)?;
        let url = format!("{base}/{api_ver}/versions/loader/{gv}/{lv}{suffix}");
        self.http.get_json(&url).await
    }
}
