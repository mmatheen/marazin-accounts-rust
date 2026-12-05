use laravel::http::{Created, UploadedFile};
use laravel::prelude::*;

use super::authorize_any;
use crate::actions::payroll::attendance;
use crate::models::payroll::AttendanceImport;
use crate::models::{Action, Module, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewImport {
    #[validate(required, extensions("dat", "txt", "csv"), max_kilobytes(10240))]
    pub file: UploadedFile,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<AttendanceImport>>> {
    authorize_any(&user, Module::Attendance, Action::View).await?;
    Ok(Json(
        AttendanceImport::query()
            .latest(AttendanceImport::id)
            .limit(50)
            .get()
            .await?,
    ))
}

/// Uploads the fingerprint machine's USB export. Device user IDs that no employee is mapped to are listed on the import.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewImport>,
) -> laravel::Result<Created<AttendanceImport>> {
    authorize_any(&user, Module::Attendance, Action::Create).await?;
    let bytes = input.file.bytes().await?;
    let contents = String::from_utf8_lossy(&bytes);
    let import = attendance::import(input.file.client_name(), &contents, &user).await?;
    Ok(Created(import))
}
