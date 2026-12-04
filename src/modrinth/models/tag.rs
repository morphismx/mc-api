use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Category tag metadata returned by `GET /v2/tag/category`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct CategoryTag {
    pub icon: String,
    pub name: String,
    pub project_type: String,
    pub header: String,
}

/// Loader tag metadata returned by `GET /v2/tag/loader`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct LoaderTag {
    pub icon: String,
    pub name: String,
    #[serde(default)]
    pub supported_project_types: Vec<String>,
}

/// Game version tag returned by `GET /v2/tag/game_version`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct GameVersionTag {
    pub version: String,
    pub version_type: String,
    pub date: DateTime<Utc>,
    pub major: bool,
}

/// Short license tag returned by `GET /v2/tag/license`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct LicenseTag {
    pub short: String,
    pub name: String,
}

/// Detailed SPDX license text returned by `GET /v2/tag/license/{id}`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct FullLicense {
    pub title: String,
    pub body: String,
}

/// Donation platform tag returned by `GET /v2/tag/donation_platform`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct DonationPlatformTag {
    pub short: String,
    pub name: String,
}
