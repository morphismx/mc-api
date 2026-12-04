//! Mod loader metadata API clients (Fabric, Quilt, Forge, NeoForge, LiteLoader, OptiFine).

mod fabric;
mod forge;
mod legacy;
pub mod models;
mod neoforge;
mod quilt;

pub use fabric::fabric_server_jar_url;
pub use forge::{forge_installer_url, forge_installer_url_with_branch};
pub use neoforge::neoforge_installer_url;

use serde::de::DeserializeOwned;

use self::models::MavenMetadata;
use crate::error::{Error, Result};
use crate::http::HttpCore;
use crate::mirror::Mirror;
use crate::util::{encode_path_segment, trim_trailing_slash};

pub const DEFAULT_FABRIC_META_URL: &str = "https://meta.fabricmc.net";
pub const DEFAULT_QUILT_META_URL: &str = "https://meta.quiltmc.org";
pub const DEFAULT_FORGE_MAVEN_URL: &str = "https://maven.minecraftforge.net";
pub const DEFAULT_FORGE_FILES_URL: &str = "https://files.minecraftforge.net";
pub const DEFAULT_NEOFORGE_MAVEN_URL: &str = "https://maven.neoforged.net/releases";
pub const DEFAULT_LITELOADER_URL: &str = "https://dl.liteloader.com";
pub const DEFAULT_BMCLAPI_URL: &str = "https://bmclapi2.bangbang93.com";

/// Async client for Minecraft mod loader metadata APIs (Fabric, Quilt, Forge, NeoForge,
/// LiteLoader, and OptiFine).
#[derive(Clone, Debug)]
pub struct LoadersClient {
    pub(crate) http: HttpCore,
    base_url: Option<String>,
}

impl LoadersClient {
    /// Creates a [`LoadersClient`] targeting official endpoints.
    pub fn new() -> Result<Self> {
        Ok(Self::from_http(HttpCore::new()?))
    }

    /// Creates a [`LoadersClient`] sharing an existing [`HttpCore`].
    pub const fn from_http(http: HttpCore) -> Self {
        Self {
            http,
            base_url: None,
        }
    }

    /// Points all loader API roots to a custom base URL (primarily for mock tests or proxies).
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(trim_trailing_slash(base_url));
        self
    }

    /// Returns the underlying shared [`HttpCore`].
    pub fn http(&self) -> &HttpCore {
        &self.http
    }

    /// Returns the configured [`Mirror`].
    pub fn mirror(&self) -> &Mirror {
        self.http.mirror()
    }

    pub(crate) fn host<'a>(&'a self, official: &'a str) -> &'a str {
        self.base_url.as_deref().unwrap_or(official)
    }

    pub(crate) fn url(&self, official_base: &str, path: &str) -> String {
        format!("{}{path}", self.host(official_base))
    }

    pub(crate) async fn get_maven_metadata(&self, url: &str) -> Result<MavenMetadata> {
        self.http
            .get_text_parsed(url, |xml| {
                let meta: MavenMetadata = quick_xml::de::from_str(xml)?;
                if meta.group_id.is_empty()
                    && meta.artifact_id.is_empty()
                    && meta.versions().is_empty()
                    && meta.versioning.latest.is_none()
                    && meta.versioning.release.is_none()
                {
                    return Err(Error::Xml(quick_xml::DeError::Custom(
                        "empty maven-metadata.xml (possible HTML/non-metadata response)"
                            .to_string(),
                    )));
                }
                Ok(meta)
            })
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
