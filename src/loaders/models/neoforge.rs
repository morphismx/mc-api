use serde::{Deserialize, Serialize};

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
