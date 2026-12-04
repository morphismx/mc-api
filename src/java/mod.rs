//! Java runtime manifest API clients covering Mojang Official Java Runtimes,
//! Adoptium / Eclipse Temurin v3, and Azul Zulu Metadata v1.
//!
//! Reference specs:
//! - Adoptium API v3: <https://api.adoptium.net/q/swagger-ui/>
//! - Azul Zulu Metadata v1: <https://api.azul.com/metadata/v1/docs/>

mod api;
/// Data models for Mojang Java Runtime, Adoptium Temurin, and Azul Zulu metadata.
pub mod models;

use crate::error::Result;
use crate::http::HttpClient;
use crate::util::trim_trailing_slash;

const DEFAULT_MOJANG_LAUNCHERMETA_URL: &str = "https://launchermeta.mojang.com";
const MOJANG_ALL_JSON_PATH: &str =
    "/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";
/// Default Mojang official Java runtimes `all.json` manifest URL.
pub const DEFAULT_MOJANG_ALL_JSON_URL: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";
/// Default Eclipse Adoptium API v3 base URL.
pub const DEFAULT_ADOPTIUM_BASE_URL: &str = "https://api.adoptium.net";
/// Default Azul Zulu Metadata API v1 base URL.
pub const DEFAULT_AZUL_BASE_URL: &str = "https://api.azul.com/metadata/v1";

/// Async client for Mojang Java Runtime, Adoptium Temurin, and Azul Zulu APIs.
#[derive(Clone, Debug)]
pub struct JavaClient {
    pub(crate) http: HttpClient,
    base_url: Option<String>,
}

impl JavaClient {
    /// Creates a new [`JavaClient`] with default [`HttpClient`] settings.
    pub fn new() -> Result<Self> {
        Ok(Self::from_http(HttpClient::new()?))
    }

    /// Creates a new [`JavaClient`] sharing an existing [`HttpClient`].
    #[must_use]
    pub const fn from_http(http: HttpClient) -> Self {
        Self {
            http,
            base_url: None,
        }
    }

    /// Points Mojang `all.json`, Adoptium, and Azul requests to a single custom base URL
    /// (primarily for mock testing or custom gateways).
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

    pub(crate) fn mojang_all_json_url(&self) -> String {
        self.url(DEFAULT_MOJANG_LAUNCHERMETA_URL, MOJANG_ALL_JSON_PATH)
    }

    pub(crate) fn url(&self, official_base: &str, path: &str) -> String {
        let base = self.base_url.as_deref().unwrap_or(official_base);
        format!("{base}{path}")
    }
}
