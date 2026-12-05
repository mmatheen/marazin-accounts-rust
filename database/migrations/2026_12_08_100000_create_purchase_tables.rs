use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("vendors", |table| {
            table.id();
            table.string("name");
            table.string("email").nullable();
            table.string("phone").nullable();
            table.text("address").nullable();
            table.integer("credit_days").default(30);
            table.char("currency").length(3).default("LKR");
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("bills", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.foreign_id("location_id").constrained();
            table.foreign_id("vendor_id").nullable().constrained();
            table.enumeration("kind", ["bill", "expense"]);
            table.string("number").nullable().unique();
            table.string("vendor_reference").nullable();
            table.date("bill_date");
            table.date("due_on");
            table.enumeration(
                "status",
                ["draft", "pending_approval", "open", "partially_paid", "paid", "void", "rejected"],
            );
            table.char("currency").length(3).default("LKR");
            table.decimal("exchange_rate", 18, 6).nullable();
            table.big_integer("total_cents").default(0);
            table.big_integer("foreign_total_cents").nullable();
            table.big_integer("paid_cents").default(0);
            table.big_integer("credited_cents").default(0);
            table.foreign_id("paid_from_account_id").nullable().references("accounts");
            table.foreign_id("journal_entry_id").nullable().constrained();
            table.string("attachment_path").nullable();
            table.text("notes").nullable();
            table.foreign_id("created_by_id").nullable().references("users");
            table.timestamps();

            table.index(["vendor_id", "bill_date"]);
        })
        .await?;

    tx.schema()
        .create("bill_lines", |table| {
            table.id();
            table.foreign_id("bill_id").constrained().cascade_on_delete();
            table.foreign_id("business_unit_id").constrained();
            table.foreign_id("account_id").constrained();
            table.foreign_id("cost_centre_id").nullable().constrained();
            table.string("description");
            table.big_integer("amount_cents");
            table.big_integer("foreign_amount_cents").nullable();
            table.timestamps();

            table.check("bill_lines_amount_check", col("amount_cents").gt(0));
        })
        .await?;

    tx.schema()
        .create("vendor_payments", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.foreign_id("location_id").constrained();
            table.foreign_id("vendor_id").constrained();
            table.foreign_id("account_id").constrained();
            table.string("number").unique();
            table.date("paid_on");
            table.big_integer("amount_cents");
            table.string("method");
            table.string("reference").nullable();
            table.foreign_id("created_by_id").nullable().references("users");
            table.timestamps();

            table.check("vendor_payments_amount_check", col("amount_cents").gt(0));
        })
        .await?;

    tx.schema()
        .create("vendor_payment_allocations", |table| {
            table.id();
            table.foreign_id("vendor_payment_id").constrained().cascade_on_delete();
            table.foreign_id("bill_id").constrained();
            table.big_integer("amount_cents");
            table.timestamps();

            table.check("vendor_payment_allocations_amount_check", col("amount_cents").gt(0));
        })
        .await?;

    tx.schema()
        .create("vendor_credits", |table| {
            table.id();
            table.foreign_id("bill_id").constrained();
            table.string("number").unique();
            table.date("issued_on");
            table.big_integer("amount_cents");
            table.text("reason");
            table.foreign_id("created_by_id").nullable().references("users");
            table.timestamps();

            table.check("vendor_credits_amount_check", col("amount_cents").gt(0));
        })
        .await
}
