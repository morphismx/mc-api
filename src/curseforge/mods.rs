use serde::Serialize;

use super::CurseForgeClient;
use super::models::{
    FeaturedModsRequest, FeaturedModsResponse, Mod, ModSearchQuery, PaginatedData,
};
use crate::error::Result;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ModIdsBody<'a> {
    mod_ids: &'a [u32],
    #[serde(skip_serializing_if = "Option::is_none")]
    filter_pc_only: Option<bool>,
}

#[derive(Serialize)]
struct DescriptionQuery {
    raw: Option<bool>,
    stripped: Option<bool>,
    markup: Option<bool>,
}

impl CurseForgeClient {
    /// Searches mods using `GET /v1/mods/search`.
    pub async fn search_mods(&self, query: &ModSearchQuery) -> Result<PaginatedData<Mod>> {
        self.get_paginated("/v1/mods/search", query).await
    }

    /// Fetches a single mod via `GET /v1/mods/{modId}`.
    pub async fn get_mod(&self, mod_id: u32) -> Result<Mod> {
        self.get_data(&format!("/v1/mods/{mod_id}")).await
    }

    /// Batch-fetches mods by IDs via `POST /v1/mods`.
    pub async fn get_mods(
        &self,
        mod_ids: &[u32],
        filter_pc_only: Option<bool>,
    ) -> Result<Vec<Mod>> {
        self.post_data(
            "/v1/mods",
            &ModIdsBody {
                mod_ids,
                filter_pc_only,
            },
        )
        .await
    }

    /// Batch-fetches arbitrarily many mods by splitting `mod_ids` into chunks of `chunk_size`.
    pub async fn get_mods_chunked(
        &self,
        mod_ids: &[u32],
        filter_pc_only: Option<bool>,
        chunk_size: usize,
    ) -> Result<Vec<Mod>> {
        if mod_ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut all = Vec::with_capacity(mod_ids.len());
        for chunk in mod_ids.chunks(chunk_size.max(1)) {
            all.extend(self.get_mods(chunk, filter_pc_only).await?);
        }
        Ok(all)
    }

    /// Fetches featured, popular, and recently updated mods via `POST /v1/mods/featured`.
    pub async fn get_featured_mods(
        &self,
        req: &FeaturedModsRequest,
    ) -> Result<FeaturedModsResponse> {
        self.post_data("/v1/mods/featured", req).await
    }

    /// Fetches a mod's full HTML description via `GET /v1/mods/{modId}/description`.
    pub async fn get_mod_description(
        &self,
        mod_id: u32,
        raw: Option<bool>,
        stripped: Option<bool>,
        markup: Option<bool>,
    ) -> Result<String> {
        self.get_data_query(
            &format!("/v1/mods/{mod_id}/description"),
            &DescriptionQuery {
                raw,
                stripped,
                markup,
            },
        )
        .await
    }
}
