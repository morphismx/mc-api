//! Java runtime manifest API clients covering Mojang Official Java Runtimes,
//! Adoptium / Eclipse Temurin v3, and Azul Zulu Metadata v1.

mod api;
pub mod models;

use crate::error::Result;
use crate::http::HttpCore;
use crate::mirror::Mirror;
use crate::util::trim_trailing_slash;

pub const DEFAULT_MOJANG_ALL_JSON_URL: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";
pub const DEFAULT_ADOPTIUM_BASE_URL: &str = "https://api.adoptium.net";
pub const DEFAULT_AZUL_BASE_URL: &str = "https://api.azul.com/metadata/v1";

/// Async client for Mojang Java Runtime, Adoptium Temurin, and Azul Zulu APIs.
#[derive(Clone, Debug)]
pub struct JavaClient {
    pub(crate) http: HttpCore,
    base_url: Option<String>,
}

impl JavaClient {
    /// Creates a [`JavaClient`] using official endpoints.
    pub fn new() -> Result<Self> {
        Ok(Self::from_http(HttpCore::new()?))
    }

    /// Creates a [`JavaClient`] sharing an existing [`HttpCore`].
    pub const fn from_http(http: HttpCore) -> Self {
        Self {
            http,
            base_url: None,
        }
    }

    /// Points Mojang `all.json`, Adoptium, and Azul requests to a single custom base URL
    /// (primarily for mock testing or custom gateways).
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

    pub(crate) fn mojang_all_json_url(&self) -> String {
        match &self.base_url {
            Some(base) => format!("{base}/mojang/java/all.json"),
            None => DEFAULT_MOJANG_ALL_JSON_URL.to_string(),
        }
    }

    pub(crate) fn url(&self, official_base: &str, path: &str) -> String {
        let base = self.base_url.as_deref().unwrap_or(official_base);
        format!("{base}{path}")
    }
}
