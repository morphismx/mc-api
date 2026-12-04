use super::models::{
    LoaderLaunchProfile, QuiltAllVersions, QuiltGameVersion, QuiltHashedVersion,
    QuiltInstallerVersion, QuiltLoaderEntry, QuiltLoaderVersion,
};
use super::{DEFAULT_QUILT_META_URL, LoadersClient};
use crate::error::Result;
use crate::util::encode_path_segment;

impl LoadersClient {
    /// Fetches all Quilt Meta version lists via `GET /v3/versions`.
    pub async fn quilt_versions(&self) -> Result<QuiltAllVersions> {
        let url = self.url(DEFAULT_QUILT_META_URL, "/v3/versions");
        self.http.get_json(&url).await
    }

    /// Lists Minecraft versions supported by Quilt via `GET /v3/versions/game`.
    pub async fn quilt_game_versions(&self) -> Result<Vec<QuiltGameVersion>> {
        let url = self.url(DEFAULT_QUILT_META_URL, "/v3/versions/game");
        self.http.get_json(&url).await
    }

    /// Lists Quilt Loader versions via `GET /v3/versions/loader`.
    pub async fn quilt_loader_versions(&self) -> Result<Vec<QuiltLoaderVersion>> {
        let url = self.url(DEFAULT_QUILT_META_URL, "/v3/versions/loader");
        self.http.get_json(&url).await
    }

    /// Lists compatible Quilt Loaders for `game_version` via
    /// `GET /v3/versions/loader/{game_version}` (<https://meta.quiltmc.org/>).
    pub async fn quilt_loaders_for_game(
        &self,
        game_version: &str,
    ) -> Result<Vec<QuiltLoaderEntry>> {
        let gv = encode_path_segment(game_version)?;
        let url = self.url(DEFAULT_QUILT_META_URL, &format!("/v3/versions/loader/{gv}"));
        self.http.get_json(&url).await
    }

    /// Fetches a specific Quilt Loader entry via
    /// `GET /v3/versions/loader/{game_version}/{loader_version}`.
    pub async fn quilt_loader_entry(
        &self,
        game_version: &str,
        loader_version: &str,
    ) -> Result<QuiltLoaderEntry> {
        self.get_meta_loader_path(
            DEFAULT_QUILT_META_URL,
            "v3",
            game_version,
            loader_version,
            "",
        )
        .await
    }

    /// Lists Quilt Installer versions via `GET /v3/versions/installer`.
    pub async fn quilt_installer_versions(&self) -> Result<Vec<QuiltInstallerVersion>> {
        let url = self.url(DEFAULT_QUILT_META_URL, "/v3/versions/installer");
        self.http.get_json(&url).await
    }

    /// Lists Quilt Hashed Mojmap mappings via `GET /v3/versions/hashed` (optionally scoped).
    pub async fn quilt_hashed_versions(
        &self,
        game_version: Option<&str>,
    ) -> Result<Vec<QuiltHashedVersion>> {
        self.get_meta_opt_segment(DEFAULT_QUILT_META_URL, "/v3/versions/hashed", game_version)
            .await
    }

    /// Fetches a Quilt client launch profile JSON via
    /// `GET /v3/versions/loader/{game_version}/{loader_version}/profile/json`.
    pub async fn quilt_client_profile_json(
        &self,
        game_version: &str,
        loader_version: &str,
    ) -> Result<LoaderLaunchProfile> {
        self.get_meta_loader_path(
            DEFAULT_QUILT_META_URL,
            "v3",
            game_version,
            loader_version,
            "/profile/json",
        )
        .await
    }

    /// Fetches a Quilt server launch profile JSON via
    /// `GET /v3/versions/loader/{game_version}/{loader_version}/server/json`.
    pub async fn quilt_server_profile_json(
        &self,
        game_version: &str,
        loader_version: &str,
    ) -> Result<LoaderLaunchProfile> {
        self.get_meta_loader_path(
            DEFAULT_QUILT_META_URL,
            "v3",
            game_version,
            loader_version,
            "/server/json",
        )
        .await
    }
}
