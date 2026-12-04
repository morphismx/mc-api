use super::CurseForgeClient;
use super::models::{
    CategoriesQuery, Category, Game, GameVersionType, GameVersionsByType, GameVersionsByTypeV2,
    GamesQuery, PaginatedData,
};
use crate::error::Result;

impl CurseForgeClient {
    /// Lists games known to CurseForge via `GET /v1/games`.
    pub async fn games(&self, query: &GamesQuery) -> Result<PaginatedData<Game>> {
        self.get_paginated("/v1/games", query).await
    }

    /// Lists categories for a game (and optional class or classes-only filter) via `GET /v1/categories`.
    pub async fn categories(&self, query: &CategoriesQuery) -> Result<Vec<Category>> {
        self.get_data_query("/v1/categories", query).await
    }

    /// Fetches a single game via `GET /v1/games/{gameId}`.
    pub async fn game(&self, game_id: u32) -> Result<Game> {
        self.get_data(&format!("/v1/games/{game_id}")).await
    }

    /// Lists versions grouped by type via `GET /v1/games/{gameId}/versions`.
    pub async fn game_versions(&self, game_id: u32) -> Result<Vec<GameVersionsByType>> {
        self.get_data(&format!("/v1/games/{game_id}/versions"))
            .await
    }

    /// Lists detailed versions grouped by type via `GET /v2/games/{gameId}/versions`.
    pub async fn game_versions_v2(&self, game_id: u32) -> Result<Vec<GameVersionsByTypeV2>> {
        self.get_data(&format!("/v2/games/{game_id}/versions"))
            .await
    }

    /// Lists version types for `game_id` via `GET /v1/games/{gameId}/version-types`.
    pub async fn game_version_types(&self, game_id: u32) -> Result<Vec<GameVersionType>> {
        self.get_data(&format!("/v1/games/{game_id}/version-types"))
            .await
    }
}
