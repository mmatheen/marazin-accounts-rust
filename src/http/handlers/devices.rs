use laravel::http::NoContent;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Device, Platform, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewDevice {
    #[validate(required)]
    platform: Platform,
    #[validate(required, max_length(512))]
    push_token: String,
}

/// Registers the phone the mobile app runs on for push notifications. A token moves
/// to whoever signed in on that phone last.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewDevice>,
) -> laravel::Result<NoContent> {
    Device::update_or_create(
        Device::push_token.eq(&input.push_token),
        create!(Device {
            user_id: user.id,
            platform: input.platform,
            ..
        }),
    )
    .await?;

    Ok(NoContent)
}

#[laravel::input]
#[validate(authenticated)]
pub struct ForgetDevice {
    #[validate(required)]
    push_token: String,
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ForgetDevice>,
) -> laravel::Result<NoContent> {
    Device::query()
        .filter(Device::user_id.eq(user.id) & Device::push_token.eq(&input.push_token))
        .delete()
        .await?;

    Ok(NoContent)
}
