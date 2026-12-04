use super::models::{
    CategoryTag, DonationPlatformTag, ForgeUpdates, FullLicense, GameVersionTag, LicenseTag,
    LoaderTag, Statistics,
};
use super::{ModrinthClient, encode_id_or_slug};
use crate::error::Result;
use crate::util::encode_path_segment;

impl ModrinthClient {
    /// Lists category tags via `GET /v2/tag/category`.
    pub async fn list_categories(&self) -> Result<Vec<CategoryTag>> {
        self.get_json("/tag/category").await
    }

    /// Lists loader tags via `GET /v2/tag/loader`.
    pub async fn list_loaders(&self) -> Result<Vec<LoaderTag>> {
        self.get_json("/tag/loader").await
    }

    /// Lists game version tags via `GET /v2/tag/game_version`.
    pub async fn list_game_versions(&self) -> Result<Vec<GameVersionTag>> {
        self.get_json("/tag/game_version").await
    }

    /// Lists short license tags via `GET /v2/tag/license`.
    pub async fn list_licenses(&self) -> Result<Vec<LicenseTag>> {
        self.get_json("/tag/license").await
    }

    /// Fetches a full SPDX license text via `GET /v2/tag/license/{id}`.
    pub async fn get_license_text(&self, license_id: &str) -> Result<FullLicense> {
        let seg = encode_path_segment(license_id)?;
        self.get_json(&format!("/tag/license/{seg}")).await
    }

    /// Lists donation platform tags via `GET /v2/tag/donation_platform`.
    pub async fn list_donation_platforms(&self) -> Result<Vec<DonationPlatformTag>> {
        self.get_json("/tag/donation_platform").await
    }

    /// Lists valid report type strings via `GET /v2/tag/report_type`.
    pub async fn list_report_types(&self) -> Result<Vec<String>> {
        self.get_json("/tag/report_type").await
    }

    /// Lists valid project type strings via `GET /v2/tag/project_type`.
    pub async fn list_project_types(&self) -> Result<Vec<String>> {
        self.get_json("/tag/project_type").await
    }

    /// Lists valid client/server side support strings via `GET /v2/tag/side_type`.
    pub async fn list_side_types(&self) -> Result<Vec<String>> {
        self.get_json("/tag/side_type").await
    }

    /// Fetches global Modrinth statistics via `GET /v2/statistics`.
    pub async fn statistics(&self) -> Result<Statistics> {
        self.get_json("/statistics").await
    }

    /// Fetches Forge update checker JSON for a project via
    /// `GET /updates/{id|slug}/forge_updates.json`.
    pub async fn forge_updates(&self, id_or_slug: &str) -> Result<ForgeUpdates> {
        let seg = encode_id_or_slug(id_or_slug)?;
        let url = format!("{}/updates/{seg}/forge_updates.json", self.base_url());
        self.http().get_json(&url).await
    }
}
