use serde::{Deserialize, Serialize};

/// Official CurseForge game ID for Minecraft.
pub const MINECRAFT_GAME_ID: u32 = 432;

/// Standard CurseForge `{ "data": T }` response envelope.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DataEnvelope<T> {
    pub data: T,
}

/// Paginated CurseForge `{ "data": Vec<T>, "pagination": Pagination }` response envelope.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PaginatedData<T> {
    pub data: Vec<T>,
    pub pagination: Pagination,
}

/// Pagination metadata returned by CurseForge search and list endpoints.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Pagination {
    pub index: u32,
    pub page_size: u32,
    pub result_count: u32,
    pub total_count: u64,
}

/// Sort direction parameter used across CurseForge search endpoints.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
pub enum SortOrder {
    #[serde(rename = "asc")]
    Ascending,
    #[default]
    #[serde(rename = "desc")]
    Descending,
}

impl SortOrder {
    /// Returns the query parameter string (`"asc"` or `"desc"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            SortOrder::Ascending => "asc",
            SortOrder::Descending => "desc",
        }
    }
}

/// Defines a forward-compatible integer enum backed by `u8` with an `Unknown(u8)` fallback.
macro_rules! define_u8_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $($variant:ident = $val:expr),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
        $vis enum $name {
            $($variant,)+
            Unknown(u8),
        }

        impl From<u8> for $name {
            fn from(value: u8) -> Self {
                match value {
                    $($val => Self::$variant,)+
                    other => Self::Unknown(other),
                }
            }
        }

        impl From<$name> for u8 {
            fn from(value: $name) -> Self {
                match value {
                    $($name::$variant => $val,)+
                    $name::Unknown(other) => other,
                }
            }
        }

        impl ::serde::Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: ::serde::Serializer,
            {
                serializer.serialize_u8(u8::from(*self))
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: ::serde::Deserializer<'de>,
            {
                u8::deserialize(deserializer).map(Self::from)
            }
        }
    };
}

pub(crate) use define_u8_enum;
