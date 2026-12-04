use serde::{Deserialize, Serialize};

fn default_none<T>() -> Option<T> {
    None
}

fn default_empty_vec<T>() -> Vec<T> {
    Vec::new()
}

/// Standard Blessing Skin v6 JSON response envelope.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BlessingEnvelope<T> {
    pub code: i32,
    #[serde(default)]
    pub message: String,
    #[serde(default = "default_none")]
    pub data: Option<T>,
}

/// Laravel-style paginated list returned by Blessing Skin list endpoints.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PaginatedList<T> {
    #[serde(default)]
    pub current_page: u32,
    #[serde(default)]
    pub last_page: u32,
    #[serde(default)]
    pub per_page: u32,
    #[serde(default)]
    pub total: u64,
    #[serde(default = "default_empty_vec")]
    pub data: Vec<T>,
}
