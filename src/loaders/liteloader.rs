use super::models::LiteLoaderManifest;
use super::{DEFAULT_LITELOADER_URL, LoadersClient};
use crate::error::Result;

impl LoadersClient {
    /// Fetches the official LiteLoader `versions.json` manifest (rewritten via `Mirror::Bmclapi`).
    pub async fn liteloader_manifest(&self) -> Result<LiteLoaderManifest> {
        let url = self.url(DEFAULT_LITELOADER_URL, "/versions/versions.json");
        self.http.get_json(&url).await
    }
}
