use serde::Serialize;

use super::Authed;
use super::models::{BlessingUser, SignInResult};
use crate::error::Result;

#[derive(Serialize)]
struct EmptyBody {}

impl<'a> Authed<'a> {
    /// Logs out and revokes the active token via `POST /api/auth/logout`.
    pub async fn logout(&self) -> Result<()> {
        self.post_unit("/auth/logout", &EmptyBody {}).await
    }

    /// Fetches the authenticated user's profile via `GET /api/user`.
    pub async fn current_user(&self) -> Result<BlessingUser> {
        self.get_envelope("/user").await
    }

    /// Performs the daily check-in reward via `POST /api/user/sign`.
    pub async fn daily_sign_in(&self) -> Result<SignInResult> {
        self.post_envelope("/user/sign", &EmptyBody {}).await
    }
}
