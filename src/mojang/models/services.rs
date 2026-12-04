use std::collections::HashMap;

use crate::uuid::McUuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;

/// Active state of a skin or cape item in Minecraft Services.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum TextureState {
    Active,
    Inactive,
}

/// Skin arm geometry model expected by Minecraft Services.
///
/// Responses return `"CLASSIC"` / `"SLIM"` (lowercase aliases are also accepted), while
/// upload requests use [`SkinVariant::as_str`] (`"classic"` / `"slim"`).
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum SkinVariant {
    #[default]
    #[serde(alias = "classic")]
    Classic,
    #[serde(alias = "slim")]
    Slim,
}

impl SkinVariant {
    /// Returns the lowercase wire value (`"classic"` or `"slim"`) expected by upload APIs.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            SkinVariant::Classic => "classic",
            SkinVariant::Slim => "slim",
        }
    }
}

/// Skin entry attached to [`MinecraftProfile`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SkinInfo {
    pub id: String,
    pub state: TextureState,
    pub url: Url,
    pub variant: SkinVariant,
    #[serde(default)]
    pub texture_key: Option<String>,
    #[serde(default)]
    pub alias: Option<String>,
}

/// Cape entry attached to [`MinecraftProfile`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct CapeInfo {
    pub id: String,
    pub state: TextureState,
    pub url: Url,
    #[serde(default)]
    pub alias: Option<String>,
}

/// Authenticated player's Minecraft Services profile returned by `GET /minecraft/profile`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MinecraftProfile {
    pub id: McUuid,
    pub name: String,
    #[serde(default)]
    pub skins: Vec<SkinInfo>,
    #[serde(default)]
    pub capes: Vec<CapeInfo>,
    #[serde(default)]
    pub profile_actions: serde_json::Value,
}

/// Entitlements response returned by `GET /entitlements/mcstore`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EntitlementsResponse {
    #[serde(default)]
    pub items: Vec<EntitlementItem>,
    #[serde(default)]
    pub signature: Option<String>,
    #[serde(default)]
    pub key_id: Option<String>,
}

impl EntitlementsResponse {
    /// Returns `true` if the entitlements contain Minecraft: Java Edition (`product_minecraft` or `game_minecraft`).
    #[must_use]
    pub fn owns_minecraft_java(&self) -> bool {
        self.items
            .iter()
            .any(|item| matches!(item.name.as_str(), "product_minecraft" | "game_minecraft"))
    }
}

/// Single item in [`EntitlementsResponse`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct EntitlementItem {
    pub name: String,
    #[serde(default)]
    pub signature: Option<String>,
}

/// Name change eligibility metadata returned by `GET /minecraft/profile/namechange`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NameChangeInfo {
    pub changed_at: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
    pub name_change_allowed: bool,
}

/// Availability status for a candidate Minecraft username.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NameAvailabilityStatus {
    Available,
    Duplicate,
    NotAllowed,
    #[serde(other)]
    Unknown,
}

/// Response returned by `GET /minecraft/profile/name/{name}/available`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct NameAvailability {
    pub status: NameAvailabilityStatus,
}

/// Privacy blocklist returned by `GET /privacy/blocklist`.
#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Blocklist {
    #[serde(default)]
    pub blocked_profiles: Vec<McUuid>,
}

/// Boolean toggle wrapper inside [`PlayerPrivileges`].
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
pub struct PrivilegeToggle {
    pub enabled: bool,
}

/// Account capability toggles inside [`PlayerAttributes`].
#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PlayerPrivileges {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub online_chat: Option<PrivilegeToggle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multiplayer_server: Option<PrivilegeToggle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multiplayer_realms: Option<PrivilegeToggle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telemetry: Option<PrivilegeToggle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optional_telemetry: Option<PrivilegeToggle>,
    #[serde(flatten, default, skip_serializing_if = "HashMap::is_empty")]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Chat profanity filter settings inside [`PlayerAttributes`].
#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProfanityFilterPreferences {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profanity_filter_on: Option<bool>,
    #[serde(flatten, default, skip_serializing_if = "HashMap::is_empty")]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Individual enforcement scope entry inside [`BanStatus`].
#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BanScope {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ban_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_message: Option<String>,
    #[serde(flatten, default, skip_serializing_if = "HashMap::is_empty")]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Account enforcement state inside [`PlayerAttributes`].
#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BanStatus {
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub banned_scopes: HashMap<String, BanScope>,
    #[serde(flatten, default, skip_serializing_if = "HashMap::is_empty")]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Player privilege toggles returned by `GET /player/attributes`.
#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PlayerAttributes {
    #[serde(default)]
    pub privileges: PlayerPrivileges,
    #[serde(default)]
    pub profanity_filter_preferences: ProfanityFilterPreferences,
    #[serde(default)]
    pub ban_status: BanStatus,
    #[serde(flatten, default, skip_serializing_if = "HashMap::is_empty")]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Payload for updating player attributes via `POST /player/attributes`.
#[non_exhaustive]
#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePlayerAttributesRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub privileges: Option<PlayerPrivileges>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profanity_filter_preferences: Option<ProfanityFilterPreferences>,
    #[serde(flatten, default, skip_serializing_if = "HashMap::is_empty")]
    pub extra: HashMap<String, serde_json::Value>,
}

impl UpdatePlayerAttributesRequest {
    /// Creates an empty [`UpdatePlayerAttributesRequest`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets updated account capability toggles (`privileges`).
    #[must_use]
    pub fn privileges(mut self, privileges: PlayerPrivileges) -> Self {
        self.privileges = Some(privileges);
        self
    }

    /// Sets updated chat profanity filter preferences (`profanityFilterPreferences`).
    #[must_use]
    pub fn profanity_filter_preferences(mut self, prefs: ProfanityFilterPreferences) -> Self {
        self.profanity_filter_preferences = Some(prefs);
        self
    }

    /// Inserts an arbitrary forward-compatible top-level attribute field.
    #[must_use]
    pub fn extra_field(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.extra.insert(key.into(), value);
        self
    }
}

/// Player chat signing certificate pair returned by `POST /player/certificates`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PlayerCertificates {
    pub key_pair: KeyPairPem,
    pub public_key_signature: String,
    #[serde(default)]
    pub public_key_signature_v2: Option<String>,
    pub expires_at: DateTime<Utc>,
    pub refreshed_after: DateTime<Utc>,
}

/// RSA key pair returned inside [`PlayerCertificates`].
#[derive(Clone, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct KeyPairPem {
    pub private_key: String,
    pub public_key: String,
}

crate::util::impl_redacted_debug!(KeyPairPem {
    public_key;
    redacted: private_key,
});
