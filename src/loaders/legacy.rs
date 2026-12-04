use super::models::{BmclapiLiteLoaderEntry, LiteLoaderManifest, OptiFineVersionEntry};
use super::{DEFAULT_BMCLAPI_URL, DEFAULT_LITELOADER_URL, LoadersClient};
use crate::error::Result;
use crate::util::encode_path_segment;

impl LoadersClient {
    /// Fetches the official LiteLoader `versions.json` manifest (rewritten via `Mirror::Bmclapi`).
    pub async fn liteloader_manifest(&self) -> Result<LiteLoaderManifest> {
        let url = self.url(DEFAULT_LITELOADER_URL, "/versions/versions.json");
        self.http.get_json(&url).await
    }

    /// Lists LiteLoader builds for `mc_version` from BMCLAPI `/liteloader/list`.
    pub async fn liteloader_bmclapi_for_mc(
        &self,
        mc_version: &str,
    ) -> Result<Vec<BmclapiLiteLoaderEntry>> {
        let url = self.url(DEFAULT_BMCLAPI_URL, "/liteloader/list");
        self.http
            .get_json_query(&url, &[("mcversion", mc_version)])
            .await
    }

    /// Lists OptiFine versions for `mc_version` via BMCLAPI `/optifine/{mcversion}`.
    pub async fn optifine_versions(&self, mc_version: &str) -> Result<Vec<OptiFineVersionEntry>> {
        let mc = encode_path_segment(mc_version)?;
        let url = self.url(DEFAULT_BMCLAPI_URL, &format!("/optifine/{mc}"));
        self.http.get_json(&url).await
    }

    /// Lists all OptiFine versions indexed by BMCLAPI `/optifine/versionlist`.
    pub async fn optifine_all_versions(&self) -> Result<Vec<OptiFineVersionEntry>> {
        let url = self.url(DEFAULT_BMCLAPI_URL, "/optifine/versionlist");
        self.http.get_json(&url).await
    }
}
