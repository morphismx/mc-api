//! Blessing Skin and CustomSkinLoader data models.

/// Common pagination and API envelope types.
pub mod common;
/// CustomSkinLoader profile models.
pub mod csl;
/// Skin library, closet, and texture upload models.
pub mod skinlib;
/// User account and player character models.
pub mod user;

pub(crate) use common::BlessingEnvelope;
pub use common::PaginatedList;
pub use csl::CslProfile;
pub use skinlib::{
    ClosetCategory, ClosetItem, ClosetQuery, SkinlibFilter, SkinlibItem, SkinlibQuery, SkinlibSort,
    TextureDetail, TextureModel, TextureSlot, UploadTextureRequest, UploadedTexture,
};
pub use user::{LoginResponse, Player, SignInResult, User, UserPermission};
