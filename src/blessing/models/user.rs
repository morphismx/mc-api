use serde::{Deserialize, Serialize};

/// Account permission level in Blessing Skin.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum UserPermission {
    Banned,
    Normal,
    Admin,
    SuperAdmin,
    Unknown(i8),
}

impl From<i8> for UserPermission {
    fn from(value: i8) -> Self {
        match value {
            -1 => Self::Banned,
            0 => Self::Normal,
            1 => Self::Admin,
            2 => Self::SuperAdmin,
            other => Self::Unknown(other),
        }
    }
}

impl From<UserPermission> for i8 {
    fn from(value: UserPermission) -> Self {
        match value {
            UserPermission::Banned => -1,
            UserPermission::Normal => 0,
            UserPermission::Admin => 1,
            UserPermission::SuperAdmin => 2,
            UserPermission::Unknown(other) => other,
        }
    }
}

impl Serialize for UserPermission {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_i8(i8::from(*self))
    }
}

impl<'de> Deserialize<'de> for UserPermission {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        i8::deserialize(deserializer).map(Self::from)
    }
}

/// Token response returned inside `POST /api/auth/login`.
#[derive(Clone, Eq, PartialEq, Deserialize, Serialize)]
pub struct LoginResponse {
    pub token: String,
}

crate::util::impl_redacted_debug!(LoginResponse {
    ;
    redacted: token,
});

/// User account details returned by `GET /api/user`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct User {
    pub uid: u64,
    pub email: String,
    pub nickname: String,
    #[serde(default)]
    pub avatar: Option<u64>,
    pub score: i64,
    pub permission: UserPermission,
    #[serde(default)]
    pub verified: Option<bool>,
    #[serde(default)]
    pub last_sign_at: Option<String>,
    #[serde(default)]
    pub register_at: Option<String>,
}

/// Daily sign-in reward response returned by `POST /api/user/sign`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct SignInResult {
    pub score: i64,
    #[serde(default)]
    pub remaining_time: Option<i64>,
}

/// Player character entry belonging to a Blessing Skin account (`/api/players`).
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct Player {
    pub pid: u64,
    pub uid: u64,
    pub name: String,
    #[serde(default)]
    pub tid_skin: u64,
    #[serde(default)]
    pub tid_cape: u64,
    #[serde(default)]
    pub last_modified: Option<String>,
}
