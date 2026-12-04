//! Data models for Yggdrasil authentication, server metadata, and player profiles.

/// Authentication request and response models (`/authserver/*`).
pub mod auth;
/// Server root metadata models (`GET /`).
pub mod meta;
/// Player profile, UUID lookup, and skin model types.
pub mod profile;

pub use auth::{
    Agent, AuthenticateRequest, AuthenticateResponse, RefreshRequest, RefreshResponse,
    SignoutRequest, TokenPairRequest, UserObject, UserProperty,
};
pub use meta::{MetaInfo, MetaLinks, MetadataDocument, ServerMetadata};
pub use profile::{
    GameProfile, NameUuidEntry, ProfileProperty, SkinModel, TextureEntry, TextureMetadata,
    TextureType, TexturesPayload,
};
