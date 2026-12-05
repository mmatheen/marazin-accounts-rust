use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("name").unique();
            table.text("description").nullable();
            table.boolean("is_super_admin").default(false);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("role_permissions", |table| {
            table.id();
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.string("module").length(50);
            table.string("action").length(20);
            table.timestamps();

            table.unique(["role_id", "module", "action"]);
        })
        .await?;

    // A user can hold a different role in each business unit. A null unit means every unit;
    // location narrows the assignment further.
    tx.schema()
        .create("role_assignments", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.foreign_id("business_unit_id").nullable().constrained();
            table.foreign_id("location_id").nullable().constrained();
            table.timestamps();

            table.index(["user_id", "business_unit_id"]);
        })
        .await
}
