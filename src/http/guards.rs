use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::model::update;
use laravel::prelude::*;
use sha2::{Digest, Sha256};

use crate::models::{ApiToken, User};

/// Authenticates mobile-app requests by `Authorization: Bearer <token>`.
#[singleton]
pub struct ApiTokens;

impl ApiTokens {
    pub fn hash(token: &str) -> String {
        hex::encode(Sha256::digest(token))
    }
}

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        let Some(mut token) = ApiToken::first_where(ApiToken::token_hash.eq(Self::hash(token))).await? else {
            return Ok(None);
        };

        if token.expires_at.is_some_and(|expires| expires <= laravel::now().into()) {
            return Ok(None);
        }

        update!(token {
            last_used_at: laravel::now()
        })
        .quietly()
        .await?;

        User::find(token.user_id).await
    }
}
