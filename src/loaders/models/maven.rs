use serde::{Deserialize, Serialize};
use url::Url;

use crate::error::{Error, Result};

/// Parsed `maven-metadata.xml` from Forge or NeoForge Maven repositories per
/// <https://maven.apache.org/ref/current/maven-repository-metadata/repository-metadata.html>.
#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MavenMetadata {
    #[serde(default)]
    pub group_id: String,
    #[serde(default)]
    pub artifact_id: String,
    pub versioning: MavenVersioning,
}

impl MavenMetadata {
    /// Parses a `maven-metadata.xml` document into [`MavenMetadata`].
    ///
    /// Strips an optional leading UTF-8 BOM before deserializing.
    ///
    /// ```
    /// use mcapi::loaders::models::MavenMetadata;
    ///
    /// let xml = "<metadata><groupId>net.neoforged</groupId><artifactId>neoforge</artifactId><versioning><versions><version>21.1.72</version></versions></versioning></metadata>";
    /// let meta = MavenMetadata::from_xml(xml)?;
    /// assert_eq!(meta.versions(), &["21.1.72"]);
    /// # Ok::<(), mcapi::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Error::Xml`] if `xml` is malformed or does not match the Maven metadata schema.
    pub fn from_xml(xml: &str) -> Result<Self> {
        let trimmed = xml.trim_start_matches('\u{feff}');
        quick_xml::de::from_str(trimmed).map_err(Error::xml)
    }

    /// Returns the list of published versions from `versioning.versions`.
    #[must_use]
    pub fn versions(&self) -> &[String] {
        &self.versioning.versions.versions
    }
}

/// `<versioning>` element inside `maven-metadata.xml`.
#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MavenVersioning {
    #[serde(default)]
    pub latest: Option<String>,
    #[serde(default)]
    pub release: Option<String>,
    #[serde(default)]
    pub versions: MavenVersionList,
    #[serde(default)]
    pub last_updated: Option<String>,
}

/// `<versions>` container element inside `<versioning>`.
#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
pub struct MavenVersionList {
    #[serde(rename = "version", default)]
    pub versions: Vec<String>,
}

/// Builds a Maven repository URL for `<repo_base>/<group_path>/<artifact>/<version>/<artifact>-<version>[-<classifier>].<ext>`.
pub fn maven_artifact_url(
    repo_base: &str,
    group_id: &str,
    artifact_id: &str,
    version: &str,
    classifier: Option<&str>,
    ext: &str,
) -> Result<Url> {
    let base = repo_base.trim_end_matches('/');
    let group_path = group_id
        .split('.')
        .map(crate::util::encode_path_segment)
        .collect::<Result<Vec<_>>>()?
        .join("/");
    let art_seg = crate::util::encode_path_segment(artifact_id)?;
    let ver_seg = crate::util::encode_path_segment(version)?;
    let ext_seg = crate::util::encode_path_segment(ext)?;
    let suffix = match classifier {
        Some(c) if !c.is_empty() => format!("-{}", crate::util::encode_path_segment(c)?),
        _ => String::new(),
    };
    let raw =
        format!("{base}/{group_path}/{art_seg}/{ver_seg}/{art_seg}-{ver_seg}{suffix}.{ext_seg}");
    Ok(Url::parse(&raw)?)
}
