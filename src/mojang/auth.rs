use std::time::Duration;

use reqwest::header::{ACCEPT, HeaderValue};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::models::auth::{
    DeviceCodePollStatus, DeviceCodeResponse, MinecraftAuthResponse, MinecraftLoginSession,
    MsOAuthTokenResponse, PkcePair, XboxLiveToken, XstsToken,
};
use super::{
    DEFAULT_MINECRAFT_SERVICES_URL, DEFAULT_MS_OAUTH_URL, DEFAULT_XBL_AUTH_URL,
    DEFAULT_XSTS_AUTH_URL, MojangClient, XstsError, XstsErrorKind,
};
use crate::error::{Error, Result};

const XBOX_LIVE_SCOPE: &str = "XboxLive.signin offline_access";
const ACCEPT_JSON: HeaderValue = HeaderValue::from_static("application/json");

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct XboxAuthResponseRaw {
    issue_instant: String,
    not_after: String,
    token: String,
    display_claims: XboxDisplayClaims,
}

#[derive(Deserialize)]
struct XboxDisplayClaims {
    #[serde(default)]
    xui: Vec<XboxXuiClaim>,
}

#[derive(Deserialize)]
struct XboxXuiClaim {
    #[serde(default)]
    uhs: String,
}

impl XboxAuthResponseRaw {
    fn into_parts(self) -> Result<(String, String, String, String)> {
        let user_hash = self
            .display_claims
            .xui
            .into_iter()
            .next()
            .map(|c| c.uhs)
            .filter(|uhs| !uhs.trim().is_empty())
            .ok_or(Error::MissingUserHash)?;
        Ok((self.token, user_hash, self.issue_instant, self.not_after))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct XstsErrorRaw {
    #[serde(rename = "XErr")]
    x_err: u64,
    #[serde(default)]
    message: String,
    #[serde(default)]
    redirect: Option<String>,
}

#[derive(Deserialize)]
struct MsTokenErrorBody {
    error: String,
    #[serde(default)]
    error_description: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct XboxAuthRequest<'a, P: Serialize> {
    properties: P,
    relying_party: &'a str,
    token_type: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct XblProperties<'a> {
    auth_method: &'a str,
    site_name: &'a str,
    rps_ticket: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct XstsProperties<'a> {
    sandbox_id: &'a str,
    user_tokens: [&'a str; 1],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MinecraftXboxLoginBody<'a> {
    identity_token: &'a str,
}

impl MojangClient {
    async fn post_ms_form<F: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        path: &str,
        form: &F,
    ) -> Result<T> {
        let url = self.url(DEFAULT_MS_OAUTH_URL, path);
        let resp = self
            .http
            .send_direct(&url, |client, target| client.post(target).form(form))
            .await?;
        Ok(resp.json().await?)
    }

    /// Starts the RFC 8628 Microsoft OAuth2 Device Code flow via
    /// `POST /consumers/oauth2/v2.0/devicecode`.
    pub async fn request_ms_device_code(&self, client_id: &str) -> Result<DeviceCodeResponse> {
        self.post_ms_form(
            "/consumers/oauth2/v2.0/devicecode",
            &[("client_id", client_id), ("scope", XBOX_LIVE_SCOPE)],
        )
        .await
    }

    /// Performs a single poll of the Microsoft OAuth2 token endpoint for a device code.
    pub async fn poll_ms_device_code_once(
        &self,
        client_id: &str,
        device_code: &str,
    ) -> Result<DeviceCodePollStatus> {
        let url = self.url(DEFAULT_MS_OAUTH_URL, "/consumers/oauth2/v2.0/token");
        let form = [
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("client_id", client_id),
            ("device_code", device_code),
        ];

        match self
            .http
            .send_direct(&url, |client, target| client.post(target).form(&form))
            .await
        {
            Ok(resp) => Ok(DeviceCodePollStatus::Authorized(resp.json().await?)),
            Err(Error::ApiStatus(err)) => {
                if let Ok(parsed) = serde_json::from_str::<MsTokenErrorBody>(&err.body) {
                    match parsed.error.as_str() {
                        "authorization_pending" => Ok(DeviceCodePollStatus::Pending),
                        "slow_down" => Ok(DeviceCodePollStatus::SlowDown),
                        "expired_token" => Err(Error::DeviceCodeExpired),
                        "authorization_declined" => Err(Error::DeviceCodeDeclined),
                        _ => Err(Error::api_status(
                            err.status,
                            url,
                            parsed.error_description.unwrap_or(parsed.error),
                            err.body,
                        )),
                    }
                } else {
                    Err(Error::api_status(
                        err.status,
                        url,
                        "unexpected OAuth token polling response",
                        err.body,
                    ))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Polls Microsoft OAuth2 until the user authorizes, declines, or the device code expires.
    pub async fn wait_for_ms_device_code(
        &self,
        client_id: &str,
        device: &DeviceCodeResponse,
    ) -> Result<MsOAuthTokenResponse> {
        let mut interval = Duration::from_secs(device.interval.clamp(1, 300));
        let deadline =
            tokio::time::Instant::now() + Duration::from_secs(device.expires_in.clamp(1, 86_400));

        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                return Err(Error::DeviceCodeExpired);
            }
            // Clamp to the remaining lifetime so we do not oversleep past deadline and
            // still perform one final poll right before expiry.
            tokio::time::sleep(interval.min(remaining)).await;

            match self
                .poll_ms_device_code_once(client_id, &device.device_code)
                .await?
            {
                DeviceCodePollStatus::Authorized(tokens) => return Ok(tokens),
                DeviceCodePollStatus::Pending => {}
                DeviceCodePollStatus::SlowDown => {
                    interval = (interval + Duration::from_secs(5)).min(Duration::from_secs(300));
                }
            }
        }
    }

    /// Builds the interactive Microsoft OAuth2 authorization URL (`GET /consumers/oauth2/v2.0/authorize`)
    /// with optional RFC 7636 `S256` PKCE challenge and CSRF `state`.
    pub fn ms_authorize_url(
        &self,
        client_id: &str,
        redirect_uri: &str,
        pkce: Option<&PkcePair>,
        state: Option<&str>,
    ) -> Result<url::Url> {
        let mut url =
            url::Url::parse(&self.url(DEFAULT_MS_OAUTH_URL, "/consumers/oauth2/v2.0/authorize"))?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("client_id", client_id);
            pairs.append_pair("response_type", "code");
            pairs.append_pair("redirect_uri", redirect_uri);
            pairs.append_pair("scope", XBOX_LIVE_SCOPE);
            if let Some(pair) = pkce {
                pairs.append_pair("code_challenge", &pair.code_challenge);
                pairs.append_pair("code_challenge_method", "S256");
            }
            if let Some(st) = state {
                pairs.append_pair("state", st);
            }
        }
        Ok(url)
    }

    /// Exchanges an OAuth2 authorization code for Microsoft tokens.
    pub async fn exchange_ms_auth_code(
        &self,
        client_id: &str,
        code: &str,
        redirect_uri: &str,
        code_verifier: Option<&str>,
    ) -> Result<MsOAuthTokenResponse> {
        let mut form = vec![
            ("client_id", client_id),
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", redirect_uri),
            ("scope", XBOX_LIVE_SCOPE),
        ];
        if let Some(verifier) = code_verifier {
            form.push(("code_verifier", verifier));
        }
        self.post_ms_form("/consumers/oauth2/v2.0/token", &form)
            .await
    }

    /// Refreshes Microsoft OAuth2 tokens using a `refresh_token`.
    pub async fn refresh_ms_token(
        &self,
        client_id: &str,
        refresh_token: &str,
    ) -> Result<MsOAuthTokenResponse> {
        self.post_ms_form(
            "/consumers/oauth2/v2.0/token",
            &[
                ("client_id", client_id),
                ("grant_type", "refresh_token"),
                ("refresh_token", refresh_token),
                ("scope", XBOX_LIVE_SCOPE),
            ],
        )
        .await
    }

    /// Authenticates with Xbox Live User Auth (`POST /user/authenticate`).
    pub async fn authenticate_xbox_live(&self, ms_access_token: &str) -> Result<XboxLiveToken> {
        let url = self.url(DEFAULT_XBL_AUTH_URL, "/user/authenticate");
        let ticket = format!("d={ms_access_token}");
        let body = XboxAuthRequest {
            properties: XblProperties {
                auth_method: "RPS",
                site_name: "user.auth.xboxlive.com",
                rps_ticket: &ticket,
            },
            relying_party: "http://auth.xboxlive.com",
            token_type: "JWT",
        };

        let resp = self
            .http
            .send_direct(&url, |client, target| {
                client.post(target).header(ACCEPT, ACCEPT_JSON).json(&body)
            })
            .await?;
        let (token, user_hash, issue_instant, not_after) =
            resp.json::<XboxAuthResponseRaw>().await?.into_parts()?;

        Ok(XboxLiveToken {
            token,
            user_hash,
            issue_instant,
            not_after,
        })
    }

    /// Authorizes an XSTS token for Minecraft Services (`POST /xsts/authorize`),
    /// parsing known `XErr` rejection codes into [`Error::XstsRejected`].
    pub async fn authorize_xsts(&self, xbl_token: &str) -> Result<XstsToken> {
        let url = self.url(DEFAULT_XSTS_AUTH_URL, "/xsts/authorize");
        let body = XboxAuthRequest {
            properties: XstsProperties {
                sandbox_id: "RETAIL",
                user_tokens: [xbl_token],
            },
            relying_party: "rp://api.minecraftservices.com/",
            token_type: "JWT",
        };

        let resp = match self
            .http
            .send_direct(&url, |client, target| {
                client.post(target).header(ACCEPT, ACCEPT_JSON).json(&body)
            })
            .await
        {
            Ok(resp) => resp,
            Err(Error::ApiStatus(err)) if matches!(err.status, 400 | 401 | 403) => {
                if let Ok(raw_err) = serde_json::from_str::<XstsErrorRaw>(&err.body) {
                    return Err(Error::XstsRejected(Box::new(XstsError::new(
                        raw_err.x_err,
                        XstsErrorKind::from_xerr(raw_err.x_err),
                        raw_err.message,
                        raw_err.redirect,
                    ))));
                }
                return Err(Error::api_status(
                    err.status,
                    url,
                    "XSTS unauthorized",
                    err.body,
                ));
            }
            Err(err) => return Err(err),
        };

        let (token, user_hash, issue_instant, not_after) =
            resp.json::<XboxAuthResponseRaw>().await?.into_parts()?;

        Ok(XstsToken {
            token,
            user_hash,
            issue_instant,
            not_after,
        })
    }

    /// Exchanges Xbox Live `uhs` and `xsts_token` for a Minecraft Services access token
    /// via `POST /authentication/login_with_xbox`.
    pub async fn login_with_xbox(
        &self,
        user_hash: &str,
        xsts_token: &str,
    ) -> Result<MinecraftAuthResponse> {
        let url = self.url(
            DEFAULT_MINECRAFT_SERVICES_URL,
            "/authentication/login_with_xbox",
        );
        let identity_token = format!("XBL3.0 x={user_hash};{xsts_token}");
        let body = MinecraftXboxLoginBody {
            identity_token: &identity_token,
        };
        let resp = self
            .http
            .send_direct(&url, |client, target| client.post(target).json(&body))
            .await?;
        Ok(resp.json().await?)
    }

    /// Executes the full authentication chain from an existing Microsoft OAuth access token:
    /// Xbox Live → XSTS → `login_with_xbox` → entitlement ownership check → profile fetch.
    ///
    /// Returns [`Error::DoesNotOwnMinecraft`] if the account does not own Minecraft: Java Edition.
    /// If the account owns Minecraft but has not yet created a Java Edition profile
    /// (`GET /minecraft/profile` returns HTTP `404`), `profile` is returned as `None`.
    pub async fn login_full_from_ms_token(
        &self,
        ms_access_token: &str,
    ) -> Result<MinecraftLoginSession> {
        self.login_full_inner(ms_access_token, true).await
    }

    /// Executes the full authentication chain from an existing Microsoft OAuth access token
    /// without querying `/entitlements/mcstore` ownership.
    ///
    /// If the account has not yet created a Java Edition profile (`GET /minecraft/profile`
    /// returns HTTP `404`), `profile` is returned as `None`.
    pub async fn login_full_from_ms_token_unchecked(
        &self,
        ms_access_token: &str,
    ) -> Result<MinecraftLoginSession> {
        self.login_full_inner(ms_access_token, false).await
    }

    async fn login_full_inner(
        &self,
        ms_access_token: &str,
        check_ownership: bool,
    ) -> Result<MinecraftLoginSession> {
        let xbox_live = self.authenticate_xbox_live(ms_access_token).await?;
        let xsts = self.authorize_xsts(&xbox_live.token).await?;
        let minecraft = self.login_with_xbox(&xsts.user_hash, &xsts.token).await?;

        let authed = self.authed(&minecraft.access_token);
        let entitlements = if check_ownership {
            let ent = authed.entitlements().await?;
            if !ent.owns_minecraft_java() {
                return Err(Error::DoesNotOwnMinecraft);
            }
            Some(ent)
        } else {
            None
        };

        let profile = match authed.profile().await {
            Ok(p) => Some(p),
            Err(Error::ApiStatus(ref err)) if err.status == 404 => None,
            Err(err) => return Err(err),
        };

        Ok(MinecraftLoginSession {
            xbox_live,
            xsts,
            minecraft,
            entitlements,
            profile,
        })
    }
}
