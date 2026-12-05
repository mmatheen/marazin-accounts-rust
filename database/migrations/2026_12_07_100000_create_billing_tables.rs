use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("clients", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.string("name");
            table.string("email").nullable();
            table.string("phone").nullable();
            table.text("address").nullable();
            table.integer("credit_days").default(30);
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("client_contacts", |table| {
            table.id();
            table.foreign_id("client_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("email").nullable();
            table.string("phone").nullable();
            table.string("role").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("projects", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.foreign_id("client_id").nullable().constrained();
            table.foreign_id("cost_centre_id").nullable().constrained();
            table.string("name");
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("quotations", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.foreign_id("client_id").constrained();
            table.string("number").unique();
            table.date("issued_on");
            table.date("valid_until").nullable();
            table.enumeration(
                "status",
                ["draft", "pending_approval", "approved", "rejected", "converted"],
            );
            table.string("project_name").nullable();
            table.text("notes").nullable();
            table.big_integer("discount_cents").default(0);
            table.big_integer("total_cents").default(0);
            table.foreign_id("created_by_id").nullable().references("users");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("quotation_lines", |table| {
            table.id();
            table.foreign_id("quotation_id").constrained().cascade_on_delete();
            table.string("description");
            table.decimal("quantity", 12, 3);
            table.big_integer("unit_price_cents");
            table.big_integer("amount_cents");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("recurring_invoices", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.foreign_id("location_id").constrained();
            table.foreign_id("client_id").constrained();
            table.foreign_id("project_id").nullable().constrained();
            table.string("name");
            table.enumeration("frequency", ["monthly", "quarterly", "yearly"]);
            table.date("next_run_on");
            table.date("ends_on").nullable();
            table.boolean("auto_issue").default(false);
            table.jsonb("lines");
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("invoices", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.foreign_id("location_id").constrained();
            table.foreign_id("client_id").constrained();
            table.foreign_id("project_id").nullable().constrained();
            table.foreign_id("quotation_id").nullable().constrained();
            table.foreign_id("recurring_invoice_id").nullable().constrained();
            table.string("number").nullable().unique();
            table.enumeration(
                "invoice_type",
                ["milestone", "licence", "advance", "retainer", "reseller", "recurring", "service"],
            );
            table.enumeration("status", ["draft", "issued", "partially_paid", "paid", "void"]);
            table.date("issued_on");
            table.date("due_on");
            table.big_integer("discount_cents").default(0);
            table.big_integer("total_cents").default(0);
            table.big_integer("paid_cents").default(0);
            table.big_integer("credited_cents").default(0);
            table.big_integer("refunded_cents").default(0);
            table.text("notes").nullable();
            table.foreign_id("journal_entry_id").nullable().constrained();
            table.timestamp("reminded_at").nullable();
            table.foreign_id("created_by_id").nullable().references("users");
            table.timestamps();

            table.index(["client_id", "issued_on"]);
        })
        .await?;

    tx.schema()
        .create("invoice_lines", |table| {
            table.id();
            table.foreign_id("invoice_id").constrained().cascade_on_delete();
            table.foreign_id("account_id").nullable().constrained();
            table.string("description");
            table.decimal("quantity", 12, 3);
            table.big_integer("unit_price_cents");
            table.big_integer("amount_cents");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("client_payments", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.foreign_id("location_id").constrained();
            table.foreign_id("client_id").constrained();
            table.foreign_id("account_id").constrained();
            table.string("number").unique();
            table.date("received_on");
            table.big_integer("amount_cents");
            table.string("method");
            table.string("reference").nullable();
            table.foreign_id("created_by_id").nullable().references("users");
            table.timestamps();

            table.check("client_payments_amount_check", col("amount_cents").gt(0));
        })
        .await?;

    tx.schema()
        .create("client_payment_allocations", |table| {
            table.id();
            table.foreign_id("client_payment_id").constrained().cascade_on_delete();
            table.foreign_id("invoice_id").constrained();
            table.big_integer("amount_cents");
            table.timestamps();

            table.check("client_payment_allocations_amount_check", col("amount_cents").gt(0));
        })
        .await?;

    tx.schema()
        .create("credit_notes", |table| {
            table.id();
            table.foreign_id("invoice_id").constrained();
            table.string("number").unique();
            table.date("issued_on");
            table.big_integer("amount_cents");
            table.text("reason");
            table.foreign_id("created_by_id").nullable().references("users");
            table.timestamps();

            table.check("credit_notes_amount_check", col("amount_cents").gt(0));
        })
        .await?;

    tx.schema()
        .create("client_refunds", |table| {
            table.id();
            table.foreign_id("invoice_id").constrained();
            table.foreign_id("account_id").constrained();
            table.date("paid_on");
            table.big_integer("amount_cents");
            table.text("reason");
            table.enumeration("status", ["requested", "paid", "rejected"]);
            table.foreign_id("created_by_id").nullable().references("users");
            table.timestamps();

            table.check("client_refunds_amount_check", col("amount_cents").gt(0));
        })
        .await
}
