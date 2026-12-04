use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::srv::ResolvedTarget;
use crate::error::{Error, Result};

/// Rich Minecraft chat component supporting legacy string MOTDs, JSON objects, and arrays.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(untagged)]
pub enum ChatComponent {
    Text(String),
    Array(Vec<ChatComponent>),
    Object {
        #[serde(default)]
        text: Option<String>,
        #[serde(default)]
        translate: Option<String>,
        #[serde(default)]
        color: Option<String>,
        #[serde(default)]
        bold: Option<bool>,
        #[serde(default)]
        italic: Option<bool>,
        #[serde(default)]
        underlined: Option<bool>,
        #[serde(default)]
        strikethrough: Option<bool>,
        #[serde(default)]
        obfuscated: Option<bool>,
        #[serde(default)]
        extra: Vec<ChatComponent>,
    },
}

impl ChatComponent {
    /// Flattens this chat component tree into plain text (retaining any `§` color codes).
    pub fn to_plain_text(&self) -> String {
        let mut out = String::new();
        self.collect_text(&mut out);
        out
    }

    /// Flattens this chat component tree and strips legacy `§<code>` formatting codes.
    pub fn to_stripped_text(&self) -> String {
        strip_section_codes(&self.to_plain_text())
    }

    fn collect_text(&self, out: &mut String) {
        match self {
            ChatComponent::Text(s) => out.push_str(s),
            ChatComponent::Array(items) => {
                for item in items {
                    item.collect_text(out);
                }
            }
            ChatComponent::Object {
                text,
                translate,
                extra,
                ..
            } => {
                if let Some(t) = text {
                    out.push_str(t);
                } else if let Some(tr) = translate {
                    out.push_str(tr);
                }
                for child in extra {
                    child.collect_text(out);
                }
            }
        }
    }
}

/// Strips Minecraft `§x` formatting codes from a string.
pub fn strip_section_codes(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        if ch == '§' {
            let _ = chars.next();
        } else {
            out.push(ch);
        }
    }
    out
}

/// JSON payload returned by a Java Edition 1.7+ server in response to Status Request (`0x00`).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaStatusResponse {
    pub version: JavaVersionInfo,
    pub players: JavaPlayersInfo,
    pub description: ChatComponent,
    #[serde(default)]
    pub favicon: Option<String>,
    #[serde(default)]
    pub enforces_secure_chat: Option<bool>,
    #[serde(default)]
    pub previews_chat: Option<bool>,
    #[serde(default)]
    pub modinfo: Option<serde_json::Value>,
    #[serde(default)]
    pub forge_data: Option<serde_json::Value>,
}

impl JavaStatusResponse {
    /// Decodes `favicon` (`data:image/png;base64,...`) into raw PNG bytes when present.
    pub fn decode_favicon_png(&self) -> Result<Option<Vec<u8>>> {
        let Some(ref fav) = self.favicon else {
            return Ok(None);
        };
        let b64 = fav
            .strip_prefix("data:image/png;base64,")
            .ok_or_else(|| Error::InvalidResponse("favicon is not a PNG data URI".into()))?;
        let cleaned: String = b64.chars().filter(|c| !c.is_whitespace()).collect();
        Ok(Some(STANDARD.decode(cleaned.as_bytes())?))
    }
}

/// Server version and protocol number inside [`JavaStatusResponse`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct JavaVersionInfo {
    pub name: String,
    pub protocol: i32,
}

/// Player counts and optional online sample inside [`JavaStatusResponse`].
///
/// Counts use `i32` because some servers/proxies send `-1` to hide player counts.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct JavaPlayersInfo {
    pub max: i32,
    pub online: i32,
    #[serde(default)]
    pub sample: Vec<JavaPlayerSample>,
}

/// Single player sample entry inside [`JavaPlayersInfo`].
///
/// `id` is stored as a raw `String` because servers commonly embed custom hover text
/// with empty or non-UUID `id` values; call [`JavaPlayerSample::parsed_uuid`] when a
/// standard player UUID is expected.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct JavaPlayerSample {
    pub name: String,
    pub id: String,
}

impl JavaPlayerSample {
    /// Parses `id` as a [`Uuid`] when it contains a valid UUID string.
    pub fn parsed_uuid(&self) -> Option<Uuid> {
        Uuid::parse_str(self.id.trim()).ok()
    }
}

/// Complete report returned by [`super::SlpClient::ping_java`].
#[derive(Clone, Debug)]
pub struct JavaPingReport {
    pub target: ResolvedTarget,
    pub status: JavaStatusResponse,
    pub latency: Duration,
}

/// Status returned by [`super::SlpClient::ping_java_legacy`] (Minecraft 1.4–1.6).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LegacyJavaStatus {
    pub protocol_version: Option<i32>,
    pub server_version: String,
    pub motd: String,
    pub online_players: u32,
    pub max_players: u32,
    pub latency: Duration,
}

/// Status returned by [`super::SlpClient::ping_bedrock`] (UDP RakNet Unconnected Ping).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BedrockStatus {
    pub edition: String,
    pub motd_line1: String,
    pub protocol_version: i32,
    pub version_name: String,
    pub online_players: u32,
    pub max_players: u32,
    pub server_id: Option<String>,
    pub motd_line2: Option<String>,
    pub game_mode: Option<String>,
    pub port_ipv4: Option<u16>,
    pub port_ipv6: Option<u16>,
    pub latency: Duration,
}
