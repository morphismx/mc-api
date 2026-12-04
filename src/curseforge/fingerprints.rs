use serde::Serialize;

use super::CurseForgeClient;
use super::models::{
    FingerprintFuzzyMatchResult, FingerprintMatchesResult, FuzzyFingerprintRequest,
};
use crate::error::Result;

#[derive(Serialize)]
struct FingerprintsBody<'a> {
    fingerprints: &'a [u32],
}

impl CurseForgeClient {
    /// Matches file fingerprints globally via `POST /v1/fingerprints`.
    pub async fn match_fingerprints(
        &self,
        fingerprints: &[u32],
    ) -> Result<FingerprintMatchesResult> {
        self.post_data("/v1/fingerprints", &FingerprintsBody { fingerprints })
            .await
    }

    /// Matches file fingerprints scoped to `game_id` via `POST /v1/fingerprints/{gameId}`.
    pub async fn match_fingerprints_for_game(
        &self,
        game_id: u32,
        fingerprints: &[u32],
    ) -> Result<FingerprintMatchesResult> {
        self.post_data(
            &format!("/v1/fingerprints/{game_id}"),
            &FingerprintsBody { fingerprints },
        )
        .await
    }

    /// Matches folder fingerprints fuzzily via `POST /v1/fingerprints/fuzzy`.
    pub async fn match_fingerprints_fuzzy(
        &self,
        req: &FuzzyFingerprintRequest,
    ) -> Result<FingerprintFuzzyMatchResult> {
        self.post_data("/v1/fingerprints/fuzzy", req).await
    }

    /// Matches folder fingerprints fuzzily scoped to `game_id` via
    /// `POST /v1/fingerprints/fuzzy/{gameId}`.
    pub async fn match_fingerprints_fuzzy_for_game(
        &self,
        game_id: u32,
        req: &FuzzyFingerprintRequest,
    ) -> Result<FingerprintFuzzyMatchResult> {
        self.post_data(&format!("/v1/fingerprints/fuzzy/{game_id}"), req)
            .await
    }
}
