use laravel::hash::Password;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::audit::{self, Entry};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// Changes the signed-in user's own password.
pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdatePassword>,
) -> laravel::Result<Redirect> {
    update!(user {
        password: &input.password
    })
    .await?;
    audit::record(Some(&user), Entry::new("user.password_changed", "user", user.id)).await?;
    inertia::flash("toast", "Password changed.")?;

    Ok(Redirect::back())
}
