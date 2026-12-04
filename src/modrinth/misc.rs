use super::models::{ForgeUpdates, Statistics};
use super::{ModrinthClient, encode_id_or_slug};
use crate::error::Result;

impl ModrinthClient {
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
