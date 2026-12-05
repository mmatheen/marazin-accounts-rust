use laravel::db::seeder;
use laravel::model::create;

use crate::models::{BusinessUnit, Location};

/// The two business units and their current locations (spec section 2).
#[seeder]
pub async fn organisation() -> laravel::Result<()> {
    let academy = BusinessUnit::first_or_create(
        BusinessUnit::code.eq("MA"),
        create!(BusinessUnit {
            name: "Marazin Academy",
            ..
        }),
    )
    .await?;

    BusinessUnit::first_or_create(
        BusinessUnit::code.eq("SW"),
        create!(BusinessUnit {
            name: "Software & Marketing Unit",
            ..
        }),
    )
    .await?;

    // Guess: both current locations belong to the Academy; the Software unit has none yet.
    for name in ["Kalmunai onsite", "Online"] {
        Location::first_or_create(
            Location::name.eq(name) & Location::business_unit_id.eq(academy.id),
            create!(Location { .. }),
        )
        .await?;
    }

    Ok(())
}
