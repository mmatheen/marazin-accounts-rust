use laravel::prelude::*;

use super::authorize_any;
use crate::actions::payroll::attendance::{self, UnmatchedId};
use crate::models::{Action, Module, User};

/// Fingerprint IDs whose punches belong to nobody yet, so payroll can't see that attendance.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<UnmatchedId>>> {
    authorize_any(&user, Module::Attendance, Action::View).await?;
    Ok(Json(attendance::unmatched_ids().await?))
}
