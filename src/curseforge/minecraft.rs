use serde::Serialize;

use super::CurseForgeClient;
use super::models::{MinecraftGameVersion, MinecraftModLoaderIndex, MinecraftModLoaderVersion};
use crate::error::Result;
use crate::util::encode_path_segment;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VersionsQuery {
    sort_descending: Option<bool>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ModLoadersQuery<'a> {
    version: Option<&'a str>,
    include_all: Option<bool>,
}

impl CurseForgeClient {
    /// Lists all Minecraft game versions via `GET /v1/minecraft/version`.
    pub async fn get_minecraft_versions(
        &self,
        sort_descending: Option<bool>,
    ) -> Result<Vec<MinecraftGameVersion>> {
        self.get_data_query("/v1/minecraft/version", &VersionsQuery { sort_descending })
            .await
    }

    /// Fetches details for a specific Minecraft version via `GET /v1/minecraft/version/{version}`.
    pub async fn get_minecraft_version(&self, game_version: &str) -> Result<MinecraftGameVersion> {
        let encoded = encode_path_segment(game_version)?;
        self.get_data(&format!("/v1/minecraft/version/{encoded}"))
            .await
    }

    /// Lists Minecraft mod loader index entries via `GET /v1/minecraft/modloader`.
    pub async fn get_minecraft_modloaders(
        &self,
        version: Option<&str>,
        include_all: Option<bool>,
    ) -> Result<Vec<MinecraftModLoaderIndex>> {
        self.get_data_query(
            "/v1/minecraft/modloader",
            &ModLoadersQuery {
                version,
                include_all,
            },
        )
        .await
    }

    /// Fetches details for a specific Minecraft mod loader via
    /// `GET /v1/minecraft/modloader/{modLoaderName}`.
    pub async fn get_minecraft_modloader(
        &self,
        mod_loader_name: &str,
    ) -> Result<MinecraftModLoaderVersion> {
        let encoded = encode_path_segment(mod_loader_name)?;
        self.get_data(&format!("/v1/minecraft/modloader/{encoded}"))
            .await
    }
}
