use serde::de::DeserializeOwned;

use super::models::{
    AdoptiumAssetQuery, AdoptiumAvailableReleases, AdoptiumBinaryAsset, AdoptiumRelease,
    AdoptiumReleaseType, AzulPackage, AzulPackageDetail, AzulPackageQuery, MojangJavaRuntimes,
    MojangRuntimeEntry, MojangRuntimeFileManifest,
};
use super::{DEFAULT_ADOPTIUM_BASE_URL, DEFAULT_AZUL_BASE_URL, JavaClient};
use crate::error::{Error, Result};
use crate::util::encode_path_segment;

impl JavaClient {
    // ---- Mojang Java Runtimes ----

    /// Fetches Mojang's Java runtime index (`all.json`), rewritten through any active mirror
    /// (e.g., `Mirror::Bmclapi`).
    pub async fn mojang_runtimes(&self) -> Result<MojangJavaRuntimes> {
        let url = self.mojang_all_json_url();
        self.http.get_json(&url).await
    }

    /// Fetches the file manifest for a [`MojangRuntimeEntry`] (rewritten via mirror).
    pub async fn mojang_runtime_manifest(
        &self,
        entry: &MojangRuntimeEntry,
    ) -> Result<MojangRuntimeFileManifest> {
        self.mojang_runtime_manifest_from_url(entry.manifest.url.as_str())
            .await
    }

    /// Fetches a Mojang Java runtime file manifest from an explicit URL.
    pub async fn mojang_runtime_manifest_from_url(
        &self,
        url: &str,
    ) -> Result<MojangRuntimeFileManifest> {
        self.http.get_json(url).await
    }

    // ---- Eclipse Adoptium v3 ----

    /// Lists available Java feature and LTS releases via `GET /v3/info/available_releases`.
    pub async fn adoptium_available_releases(&self) -> Result<AdoptiumAvailableReleases> {
        let url = self.url(DEFAULT_ADOPTIUM_BASE_URL, "/v3/info/available_releases");
        self.http.get_json(&url).await
    }

    /// Fetches latest HotSpot binary assets for `feature_version` via
    /// `GET /v3/assets/latest/{feature_version}/hotspot`.
    ///
    /// Returns an empty vector if Adoptium responds with HTTP `404` (no matching assets).
    pub async fn adoptium_latest_assets(
        &self,
        feature_version: u32,
        query: Option<&AdoptiumAssetQuery>,
    ) -> Result<Vec<AdoptiumBinaryAsset>> {
        let url = self.url(
            DEFAULT_ADOPTIUM_BASE_URL,
            &format!("/v3/assets/latest/{feature_version}/hotspot"),
        );
        self.get_adoptium_list(&url, query).await
    }

    /// Lists releases for `feature_version` and `release_type` via
    /// `GET /v3/assets/feature_releases/{feature_version}/{release_type}`.
    ///
    /// Returns an empty vector if Adoptium responds with HTTP `404` (no matching releases or past last page).
    pub async fn adoptium_feature_releases(
        &self,
        feature_version: u32,
        release_type: AdoptiumReleaseType,
        query: Option<&AdoptiumAssetQuery>,
    ) -> Result<Vec<AdoptiumRelease>> {
        let url = self.url(
            DEFAULT_ADOPTIUM_BASE_URL,
            &format!(
                "/v3/assets/feature_releases/{feature_version}/{}",
                release_type.as_str()
            ),
        );
        self.get_adoptium_list(&url, query).await
    }

    async fn get_adoptium_list<T: DeserializeOwned>(
        &self,
        url: &str,
        query: Option<&AdoptiumAssetQuery>,
    ) -> Result<Vec<T>> {
        let res = match query {
            Some(q) => self.http.get_json_query(url, q).await,
            None => self.http.get_json(url).await,
        };
        match res {
            Ok(list) => Ok(list),
            Err(Error::ApiStatus(ref err)) if err.status == 404 => Ok(Vec::new()),
            Err(err) => Err(err),
        }
    }

    // ---- Azul Zulu Metadata v1 ----

    /// Lists Azul Zulu packages matching `query` via `GET /zulu/packages/`.
    pub async fn azul_packages(&self, query: &AzulPackageQuery) -> Result<Vec<AzulPackage>> {
        let url = self.url(DEFAULT_AZUL_BASE_URL, "/zulu/packages/");
        self.http.get_json_query(&url, query).await
    }

    /// Fetches detailed metadata for a single Azul Zulu package via
    /// `GET /zulu/packages/{package_uuid}`.
    pub async fn azul_package_detail(&self, package_uuid: &str) -> Result<AzulPackageDetail> {
        let encoded = encode_path_segment(package_uuid)?;
        let url = self.url(DEFAULT_AZUL_BASE_URL, &format!("/zulu/packages/{encoded}"));
        self.http.get_json(&url).await
    }
}
