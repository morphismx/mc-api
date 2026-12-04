//! Client and metadata models for `authlib-injector` builds.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use url::Url;

use crate::error::Result;
use crate::http::HttpClient;
use crate::util::trim_trailing_slash;

/// Default `authlib-injector` download API base URL.
pub const DEFAULT_BASE_URL: &str = "https://authlib-injector.yushi.moe";

/// Client for the `authlib-injector` download & metadata API (`https://authlib-injector.yushi.moe`).
#[derive(Clone, Debug)]
pub struct AuthlibInjectorClient {
    http: HttpClient,
    base_url: Option<String>,
}

impl AuthlibInjectorClient {
    /// Creates a new [`AuthlibInjectorClient`] with default [`HttpClient`] settings.
    pub fn new() -> Result<Self> {
        Ok(Self::from_http(HttpClient::new()?))
    }

    /// Creates a new [`AuthlibInjectorClient`] sharing an existing [`HttpClient`].
    #[must_use]
    pub const fn from_http(http: HttpClient) -> Self {
        Self {
            http,
            base_url: None,
        }
    }

    /// Overrides the API base URL (for mock servers or custom mirrors).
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

    fn endpoint(&self, path: &str) -> String {
        let base = self.base_url.as_deref().unwrap_or(DEFAULT_BASE_URL);
        format!("{base}{path}")
    }

    /// Fetches the latest `authlib-injector` build metadata from `GET /artifact/latest.json`.
    pub async fn latest(&self) -> Result<ArtifactBuild> {
        let url = self.endpoint("/artifact/latest.json");
        self.http.get_json(&url).await
    }

    /// Fetches the list of available artifacts from `GET /artifacts.json`.
    pub async fn artifacts(&self) -> Result<ArtifactList> {
        let url = self.endpoint("/artifacts.json");
        self.http.get_json(&url).await
    }

    /// Fetches metadata for a specific build number from `GET /artifact/{build_number}.json`.
    pub async fn artifact(&self, build_number: u32) -> Result<ArtifactBuild> {
        let url = self.endpoint(&format!("/artifact/{build_number}.json"));
        self.http.get_json(&url).await
    }
}

/// Detailed metadata for an `authlib-injector` build.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct ArtifactBuild {
    pub build_number: u32,
    pub version: String,
    #[serde(default)]
    pub release_time: Option<String>,
    pub download_url: Url,
    #[serde(default)]
    pub checksums: HashMap<String, String>,
}

/// Summary list returned by `GET /artifacts.json`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct ArtifactList {
    pub latest_build_number: u32,
    #[serde(default)]
    pub artifacts: Vec<ArtifactSummary>,
}

/// Summary entry in [`ArtifactList`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct ArtifactSummary {
    pub build_number: u32,
    pub version: String,
}
