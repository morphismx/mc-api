#![cfg_attr(docsrs, feature(doc_cfg))]
//! Unified async Rust client for the Minecraft ecosystem.
//!
//! All HTTP platform clients can share a single `Arc`-backed [`HttpCore`] (and its connection
//! pool, [`Mirror`] routing, and [`ResiliencePolicy`]) either directly via `::from_http(http)`
//! or through the lightweight [`McApi`] entry point.
//!
//! Enable only the modules you need via Cargo features (`mojang`, `modrinth`, `modrinth-write`,
//! `curseforge`, `curseforge-cdn-fallback`, `yggdrasil`, `yggdrasil-authlib`,
//! `yggdrasil-verify`, `blessing`, `loaders`, `bmclapi`, `java`, `stream`, `tracing`) or keep
//! the default `full` feature set. When any HTTP feature is enabled, select exactly one TLS
//! backend: `tls-aws-lc` (default), `tls-native`, `tls-native-vendored`, or
//! `tls-rustls-no-provider`.

pub mod error;
#[cfg(feature = "http")]
#[cfg_attr(docsrs, doc(cfg(feature = "http")))]
pub mod http;
#[cfg(feature = "http")]
#[cfg_attr(docsrs, doc(cfg(feature = "http")))]
pub mod mirror;
#[cfg(feature = "profile")]
#[cfg_attr(docsrs, doc(cfg(feature = "profile")))]
pub mod profile;
#[cfg(feature = "http")]
pub(crate) mod util;
pub mod uuid;

#[cfg(feature = "curseforge")]
#[cfg_attr(docsrs, doc(cfg(feature = "curseforge")))]
pub mod curseforge;

#[cfg(feature = "modrinth")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth")))]
pub mod modrinth;

#[cfg(feature = "mojang")]
#[cfg_attr(docsrs, doc(cfg(feature = "mojang")))]
pub mod mojang;

#[cfg(feature = "yggdrasil")]
#[cfg_attr(docsrs, doc(cfg(feature = "yggdrasil")))]
pub mod yggdrasil;

#[cfg(feature = "blessing")]
#[cfg_attr(docsrs, doc(cfg(feature = "blessing")))]
pub mod blessing;

#[cfg(feature = "loaders")]
#[cfg_attr(docsrs, doc(cfg(feature = "loaders")))]
pub mod loaders;

#[cfg(feature = "bmclapi")]
#[cfg_attr(docsrs, doc(cfg(feature = "bmclapi")))]
pub mod bmclapi;

#[cfg(feature = "java")]
#[cfg_attr(docsrs, doc(cfg(feature = "java")))]
pub mod java;

pub use error::{Error, Result};
#[cfg(feature = "http")]
#[cfg_attr(docsrs, doc(cfg(feature = "http")))]
pub use http::{HttpCore, HttpCoreBuilder, ResiliencePolicy};
#[cfg(feature = "http")]
#[cfg_attr(docsrs, doc(cfg(feature = "http")))]
pub use mirror::{Mirror, RewriteRule};
pub use uuid::McUuid;

/// Lightweight shared entry point holding a single [`HttpCore`] (one `reqwest::Client`
/// connection pool, [`Mirror`], and [`ResiliencePolicy`]) and vending zero-cost platform clients.
#[cfg(feature = "http")]
#[cfg_attr(docsrs, doc(cfg(feature = "http")))]
#[derive(Clone, Debug)]
pub struct McApi {
    http: HttpCore,
}

#[cfg(feature = "http")]
impl McApi {
    pub fn new() -> Result<Self> {
        Ok(Self {
            http: HttpCore::new()?,
        })
    }

    pub const fn from_http(http: HttpCore) -> Self {
        Self { http }
    }

    pub fn http(&self) -> &HttpCore {
        &self.http
    }

    #[cfg(feature = "mojang")]
    #[cfg_attr(docsrs, doc(cfg(feature = "mojang")))]
    pub fn mojang(&self) -> mojang::MojangClient {
        mojang::MojangClient::from_http(self.http.clone())
    }

    #[cfg(feature = "modrinth")]
    #[cfg_attr(docsrs, doc(cfg(feature = "modrinth")))]
    pub fn modrinth(&self) -> modrinth::ModrinthClient {
        modrinth::ModrinthClient::from_http(self.http.clone())
    }

    /// Returns a [`curseforge::CurseForgeClient`] sharing this instance's [`HttpCore`].
    ///
    /// - When `api_key` is `Some(key)` (non-blank), attaches `x-api-key` only for direct
    ///   unrewritten requests (never forwarded to third-party mirrors).
    /// - When `api_key` is `None` (or blank) and the active [`Mirror`] rewrites
    ///   `https://api.curseforge.com`, constructs a keyless mirror client (skipping official
    ///   fallback).
    /// - Otherwise returns [`Error::InvalidInput`].
    #[cfg(feature = "curseforge")]
    #[cfg_attr(docsrs, doc(cfg(feature = "curseforge")))]
    pub fn curseforge(&self, api_key: Option<&str>) -> Result<curseforge::CurseForgeClient> {
        curseforge::CurseForgeClient::from_http(self.http.clone(), api_key)
    }

    #[cfg(feature = "yggdrasil")]
    #[cfg_attr(docsrs, doc(cfg(feature = "yggdrasil")))]
    pub fn yggdrasil(&self, api_root: impl Into<String>) -> Result<yggdrasil::YggdrasilClient> {
        yggdrasil::YggdrasilClient::from_http(self.http.clone(), api_root)
    }

    #[cfg(feature = "yggdrasil-authlib")]
    #[cfg_attr(docsrs, doc(cfg(feature = "yggdrasil-authlib")))]
    pub fn authlib_injector(&self) -> yggdrasil::authlib_injector::AuthlibInjectorClient {
        yggdrasil::authlib_injector::AuthlibInjectorClient::from_http(self.http.clone())
    }

    #[cfg(feature = "blessing")]
    #[cfg_attr(docsrs, doc(cfg(feature = "blessing")))]
    pub fn blessing(&self, site_url: impl Into<String>) -> Result<blessing::BlessingClient> {
        blessing::BlessingClient::from_http(self.http.clone(), site_url)
    }

    #[cfg(feature = "loaders")]
    #[cfg_attr(docsrs, doc(cfg(feature = "loaders")))]
    pub fn loaders(&self) -> loaders::LoadersClient {
        loaders::LoadersClient::from_http(self.http.clone())
    }

    #[cfg(feature = "bmclapi")]
    #[cfg_attr(docsrs, doc(cfg(feature = "bmclapi")))]
    pub fn bmclapi(&self) -> bmclapi::BmclapiClient {
        bmclapi::BmclapiClient::from_http(self.http.clone())
    }

    #[cfg(feature = "java")]
    #[cfg_attr(docsrs, doc(cfg(feature = "java")))]
    pub fn java(&self) -> java::JavaClient {
        java::JavaClient::from_http(self.http.clone())
    }
}

#[cfg(feature = "http")]
impl From<HttpCore> for McApi {
    fn from(http: HttpCore) -> Self {
        Self { http }
    }
}
