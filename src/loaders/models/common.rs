use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use url::Url;

/// Launch profile JSON returned by Fabric/Quilt Meta `/profile/json` and `/server/json`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoaderLaunchProfile {
    pub id: String,
    #[serde(default)]
    pub inherits_from: Option<String>,
    pub release_time: String,
    pub time: String,
    #[serde(rename = "type")]
    pub release_type: String,
    #[serde(default)]
    pub main_class: Option<LoaderMainClass>,
    #[serde(default)]
    pub arguments: Option<HashMap<String, Vec<serde_json::Value>>>,
    #[serde(default)]
    pub libraries: Vec<LoaderLibrary>,
}

/// Main class field in a loader profile — either a direct class string or a client/server map.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(untagged)]
pub enum LoaderMainClass {
    Single(String),
    Split(HashMap<String, String>),
}

impl LoaderMainClass {
    /// Returns the client launch main class (`Single` value or `Split["client"]`).
    pub fn client_class(&self) -> Option<&str> {
        match self {
            LoaderMainClass::Single(cls) => Some(cls.as_str()),
            LoaderMainClass::Split(map) => map.get("client").map(String::as_str),
        }
    }

    /// Returns the server launch main class (`Single` value or `Split["server"]`).
    pub fn server_class(&self) -> Option<&str> {
        match self {
            LoaderMainClass::Single(cls) => Some(cls.as_str()),
            LoaderMainClass::Split(map) => map.get("server").map(String::as_str),
        }
    }
}

/// Library coordinate and repository URL inside [`LoaderLaunchProfile`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct LoaderLibrary {
    pub name: String,
    #[serde(default)]
    pub url: Option<Url>,
    #[serde(default)]
    pub sha1: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
}

impl LoaderLibrary {
    /// Resolves this library's full Maven download [`Url`] using `self.url` as base repository.
    pub fn artifact_url(&self) -> Option<Url> {
        let base = self.url.as_ref()?.as_str();
        let (coords, ext) = match self.name.split_once('@') {
            Some((prefix, ext)) if !ext.is_empty() => (prefix, ext),
            Some(_) => return None,
            None => (self.name.as_str(), "jar"),
        };
        let mut parts = coords.split(':');
        let group = parts.next()?;
        let artifact = parts.next()?;
        let version = parts.next()?;
        let classifier = parts.next();
        if parts.next().is_some()
            || group.is_empty()
            || group.contains('/')
            || group.contains('\\')
            || group
                .split('.')
                .any(|s| s.is_empty() || s == "." || s == "..")
        {
            return None;
        }
        super::maven::build_maven_artifact_url(base, group, artifact, version, classifier, ext).ok()
    }
}
