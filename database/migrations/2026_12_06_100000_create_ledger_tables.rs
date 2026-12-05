use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("cost_centres", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.string("kind");
            table.string("name");
            table.string("reference_type").nullable();
            table.big_integer("reference_id").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();

            table.unique(["business_unit_id", "reference_type", "reference_id"]);
        })
        .await?;

    tx.schema()
        .create("accounts", |table| {
            table.id();
            table.string("code").unique();
            table.string("name");
            table.enumeration("account_type", ["asset", "liability", "equity", "income", "expense"]);
            table.foreign_id("parent_id").nullable().references("accounts");
            table.foreign_id("business_unit_id").nullable().references("business_units");
            table.boolean("is_inter_unit").default(false);
            table.boolean("is_active").default(true);
            table.text("description").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("ledger_account_mappings", |table| {
            table.id();
            table.string("key");
            table.foreign_id("business_unit_id").nullable().references("business_units");
            table.foreign_id("account_id").constrained();
            table.timestamps();

            table.unique(["key", "business_unit_id"]);
        })
        .await?;

    tx.schema()
        .create("ledger_periods", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.date("starts_on");
            table.timestamp("closed_at").nullable();
            table.foreign_id("closed_by_id").nullable().references("users");
            table.timestamps();

            table.unique(["business_unit_id", "starts_on"]);
        })
        .await?;

    tx.schema()
        .create("number_series", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.string("kind");
            table.string("prefix");
            table.big_integer("next_number").default(1);
            table.timestamps();

            table.unique(["business_unit_id", "kind"]);
        })
        .await?;

    tx.schema()
        .create("journal_entries", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.foreign_id("location_id").constrained();
            table.string("number").nullable().unique();
            table.date("entry_date");
            table.enumeration("basis", ["both", "accrual", "cash"]);
            table.enumeration("status", ["draft", "posted"]);
            table.text("memo");
            table.string("source_type");
            table.big_integer("source_id").nullable();
            table.foreign_id("reversal_of_id").nullable().references("journal_entries");
            table.timestamp("posted_at").nullable();
            table.foreign_id("created_by_id").nullable().references("users");
            table.timestamps();

            table.unique(["source_type", "source_id", "basis"]);
            table.index(["business_unit_id", "entry_date"]);
        })
        .await?;

    tx.schema()
        .create("journal_lines", |table| {
            table.id();
            table.foreign_id("journal_entry_id").constrained().cascade_on_delete();
            table.foreign_id("account_id").constrained();
            table.foreign_id("location_id").constrained();
            table.foreign_id("cost_centre_id").nullable().constrained();
            table.foreign_id("counterparty_unit_id").nullable().references("business_units");
            table.big_integer("debit_cents").default(0);
            table.big_integer("credit_cents").default(0);
            table.string("description").nullable();
            table.char("currency").length(3).default("LKR");
            table.big_integer("foreign_amount_cents").nullable();
            table.decimal("exchange_rate", 18, 6).nullable();
            table.timestamps();

            table.check(
                "journal_lines_one_sided_check",
                (col("debit_cents").gt(0) & col("credit_cents").eq(0))
                    | (col("credit_cents").gt(0) & col("debit_cents").eq(0)),
            );
            table.index(["account_id"]);
        })
        .await
}
