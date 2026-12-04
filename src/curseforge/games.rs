use serde::Serialize;

use super::CurseForgeClient;
use super::models::{
    Category, Game, GameVersionType, GameVersionsByType, GameVersionsByTypeV2, PaginatedData,
};
use crate::error::Result;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GamesQuery {
    index: Option<u32>,
    page_size: Option<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CategoriesQuery {
    game_id: u32,
    class_id: Option<u32>,
    classes_only: Option<bool>,
}

impl CurseForgeClient {
    /// Lists games known to CurseForge via `GET /v1/games`.
    pub async fn get_games(
        &self,
        index: Option<u32>,
        page_size: Option<u32>,
    ) -> Result<PaginatedData<Game>> {
        self.get_paginated("/v1/games", &GamesQuery { index, page_size })
            .await
    }

    /// Lists categories for a game (and optional class or classes-only filter) via `GET /v1/categories`.
    pub async fn get_categories(
        &self,
        game_id: u32,
        class_id: Option<u32>,
        classes_only: Option<bool>,
    ) -> Result<Vec<Category>> {
        self.get_data_query(
            "/v1/categories",
            &CategoriesQuery {
                game_id,
                class_id,
                classes_only,
            },
        )
        .await
    }

    /// Fetches a single game via `GET /v1/games/{gameId}`.
    pub async fn get_game(&self, game_id: u32) -> Result<Game> {
        self.get_data(&format!("/v1/games/{game_id}")).await
    }

    /// Lists versions grouped by type via `GET /v1/games/{gameId}/versions`.
    pub async fn get_game_versions(&self, game_id: u32) -> Result<Vec<GameVersionsByType>> {
        self.get_data(&format!("/v1/games/{game_id}/versions"))
            .await
    }

    /// Lists detailed versions grouped by type via `GET /v2/games/{gameId}/versions`.
    pub async fn get_game_versions_v2(&self, game_id: u32) -> Result<Vec<GameVersionsByTypeV2>> {
        self.get_data(&format!("/v2/games/{game_id}/versions"))
            .await
    }

    /// Lists version types for `game_id` via `GET /v1/games/{gameId}/version-types`.
    pub async fn get_game_version_types(&self, game_id: u32) -> Result<Vec<GameVersionType>> {
        self.get_data(&format!("/v1/games/{game_id}/version-types"))
            .await
    }
}
