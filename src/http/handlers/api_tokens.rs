use laravel::hash::{self, Password};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::audit::{self, Entry};
use crate::http::guards::ApiTokens;
use crate::models::{ApiToken, User};

#[laravel::input]
#[validate(anyone)]
pub struct IssueToken {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[validate(required, max_length(100))]
    device_name: String,
}

/// Exchanges the user's email and password for a bearer token for the mobile app.
pub async fn store(Valid(form): Valid<IssueToken>) -> laravel::Result<(StatusCode, Json<Value>)> {
    let user = User::first_where(User::email.eq(&form.email)).await?;

    let Some(user) = user else {
        laravel::validation::invalid!(email => "These credentials do not match our records.");
    };

    if !hash::check(&form.password, &user.password).await {
        laravel::validation::invalid!(email => "These credentials do not match our records.");
    }

    let plain = laravel::str::random(48);

    let token = create!(ApiToken {
        user_id: user.id,
        name: &form.device_name,
        token_hash: ApiTokens::hash(&plain),
    })
    .await?;

    audit::record(Some(&user), Entry::new("auth.token_issued", "api_token", token.id)).await?;

    Ok((StatusCode::CREATED, Json(json!({ "token": plain, "user": user }))))
}

pub async fn me(Authenticated(user): Authenticated<User>) -> Json<User> {
    Json(user)
}
