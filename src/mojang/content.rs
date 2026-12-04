use super::models::content::{JavaPatchNoteDetail, JavaPatchNotes, LauncherNews};
use super::{DEFAULT_LAUNCHER_CONTENT_URL, MojangClient};
use crate::error::{Error, Result};

impl MojangClient {
    /// Fetches Minecraft Launcher news cards from `GET /v2/news.json`.
    pub async fn launcher_news(&self) -> Result<LauncherNews> {
        let url = self.url(DEFAULT_LAUNCHER_CONTENT_URL, "/v2/news.json");
        self.http.get_json(&url).await
    }

    /// Fetches Java Edition patch note summaries from `GET /v2/javaPatchNotes.json`.
    pub async fn java_patch_notes(&self) -> Result<JavaPatchNotes> {
        let url = self.url(DEFAULT_LAUNCHER_CONTENT_URL, "/v2/javaPatchNotes.json");
        self.http.get_json(&url).await
    }

    /// Fetches the full HTML body of a Java Edition patch note via `GET /v2/{content_path}`
    /// (typically obtained from [`super::models::JavaPatchNoteSummary::content_path`]).
    pub async fn java_patch_note_detail(&self, content_path: &str) -> Result<JavaPatchNoteDetail> {
        let clean = normalize_content_path(content_path)?;
        let url = self.url(DEFAULT_LAUNCHER_CONTENT_URL, &format!("/v2/{clean}"));
        self.http.get_json(&url).await
    }
}

fn normalize_content_path(content_path: &str) -> Result<&str> {
    let trimmed = content_path.trim().trim_start_matches('/');
    if trimmed.is_empty()
        || trimmed.contains("://")
        || trimmed.contains(['\\', '\0', '?', '#'])
        || trimmed
            .split('/')
            .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err(Error::InvalidInput(format!(
            "invalid launcher content path: {content_path:?}"
        )));
    }
    Ok(trimmed)
}
