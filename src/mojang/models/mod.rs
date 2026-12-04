//! Data models for Microsoft authentication, Mojang public lookups, Minecraft Services,
//! Piston Meta manifests, and Minecraft Launcher Content.

/// Microsoft OAuth2, PKCE, Xbox Live, XSTS, and Minecraft login models.
pub mod auth;
/// Minecraft Launcher Content (news and Java patch notes) models.
pub mod content;
/// Piston Meta version manifests, libraries, arguments, and asset index models.
pub mod piston;
/// Public Mojang session profile, UUID lookup, and public key models.
pub mod public;
/// Authenticated Minecraft Services profile, entitlements, attributes, and certificates models.
pub mod services;

pub use auth::{
    DeviceCodePollStatus, DeviceCodeResponse, MinecraftAuthResponse, MinecraftLoginSession,
    MsOAuthTokenResponse, PkcePair, XboxLiveToken, XstsToken,
};
pub use content::{
    ContentImage, ImageDimensions, JavaPatchNoteDetail, JavaPatchNoteSummary, JavaPatchNotes,
    LauncherNews, LauncherNewsEntry,
};
pub use piston::{
    ArgumentItem, ArgumentValue, Arguments, AssetIndex, AssetIndexReference, AssetObject,
    DownloadArtifact, GameVersionMetadata, JavaVersionSpec, Library, LibraryClassifiers,
    LibraryDownloads, LibraryExtract, LoggingClientSpec, LoggingFileArtifact, LoggingSpec, OsRule,
    ReleaseType, Rule, RuleAction, VersionDownloads, VersionManifestEntry, VersionManifestLatest,
    VersionManifestV2,
};
pub use public::{
    NameUuidEntry, ProfileProperty, PublicKeyItem, PublicKeysResponse, SessionProfile,
    TextureEntry, TextureMetadata, TextureType, TexturesPayload,
};
pub use services::{
    BanScope, BanStatus, Blocklist, CapeInfo, EntitlementItem, EntitlementsResponse, KeyPairPem,
    MinecraftProfile, NameAvailability, NameAvailabilityStatus, NameChangeInfo, PlayerAttributes,
    PlayerCertificates, PlayerPrivileges, PrivilegeToggle, ProfanityFilterPreferences, SkinInfo,
    SkinVariant, TextureState, UpdatePlayerAttributesRequest,
};
