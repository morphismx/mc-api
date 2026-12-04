use serde::{Deserialize, Serialize};

use super::common::MINECRAFT_GAME_ID;
use super::files::File;

/// Exact fingerprint match results returned by `POST /v1/fingerprints`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FingerprintMatchesResult {
    pub is_cache_built: bool,
    #[serde(default)]
    pub exact_matches: Vec<FingerprintMatch>,
    #[serde(default)]
    pub exact_fingerprints: Vec<u32>,
    #[serde(default)]
    pub partial_matches: Vec<FingerprintMatch>,
    #[serde(default)]
    pub partial_match_fingerprints: serde_json::Value,
    #[serde(default)]
    pub installed_fingerprints: Vec<u32>,
    #[serde(default)]
    pub unmatched_fingerprints: Option<Vec<u32>>,
}

/// Matched mod file and associated latest files for a fingerprint.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FingerprintMatch {
    pub id: u32,
    pub file: File,
    #[serde(default)]
    pub latest_files: Vec<File>,
}

/// Folder fingerprint group used in `POST /v1/fingerprints/fuzzy`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FolderFingerprint {
    #[serde(rename = "foldername")]
    pub folder_name: String,
    pub fingerprints: Vec<u32>,
}

/// Request body for `POST /v1/fingerprints/fuzzy`.
#[non_exhaustive]
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FuzzyFingerprintRequest {
    pub game_id: u32,
    pub fingerprints: Vec<FolderFingerprint>,
}

impl FuzzyFingerprintRequest {
    /// Creates a fuzzy fingerprint request scoped to `game_id`.
    #[must_use]
    pub fn new(game_id: u32, fingerprints: Vec<FolderFingerprint>) -> Self {
        Self {
            game_id,
            fingerprints,
        }
    }

    /// Creates a fuzzy fingerprint request scoped to Minecraft (`432`).
    #[must_use]
    pub fn minecraft(fingerprints: Vec<FolderFingerprint>) -> Self {
        Self::new(MINECRAFT_GAME_ID, fingerprints)
    }
}

/// Result returned by `POST /v1/fingerprints/fuzzy`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FingerprintFuzzyMatchResult {
    #[serde(default)]
    pub fuzzy_matches: Vec<FingerprintFuzzyMatch>,
}

/// Single fuzzy match entry.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FingerprintFuzzyMatch {
    pub id: u32,
    pub file: File,
    #[serde(default)]
    pub latest_files: Vec<File>,
    #[serde(default)]
    pub fingerprints: Vec<u32>,
}
