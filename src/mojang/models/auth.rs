use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use super::services::{EntitlementsResponse, MinecraftProfile};
use crate::error::{Error, Result};
use crate::util::impl_redacted_debug;

/// Response returned by `POST /consumers/oauth2/v2.0/devicecode`
/// (RFC 8628 §3.2, <https://datatracker.ietf.org/doc/html/rfc8628#section-3.2>).
#[derive(Clone, Deserialize, Serialize)]
pub struct DeviceCodeResponse {
    pub user_code: String,
    pub device_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
    #[serde(default)]
    pub message: Option<String>,
}

impl_redacted_debug!(DeviceCodeResponse {
    user_code, verification_uri, expires_in, interval, message;
    redacted: device_code,
});

/// Microsoft OAuth2 token response returned by `/consumers/oauth2/v2.0/token`.
#[derive(Clone, Deserialize, Serialize)]
pub struct MsOAuthTokenResponse {
    pub token_type: String,
    pub scope: String,
    pub expires_in: u64,
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub id_token: Option<String>,
}

impl_redacted_debug!(MsOAuthTokenResponse {
    token_type, scope, expires_in;
    redacted: access_token;
    optional_redacted: refresh_token, id_token,
});

/// Single-poll outcome for Microsoft OAuth2 device code flow.
#[derive(Clone, Debug)]
pub enum DeviceCodePollStatus {
    /// User has not yet completed verification (`authorization_pending`).
    Pending,
    /// Client should increase its polling interval (`slow_down`).
    SlowDown,
    /// Authorization succeeded with Microsoft OAuth tokens.
    Authorized(MsOAuthTokenResponse),
}

/// Xbox Live User Authentication token (`user.auth.xboxlive.com`).
#[derive(Clone)]
pub struct XboxLiveToken {
    pub token: String,
    pub user_hash: String,
    pub issue_instant: String,
    pub not_after: String,
}

impl_redacted_debug!(XboxLiveToken {
    user_hash, issue_instant, not_after;
    redacted: token,
});

/// XSTS authorization token (`xsts.auth.xboxlive.com`) targeting `rp://api.minecraftservices.com/`.
#[derive(Clone)]
pub struct XstsToken {
    pub token: String,
    pub user_hash: String,
    pub issue_instant: String,
    pub not_after: String,
}

impl_redacted_debug!(XstsToken {
    user_hash, issue_instant, not_after;
    redacted: token,
});

/// Response returned by `POST /authentication/login_with_xbox`.
#[derive(Clone, Deserialize, Serialize)]
pub struct MinecraftAuthResponse {
    pub username: String,
    #[serde(default)]
    pub roles: Vec<String>,
    pub access_token: String,
    pub token_type: String,
    pub expires_in: u64,
}

impl_redacted_debug!(MinecraftAuthResponse {
    username, roles, token_type, expires_in;
    redacted: access_token,
});

/// Complete session bundle returned by [`super::super::MojangClient::login_full_from_ms_token`].
#[derive(Clone, Debug)]
pub struct MinecraftLoginSession {
    pub xbox_live: XboxLiveToken,
    pub xsts: XstsToken,
    pub minecraft: MinecraftAuthResponse,
    pub entitlements: Option<EntitlementsResponse>,
    pub profile: Option<MinecraftProfile>,
}

/// OAuth2 PKCE verifier + `S256` code challenge pair per RFC 7636
/// (<https://datatracker.ietf.org/doc/html/rfc7636>).
#[derive(Clone, Eq, PartialEq)]
pub struct PkcePair {
    pub code_verifier: String,
    pub code_challenge: String,
}

impl_redacted_debug!(PkcePair {
    code_challenge;
    redacted: code_verifier,
});

impl PkcePair {
    /// Generates a fresh 43-character URL-safe verifier from 256 random bits and its
    /// `BASE64URL-ENCODE(SHA256(code_verifier))` `S256` challenge.
    pub fn generate() -> Self {
        let mut entropy = [0_u8; 32];
        entropy[..16].copy_from_slice(&uuid::Uuid::new_v4().into_bytes());
        entropy[16..].copy_from_slice(&uuid::Uuid::new_v4().into_bytes());
        let code_verifier = URL_SAFE_NO_PAD.encode(entropy);
        let code_challenge = Self::compute_s256_challenge(&code_verifier);
        Self {
            code_verifier,
            code_challenge,
        }
    }

    /// Validates an existing RFC 7636 `code_verifier` (43–128 unreserved ASCII chars) and
    /// derives its `S256` challenge.
    pub fn from_verifier(verifier: impl Into<String>) -> Result<Self> {
        let code_verifier = verifier.into();
        let len = code_verifier.len();
        if !(43..=128).contains(&len) {
            return Err(Error::InvalidInput(format!(
                "PKCE code_verifier length {len} outside RFC 7636 range 43..=128"
            )));
        }
        if !code_verifier
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~'))
        {
            return Err(Error::InvalidInput(
                "PKCE code_verifier contains invalid non-unreserved characters".to_string(),
            ));
        }
        let code_challenge = Self::compute_s256_challenge(&code_verifier);
        Ok(Self {
            code_verifier,
            code_challenge,
        })
    }

    fn compute_s256_challenge(verifier: &str) -> String {
        let digest = Sha256::digest(verifier.as_bytes());
        URL_SAFE_NO_PAD.encode(digest)
    }
}
