use laravel::db;
use laravel::prelude::*;

use super::authorize;
use super::students::{NewStudent, create_student};
use crate::models::academy::Student;
use crate::models::{Action, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StudentImport {
    #[validate(required, min_items(1), max_items(1000))]
    students: Vec<ImportedStudent>,
}

#[laravel::input]
pub struct ImportedStudent {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(starts_with("+"), max_length(20))]
    phone: Option<String>,
    #[validate(email)]
    email: Option<String>,
    #[validate(max_length(20))]
    nic: Option<String>,
    #[validate(max_length(100))]
    ims_id: Option<String>,
}

/// Imports students in one go, all or nothing. A student whose IMS id is already known is skipped,
/// so the same file can be sent twice; later the IMS sync uses the same key (spec 5.1).
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StudentImport>,
) -> laravel::Result<(StatusCode, Json<Vec<Student>>)> {
    authorize(&user, Action::Create).await?;

    let created = db::transaction(async |_| {
        let mut created = Vec::new();

        for row in &input.students {
            if let Some(ims_id) = &row.ims_id
                && Student::query().filter(Student::ims_id.eq(ims_id)).exists().await?
            {
                continue;
            }

            created.push(
                create_student(NewStudent {
                    name: row.name.clone(),
                    phone: row.phone.clone(),
                    email: row.email.clone(),
                    nic: row.nic.clone(),
                    email_receipts: false,
                    ims_id: row.ims_id.clone(),
                })
                .await?,
            );
        }

        Ok(created)
    })
    .await?;

    Ok((StatusCode::CREATED, Json(created)))
}
