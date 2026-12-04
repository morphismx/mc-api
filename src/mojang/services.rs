use reqwest::multipart::{Form, Part};
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::models::services::{
    EntitlementsResponse, MinecraftProfile, NameAvailability, NameChangeInfo, PlayerAttributes,
    PlayerCertificates, SkinVariant,
};
use super::{Authed, DEFAULT_MINECRAFT_SERVICES_URL, DEFAULT_SESSIONSERVER_URL};
use crate::error::Result;
use crate::util::encode_path_segment;
use crate::uuid::McUuid;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct JoinServerBody<'a> {
    access_token: &'a str,
    selected_profile: McUuid,
    server_id: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CreateProfileBody<'a> {
    profile_name: &'a str,
}

#[derive(Serialize)]
struct UploadSkinUrlBody<'a> {
    variant: &'a str,
    url: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ShowCapeBody<'a> {
    cape_id: &'a str,
}

impl<'a> Authed<'a> {
    async fn send_services<F>(&self, path: &str, mut build: F) -> Result<reqwest::Response>
    where
        F: FnMut(&reqwest::Client, &str) -> reqwest::RequestBuilder,
    {
        let url = self.client.url(DEFAULT_MINECRAFT_SERVICES_URL, path);
        self.client
            .http
            .send_direct(&url, |client, target| {
                build(client, target).bearer_auth(self.token)
            })
            .await
    }

    async fn get_services<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let resp = self.send_services(path, |c, t| c.get(t)).await?;
        Ok(resp.json().await?)
    }

    async fn post_services_json<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let resp = self
            .send_services(path, |c, t| c.post(t).json(body))
            .await?;
        Ok(resp.json().await?)
    }

    async fn delete_services(&self, path: &str) -> Result<()> {
        self.send_services(path, |c, t| c.delete(t)).await?;
        Ok(())
    }

    /// Records a client join on Mojang's session server via `POST /session/minecraft/join`.
    pub async fn join_server(&self, selected_profile: McUuid, server_id: &str) -> Result<()> {
        let url = self
            .client
            .url(DEFAULT_SESSIONSERVER_URL, "/session/minecraft/join");
        let body = JoinServerBody {
            access_token: self.token,
            selected_profile,
            server_id,
        };
        self.client
            .http
            .send_direct(&url, |client, target| client.post(target).json(&body))
            .await?;
        Ok(())
    }

    /// Fetches product entitlements via `GET /entitlements/mcstore`.
    pub async fn entitlements(&self) -> Result<EntitlementsResponse> {
        self.get_services("/entitlements/mcstore").await
    }

    /// Fetches the authenticated player's Minecraft Services profile via `GET /minecraft/profile`.
    pub async fn profile(&self) -> Result<MinecraftProfile> {
        self.get_services("/minecraft/profile").await
    }

    /// Creates a Minecraft Java profile name via `POST /minecraft/profile`.
    pub async fn create_profile(&self, profile_name: &str) -> Result<MinecraftProfile> {
        self.post_services_json("/minecraft/profile", &CreateProfileBody { profile_name })
            .await
    }

    /// Checks whether the player is eligible for a name change via
    /// `GET /minecraft/profile/namechange`.
    pub async fn name_change_info(&self) -> Result<NameChangeInfo> {
        self.get_services("/minecraft/profile/namechange").await
    }

    /// Checks username availability via `GET /minecraft/profile/name/{name}/available`.
    pub async fn check_name_availability(&self, name: &str) -> Result<NameAvailability> {
        let encoded = encode_path_segment(name)?;
        self.get_services(&format!("/minecraft/profile/name/{encoded}/available"))
            .await
    }

    /// Changes the player's username via `PUT /minecraft/profile/name/{name}`.
    pub async fn change_name(&self, name: &str) -> Result<MinecraftProfile> {
        let encoded = encode_path_segment(name)?;
        let resp = self
            .send_services(&format!("/minecraft/profile/name/{encoded}"), |c, t| {
                c.put(t)
            })
            .await?;
        Ok(resp.json().await?)
    }

    /// Sets the player's skin from a remote URL via `POST /minecraft/profile/skins`.
    pub async fn upload_skin_url(
        &self,
        variant: SkinVariant,
        skin_url: &str,
    ) -> Result<MinecraftProfile> {
        self.post_services_json(
            "/minecraft/profile/skins",
            &UploadSkinUrlBody {
                variant: variant.as_str(),
                url: skin_url,
            },
        )
        .await
    }

    /// Uploads a PNG skin file via multipart `POST /minecraft/profile/skins`.
    pub async fn upload_skin_bytes(
        &self,
        variant: SkinVariant,
        png_bytes: Vec<u8>,
    ) -> Result<MinecraftProfile> {
        let url = self
            .client
            .url(DEFAULT_MINECRAFT_SERVICES_URL, "/minecraft/profile/skins");
        let token = self.token;
        let variant_str = variant.as_str();

        let resp = self
            .client
            .http
            .send_direct_oneshot(&url, move |client, target| {
                let file_part = Part::bytes(png_bytes)
                    .file_name("skin.png")
                    .mime_str("image/png")
                    .expect("static mime type is valid");
                let form = Form::new()
                    .text("variant", variant_str)
                    .part("file", file_part);
                client.post(target).bearer_auth(token).multipart(form)
            })
            .await?;
        Ok(resp.json().await?)
    }

    /// Resets the active skin to default via `DELETE /minecraft/profile/skins/active`.
    pub async fn reset_skin(&self) -> Result<()> {
        self.delete_services("/minecraft/profile/skins/active")
            .await
    }

    /// Equips an owned cape via `PUT /minecraft/profile/capes/active`.
    pub async fn show_cape(&self, cape_id: &str) -> Result<MinecraftProfile> {
        let body = ShowCapeBody { cape_id };
        let resp = self
            .send_services("/minecraft/profile/capes/active", |c, t| {
                c.put(t).json(&body)
            })
            .await?;
        Ok(resp.json().await?)
    }

    /// Hides the active cape via `DELETE /minecraft/profile/capes/active`
    /// (<https://minecraft.wiki/w/Mojang_API#Hide_cape>, returns `200 OK` with empty body).
    pub async fn hide_cape(&self) -> Result<()> {
        self.delete_services("/minecraft/profile/capes/active")
            .await
    }

    /// Fetches player privileges & profanity filter settings via `GET /player/attributes`.
    pub async fn player_attributes(&self) -> Result<PlayerAttributes> {
        self.get_services("/player/attributes").await
    }

    /// Updates player attributes via `POST /player/attributes`.
    pub async fn update_player_attributes(
        &self,
        attributes: &serde_json::Value,
    ) -> Result<PlayerAttributes> {
        self.post_services_json("/player/attributes", attributes)
            .await
    }

    /// Generates signed chat certificates via `POST /player/certificates`.
    pub async fn player_certificates(&self) -> Result<PlayerCertificates> {
        let resp = self
            .send_services("/player/certificates", |c, t| c.post(t))
            .await?;
        Ok(resp.json().await?)
    }

    /// Fetches the player's privacy blocklist via `GET /privacy/blocklist`.
    pub async fn blocklist(&self) -> Result<serde_json::Value> {
        self.get_services("/privacy/blocklist").await
    }
}
