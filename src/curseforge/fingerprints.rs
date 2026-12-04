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

    /// Matches arbitrarily many file fingerprints globally by splitting `fingerprints` into
    /// chunks of `chunk_size` via `POST /v1/fingerprints` and merging the results.
    pub async fn match_fingerprints_chunked(
        &self,
        fingerprints: &[u32],
        chunk_size: usize,
    ) -> Result<FingerprintMatchesResult> {
        self.match_fingerprints_path_chunked("/v1/fingerprints", fingerprints, chunk_size)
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

    /// Matches arbitrarily many file fingerprints scoped to `game_id` by splitting
    /// `fingerprints` into chunks of `chunk_size` via `POST /v1/fingerprints/{gameId}`
    /// and merging the results.
    pub async fn match_fingerprints_for_game_chunked(
        &self,
        game_id: u32,
        fingerprints: &[u32],
        chunk_size: usize,
    ) -> Result<FingerprintMatchesResult> {
        self.match_fingerprints_path_chunked(
            &format!("/v1/fingerprints/{game_id}"),
            fingerprints,
            chunk_size,
        )
        .await
    }

    async fn match_fingerprints_path_chunked(
        &self,
        path: &str,
        fingerprints: &[u32],
        chunk_size: usize,
    ) -> Result<FingerprintMatchesResult> {
        let mut chunks = fingerprints.chunks(chunk_size.max(1));
        let Some(first) = chunks.next() else {
            return Ok(empty_fingerprint_matches());
        };
        let mut acc: FingerprintMatchesResult = self
            .post_data(
                path,
                &FingerprintsBody {
                    fingerprints: first,
                },
            )
            .await?;
        for chunk in chunks {
            let part: FingerprintMatchesResult = self
                .post_data(
                    path,
                    &FingerprintsBody {
                        fingerprints: chunk,
                    },
                )
                .await?;
            merge_fingerprint_matches(&mut acc, part);
        }
        Ok(acc)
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

fn empty_fingerprint_matches() -> FingerprintMatchesResult {
    FingerprintMatchesResult {
        is_cache_built: true,
        exact_matches: Vec::new(),
        exact_fingerprints: Vec::new(),
        partial_matches: Vec::new(),
        partial_match_fingerprints: serde_json::Value::Object(serde_json::Map::new()),
        installed_fingerprints: Vec::new(),
        unmatched_fingerprints: Some(Vec::new()),
    }
}

fn merge_fingerprint_matches(acc: &mut FingerprintMatchesResult, part: FingerprintMatchesResult) {
    acc.is_cache_built &= part.is_cache_built;
    acc.exact_matches.extend(part.exact_matches);
    acc.exact_fingerprints.extend(part.exact_fingerprints);
    acc.partial_matches.extend(part.partial_matches);
    acc.installed_fingerprints
        .extend(part.installed_fingerprints);

    match (
        &mut acc.partial_match_fingerprints,
        part.partial_match_fingerprints,
    ) {
        (serde_json::Value::Object(acc_map), serde_json::Value::Object(part_map)) => {
            acc_map.extend(part_map);
        }
        (acc_val @ serde_json::Value::Null, part_val @ serde_json::Value::Object(_)) => {
            *acc_val = part_val;
        }
        _ => {}
    }

    if let Some(unmatched) = part.unmatched_fingerprints {
        acc.unmatched_fingerprints
            .get_or_insert_with(Vec::new)
            .extend(unmatched);
    }
}
