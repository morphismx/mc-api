use serde::{Deserialize, Serialize};

use super::user::User;

/// Member entry belonging to a Modrinth project team.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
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
#[non_exhaustive]
#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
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

#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
impl ModifyTeamMemberRequest {
    /// Creates an empty [`ModifyTeamMemberRequest`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Updates the member's role label (e.g. `"Maintainer"`).
    #[must_use]
    pub fn role(mut self, role: impl Into<String>) -> Self {
        self.role = Some(role.into());
        self
    }

    /// Updates the member's bitfield permissions.
    #[must_use]
    pub fn permissions(mut self, permissions: u64) -> Self {
        self.permissions = Some(permissions);
        self
    }

    /// Updates the member's revenue payout split percentage.
    #[must_use]
    pub fn payouts_split(mut self, payouts_split: i32) -> Self {
        self.payouts_split = Some(payouts_split);
        self
    }

    /// Updates the display ordering index for the member on the project page.
    #[must_use]
    pub fn ordering(mut self, ordering: i32) -> Self {
        self.ordering = Some(ordering);
        self
    }
}
