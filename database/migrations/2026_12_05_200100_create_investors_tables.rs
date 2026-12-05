use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("investors", |table| {
            table.id();
            table.string("name");
            table.string("email").nullable();
            table.string("phone").length(20).nullable();
            table.foreign_id("user_id").nullable().unique().constrained().null_on_delete();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("investor_agreements", |table| {
            table.id();
            table.foreign_id("investor_id").constrained().cascade_on_delete();
            table.string("reference").unique();
            table.foreign_id("business_unit_id").constrained();
            table.string("scope_type").length(20);
            table.big_integer("scope_id");
            table.string("scope_name");
            table.decimal("amount", 18, 2);
            table.decimal("profit_share_percent", 7, 4);
            table.date("starts_on");
            table.date("ends_on").nullable();
            table.string("payout_frequency").length(20);
            table.string("profit_basis").length(20);
            table.string("minimum_payout").length(20).default("none");
            table.decimal("minimum_payout_amount", 18, 2).default(0);
            table.boolean("carries_losses_forward").default(true);
            table.timestamps();

            table.index(["scope_type", "scope_id"]);
        })
        .await?;

    tx.schema()
        .create("investor_statements", |table| {
            table.id();
            table.foreign_id("investor_agreement_id").constrained().cascade_on_delete();
            table.date("period");
            table.decimal("revenue", 18, 2).nullable();
            table.decimal("expenses", 18, 2).nullable();
            table.decimal("scope_profit", 18, 2);
            table.decimal("loss_brought_forward", 18, 2);
            table.decimal("profit_base", 18, 2);
            table.decimal("share_amount", 18, 2);
            table.decimal("advance_recovered", 18, 2);
            table.decimal("minimum_top_up", 18, 2);
            table.decimal("payout_due", 18, 2);
            table.decimal("loss_carried_forward", 18, 2);
            table.decimal("advance_outstanding", 18, 2);
            table.timestamps();

            table.unique(["investor_agreement_id", "period"]);
        })
        .await?;

    tx.schema()
        .create("investor_payouts", |table| {
            table.id();
            table.foreign_id("investor_agreement_id").constrained().cascade_on_delete();
            table.date("paid_on");
            table.decimal("amount", 18, 2);
            table.string("reference").nullable();
            table.timestamps();

            table.index(["investor_agreement_id", "paid_on"]);
        })
        .await
}
