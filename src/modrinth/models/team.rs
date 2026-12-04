use serde::{Deserialize, Serialize};

use super::user::User;

/// Member entry belonging to a Modrinth project team.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TeamMember {
    pub team_id: String,
    pub user: User,
    pub role: String,
    #[serde(default)]
    pub permissions: Option<u64>,
    pub accepted: bool,
    #[serde(default)]
    pub payouts_split: Option<i32>,
    #[serde(default)]
    pub ordering: Option<i32>,
}

/// Patch payload for `PATCH /v2/team/{id}/members/{id|username}`.
#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
#[derive(Clone, Debug, Default, Serialize)]
pub struct ModifyTeamMemberRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payouts_split: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ordering: Option<i32>,
}
