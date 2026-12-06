use laravel::prelude::*;

use crate::access;
use crate::models::User;

const SESSION_KEY: &str = "selected_unit";

#[laravel::input]
#[validate(authenticated)]
pub struct UnitChoice {
    business_unit_id: Option<u64>,
}

/// Switches the web app between one business unit's books and the company view (`null`).
pub async fn update(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(choice): Valid<UnitChoice>,
) -> laravel::Result<Redirect> {
    if let Some(unit) = choice.business_unit_id {
        let workspace = access::workspace(&user).await?;
        laravel::abort_unless(workspace.units.includes(unit), 403)?;
    }

    session.put(SESSION_KEY, choice.business_unit_id);

    Ok(Redirect::back())
}

/// The unit chosen in the switcher, or `None` for every unit the user can see. Screens use this to
/// scope their lists; it is a view preference, so still check permissions with `crate::access`.
pub fn current(session: &Session) -> Option<u64> {
    session.get::<Option<u64>>(SESSION_KEY).flatten()
}
