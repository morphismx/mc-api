use serde::Serialize;

use super::CurseForgeClient;
use super::models::{File, ModFilesQuery, PaginatedData};
use crate::error::Result;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FileIdsBody<'a> {
    file_ids: &'a [u32],
}

impl CurseForgeClient {
    /// Fetches a single file for a mod via `GET /v1/mods/{modId}/files/{fileId}`.
    pub async fn get_mod_file(&self, mod_id: u32, file_id: u32) -> Result<File> {
        self.get_data(&format!("/v1/mods/{mod_id}/files/{file_id}"))
            .await
    }

    /// Lists files for a mod via `GET /v1/mods/{modId}/files`.
    pub async fn get_mod_files(
        &self,
        mod_id: u32,
        query: &ModFilesQuery,
    ) -> Result<PaginatedData<File>> {
        self.get_paginated(&format!("/v1/mods/{mod_id}/files"), query)
            .await
    }

    /// Batch-fetches files by ID via `POST /v1/mods/files`.
    pub async fn get_files(&self, file_ids: &[u32]) -> Result<Vec<File>> {
        self.post_data("/v1/mods/files", &FileIdsBody { file_ids })
            .await
    }

    /// Batch-fetches arbitrarily many files by splitting `file_ids` into chunks of `chunk_size`.
    pub async fn get_files_chunked(
        &self,
        file_ids: &[u32],
        chunk_size: usize,
    ) -> Result<Vec<File>> {
        if file_ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut all = Vec::with_capacity(file_ids.len());
        for chunk in file_ids.chunks(chunk_size.max(1)) {
            all.extend(self.get_files(chunk).await?);
        }
        Ok(all)
    }

    /// Fetches the HTML changelog of a file via `GET /v1/mods/{modId}/files/{fileId}/changelog`.
    pub async fn get_mod_file_changelog(&self, mod_id: u32, file_id: u32) -> Result<String> {
        self.get_data(&format!("/v1/mods/{mod_id}/files/{file_id}/changelog"))
            .await
    }

    /// Fetches the direct download URL string for a file via
    /// `GET /v1/mods/{modId}/files/{fileId}/download-url`.
    pub async fn get_mod_file_download_url(&self, mod_id: u32, file_id: u32) -> Result<String> {
        self.get_data(&format!("/v1/mods/{mod_id}/files/{file_id}/download-url"))
            .await
    }
}
