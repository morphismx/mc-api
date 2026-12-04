#[cfg(feature = "modrinth-write")]
use serde::Serialize;

#[cfg(feature = "modrinth-write")]
use super::models::ModifyTeamMemberRequest;
use super::models::TeamMember;
#[cfg(feature = "modrinth-write")]
use super::{Authed, check_id_or_slug};
use super::{ModrinthClient, encode_id_or_slug};
use crate::error::Result;

#[cfg(feature = "modrinth-write")]
#[derive(Serialize)]
struct AddTeamMemberBody<'a> {
    user_id: &'a str,
}

impl ModrinthClient {
    /// Lists members of a project's team via `GET /v2/project/{id|slug}/members`.
    pub async fn project_team_members(&self, id_or_slug: &str) -> Result<Vec<TeamMember>> {
        let seg = encode_id_or_slug(id_or_slug)?;
        self.get_json(&format!("/project/{seg}/members")).await
    }

    /// Lists members of a team via `GET /v2/team/{id}/members`.
    pub async fn team_members(&self, team_id: &str) -> Result<Vec<TeamMember>> {
        let seg = encode_id_or_slug(team_id)?;
        self.get_json(&format!("/team/{seg}/members")).await
    }

    /// Batch-fetches members across multiple teams via `GET /v2/teams?ids=[...]`.
    pub async fn teams_members(
        &self,
        team_ids: &[impl AsRef<str>],
    ) -> Result<Vec<Vec<TeamMember>>> {
        self.get_by_ids("/teams", team_ids).await
    }
}

#[cfg(feature = "modrinth-write")]
#[cfg_attr(docsrs, doc(cfg(feature = "modrinth-write")))]
impl<'a> Authed<'a> {
    /// Adds/invites a user to a team via `POST /v2/team/{id}/members`.
    pub async fn add_team_member(&self, team_id: &str, user_id: &str) -> Result<()> {
        let team_seg = encode_id_or_slug(team_id)?;
        check_id_or_slug(user_id)?;
        self.post_authed_empty(
            &format!("/team/{team_seg}/members"),
            &AddTeamMemberBody { user_id },
        )
        .await
    }

    /// Accepts a team invite via `POST /v2/team/{id}/join`.
    pub async fn join_team(&self, team_id: &str) -> Result<()> {
        let team_seg = encode_id_or_slug(team_id)?;
        self.post_authed_no_body(&format!("/team/{team_seg}/join"))
            .await
    }

    /// Modifies a team member's role/permissions via `PATCH /v2/team/{id}/members/{id|username}`.
    pub async fn modify_team_member(
        &self,
        team_id: &str,
        id_or_username: &str,
        req: &ModifyTeamMemberRequest,
    ) -> Result<()> {
        let team_seg = encode_id_or_slug(team_id)?;
        let user_seg = encode_id_or_slug(id_or_username)?;
        self.patch_authed_json(&format!("/team/{team_seg}/members/{user_seg}"), req)
            .await
    }

    /// Removes a member from a team via `DELETE /v2/team/{id}/members/{id|username}`.
    pub async fn remove_team_member(&self, team_id: &str, id_or_username: &str) -> Result<()> {
        let team_seg = encode_id_or_slug(team_id)?;
        let user_seg = encode_id_or_slug(id_or_username)?;
        self.delete_authed(&format!("/team/{team_seg}/members/{user_seg}"))
            .await
    }

    /// Transfers project ownership to a team member via `POST /v2/team/{id}/owner`.
    pub async fn transfer_team_ownership(&self, team_id: &str, user_id: &str) -> Result<()> {
        let team_seg = encode_id_or_slug(team_id)?;
        check_id_or_slug(user_id)?;
        self.post_authed_empty(
            &format!("/team/{team_seg}/owner"),
            &AddTeamMemberBody { user_id },
        )
        .await
    }
}
