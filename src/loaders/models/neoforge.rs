use serde::{Deserialize, Serialize};
use url::Url;

use crate::error::Result;

/// Parsed NeoForge artifact version with Minecraft version matching helper.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NeoForgeVersion {
    pub raw: String,
}

impl NeoForgeVersion {
    /// Wraps a raw NeoForge version string (such as `"21.1.72"` or `"20.4.237"`).
    pub fn new(raw: impl Into<String>) -> Self {
        Self { raw: raw.into() }
    }

    /// Returns `true` if this NeoForge version targets `mc_version`.
    ///
    /// Mapping rules (<https://neoforged.net/>):
    /// - `"1.20.1"` -> `"1.20.1-*"` or `"47.1.*"` (legacy artifact)
    /// - `"1.<minor>[.<patch>]"` -> `"<minor>.<patch|0>.*"` (e.g. `"1.21"` -> `"21.0.*"`, `"1.21.1"` -> `"21.1.*"`)
    /// - `"<year>.<drop>[.<hotfix>]"` (Minecraft 26.1+ year-based versions) -> `"<year>.<drop>.<hotfix|0>.*"`
    pub fn matches_mc_version(&self, mc_version: &str) -> bool {
        if mc_version == "1.20.1" {
            return self.raw.starts_with("1.20.1-") || self.raw.starts_with("47.1.");
        }
        if let Some(rest) = mc_version.strip_prefix("1.") {
            let mut segments = rest.split('.');
            let Some(minor) = segments
                .next()
                .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
            else {
                return false;
            };
            let patch = match segments.next() {
                Some(p) if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) => p,
                Some(_) => return false,
                None => "0",
            };
            if segments.next().is_some() {
                return false;
            }
            let prefix = format!("{minor}.{patch}.");
            return self.raw.starts_with(&prefix);
        }

        // Year-based Minecraft versioning (26.1+): `<year>.<drop>[.<hotfix>]`
        let mut segments = mc_version.split('.');
        let Some(year) = segments
            .next()
            .filter(|s| s.parse::<u32>().is_ok_and(|y| y >= 26))
        else {
            return false;
        };
        let Some(drop) = segments
            .next()
            .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        else {
            return false;
        };
        let hotfix = match segments.next() {
            Some(h) if !h.is_empty() && h.bytes().all(|b| b.is_ascii_digit()) => h,
            Some(_) => return false,
            None => "0",
        };
        if segments.next().is_some() {
            return false;
        }
        let prefix = format!("{year}.{drop}.{hotfix}.");
        self.raw.starts_with(&prefix)
    }

    /// Returns the portion of `raw` after any legacy `"1.20.1-"` prefix.
    fn normalized_version(&self) -> &str {
        self.raw.strip_prefix("1.20.1-").unwrap_or(&self.raw)
    }

    /// Returns `true` if this NeoForge version carries a `-beta` pre-release qualifier
    /// (e.g. `"21.1.0-beta"` or `"26.1.0.0-beta.1"`).
    pub fn is_beta(&self) -> bool {
        self.normalized_version()
            .split_once('-')
            .is_some_and(|(_, tag)| {
                let lower = tag.to_ascii_lowercase();
                lower == "beta" || lower.starts_with("beta.") || lower.starts_with("beta-")
            })
    }

    /// Returns `true` if this NeoForge version has no pre-release qualifier
    /// (such as `-beta`, `-alpha`, or `-rc`). Legacy `"1.20.1-47.1.*"` versions without
    /// a trailing qualifier are treated as stable.
    pub fn is_stable(&self) -> bool {
        !self.normalized_version().contains('-')
    }

    /// Picks the latest stable version from an ascending version list (such as the one
    /// returned by [`crate::loaders::LoadersClient::neoforge_versions_for_mc`]).
    pub fn latest_stable(versions: &[Self]) -> Option<&Self> {
        versions.iter().rev().find(|v| v.is_stable())
    }

    /// Picks the latest stable version from an ascending version list, falling back to
    /// the latest pre-release/beta version if no stable release exists yet.
    pub fn latest_or_prerelease(versions: &[Self]) -> Option<&Self> {
        Self::latest_stable(versions).or_else(|| versions.last())
    }

    /// Builds the canonical NeoForge installer JAR URL on NeoForged Maven.
    pub fn installer_url(&self) -> Result<Url> {
        crate::loaders::neoforge_installer_url(&self.raw)
    }
}

/// NeoForge build entry returned by BMCLAPI `/neoforge/list/{mcversion}`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BmclapiNeoForgeEntry {
    #[serde(rename = "_id", default)]
    pub id: Option<String>,
    pub raw_version: String,
    pub version: String,
    pub mcversion: String,
    #[serde(default)]
    pub installer_path: Option<String>,
}
