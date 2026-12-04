use thiserror::Error;

/// Unified error type returned across all `mcapi` modules.
#[non_exhaustive]
#[derive(Debug, Error)]
pub enum Error {
    #[cfg(feature = "http")]
    #[cfg_attr(docsrs, doc(cfg(feature = "http")))]
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("failed to serialize or deserialize JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[cfg(feature = "http")]
    #[cfg_attr(docsrs, doc(cfg(feature = "http")))]
    #[error("invalid URL: {0}")]
    Url(#[from] url::ParseError),

    #[cfg(feature = "http")]
    #[cfg_attr(docsrs, doc(cfg(feature = "http")))]
    #[error("invalid HTTP header value: {0}")]
    InvalidHeader(#[from] reqwest::header::InvalidHeaderValue),

    #[cfg(feature = "http")]
    #[cfg_attr(docsrs, doc(cfg(feature = "http")))]
    #[error("{}", format_rate_limit(*retry_after_secs))]
    RateLimitExceeded {
        retry_after_secs: Option<u64>,
        limit: Option<u32>,
        remaining: Option<u32>,
    },

    #[cfg(feature = "http")]
    #[cfg_attr(docsrs, doc(cfg(feature = "http")))]
    #[error("API returned HTTP {status} for {url}: {message}")]
    ApiStatus {
        status: u16,
        url: String,
        message: String,
        body: String,
    },

    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[cfg(feature = "profile")]
    #[cfg_attr(docsrs, doc(cfg(feature = "profile")))]
    #[error("base64 decode error: {0}")]
    Base64(#[from] base64::DecodeError),

    #[cfg(feature = "loaders")]
    #[cfg_attr(docsrs, doc(cfg(feature = "loaders")))]
    #[error("XML parse error: {0}")]
    Xml(#[from] quick_xml::DeError),

    #[cfg(feature = "mojang")]
    #[cfg_attr(docsrs, doc(cfg(feature = "mojang")))]
    #[error("XSTS rejected ({:?}, XErr={}): {}", .0.kind, .0.xerr, .0.message)]
    XstsRejected(crate::mojang::XstsError),

    #[cfg(feature = "mojang")]
    #[cfg_attr(docsrs, doc(cfg(feature = "mojang")))]
    #[error("missing Xbox user hash (uhs) in XBL/XSTS DisplayClaims")]
    MissingUserHash,

    #[cfg(feature = "mojang")]
    #[cfg_attr(docsrs, doc(cfg(feature = "mojang")))]
    #[error("Microsoft device code expired before authorization")]
    DeviceCodeExpired,

    #[cfg(feature = "mojang")]
    #[cfg_attr(docsrs, doc(cfg(feature = "mojang")))]
    #[error("Microsoft device code authorization was declined by the user")]
    DeviceCodeDeclined,

    #[cfg(feature = "mojang")]
    #[cfg_attr(docsrs, doc(cfg(feature = "mojang")))]
    #[error("Microsoft account does not own Minecraft: Java Edition")]
    DoesNotOwnMinecraft,

    #[cfg(any(feature = "mojang", feature = "yggdrasil"))]
    #[cfg_attr(docsrs, doc(cfg(any(feature = "mojang", feature = "yggdrasil"))))]
    #[error("profile has no textures property")]
    MissingTexturesProperty,

    #[cfg(feature = "yggdrasil")]
    #[cfg_attr(docsrs, doc(cfg(feature = "yggdrasil")))]
    #[error("Yggdrasil error ({error}): {error_message}")]
    Yggdrasil {
        error: String,
        error_message: String,
        cause: Option<String>,
    },

    #[cfg(feature = "yggdrasil")]
    #[cfg_attr(docsrs, doc(cfg(feature = "yggdrasil")))]
    #[error("invalid X-Authlib-Injector-API-Location header")]
    InvalidAliLocation,

    #[cfg(feature = "yggdrasil-verify")]
    #[cfg_attr(docsrs, doc(cfg(feature = "yggdrasil-verify")))]
    #[error("profile property '{0}' is missing a signature")]
    MissingSignature(String),

    #[cfg(feature = "yggdrasil-verify")]
    #[cfg_attr(docsrs, doc(cfg(feature = "yggdrasil-verify")))]
    #[error("invalid profile signature or public key: {0}")]
    InvalidSignature(String),

    /// Blessing Skin API returned a non-zero error code, or `code == 0` with a missing
    /// expected `data` payload.
    #[cfg(feature = "blessing")]
    #[cfg_attr(docsrs, doc(cfg(feature = "blessing")))]
    #[error("Blessing Skin API returned code {code}: {message}")]
    BlessingApi { code: i32, message: String },
}

impl Error {
    /// Returns the HTTP status code associated with this error, if any.
    ///
    /// Returns `Some(status)` for [`Error::ApiStatus`] and `Some(429)` for
    /// [`Error::RateLimitExceeded`].
    pub fn status_code(&self) -> Option<u16> {
        match self {
            #[cfg(feature = "http")]
            Error::ApiStatus { status, .. } => Some(*status),
            #[cfg(feature = "http")]
            Error::RateLimitExceeded { .. } => Some(429),
            _ => None,
        }
    }

    /// Returns `true` if this error represents an HTTP `404 Not Found` response.
    pub fn is_not_found(&self) -> bool {
        self.status_code() == Some(404)
    }

    /// Returns `true` if this error represents an HTTP `429 Too Many Requests` response.
    pub fn is_rate_limited(&self) -> bool {
        self.status_code() == Some(429)
    }
}

/// Unified result alias for `mcapi`.
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(feature = "http")]
fn format_rate_limit(retry_after_secs: Option<u64>) -> String {
    match retry_after_secs {
        Some(secs) => format!("rate limit exceeded, retry after {secs}s"),
        None => "rate limit exceeded".to_string(),
    }
}
