use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("money_accounts", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.enumeration("kind", ["bank", "petty_cash", "card"]);
            table.string("name");
            table.string("bank_name").nullable();
            table.string("account_number").nullable();
            table.char("currency").length(3).default("LKR");
            table.foreign_id("account_id").unique().constrained();
            table.big_integer("float_cents").default(0);
            table.foreign_id("custodian_id").nullable().references("users");
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("fund_transfers", |table| {
            table.id();
            table.foreign_id("from_money_account_id").references("money_accounts");
            table.foreign_id("to_money_account_id").references("money_accounts");
            table.foreign_id("location_id").constrained();
            table.date("transferred_on");
            table.big_integer("amount_cents");
            table.string("reference").nullable();
            table.string("memo").nullable();
            table.enumeration("status", ["pending_approval", "completed", "rejected"]);
            table.foreign_id("created_by_id").nullable().references("users");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("petty_cash_vouchers", |table| {
            table.id();
            table.foreign_id("money_account_id").constrained();
            table.foreign_id("location_id").constrained();
            table.string("number").unique();
            table.date("spent_on");
            table.foreign_id("account_id").constrained();
            table.foreign_id("cost_centre_id").nullable().constrained();
            table.string("description");
            table.string("paid_to").nullable();
            table.big_integer("amount_cents");
            table.string("attachment_path").nullable();
            table.foreign_id("created_by_id").nullable().references("users");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("petty_cash_counts", |table| {
            table.id();
            table.foreign_id("money_account_id").constrained();
            table.foreign_id("location_id").constrained();
            table.date("counted_on");
            table.big_integer("counted_cents");
            table.big_integer("book_cents");
            table.big_integer("difference_cents");
            table.text("notes").nullable();
            table.foreign_id("counted_by_id").nullable().references("users");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("bank_rules", |table| {
            table.id();
            table.foreign_id("money_account_id").nullable().constrained();
            table.string("contains");
            table.enumeration("direction", ["any", "money_in", "money_out"]);
            table.foreign_id("account_id").constrained();
            table.foreign_id("cost_centre_id").nullable().constrained();
            table.string("description").nullable();
            table.integer("priority").default(100);
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("bank_statement_imports", |table| {
            table.id();
            table.foreign_id("money_account_id").constrained();
            table.string("file_name");
            table.integer("line_count").default(0);
            table.integer("matched_count").default(0);
            table.foreign_id("imported_by_id").nullable().references("users");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("bank_statement_lines", |table| {
            table.id();
            table.foreign_id("bank_statement_import_id").constrained();
            table.foreign_id("money_account_id").constrained();
            table.date("posted_on");
            table.string("description");
            table.string("reference").nullable();
            table.big_integer("amount_cents");
            table.enumeration("status", ["unmatched", "matched", "reconciled", "ignored"]);
            table.foreign_id("journal_line_id").nullable().unique().constrained();
            table.foreign_id("bank_rule_id").nullable().constrained();
            table.foreign_id("bank_reconciliation_id").nullable();
            table.timestamps();
            table.index(["money_account_id", "posted_on"]);
        })
        .await?;

    tx.schema()
        .create("bank_reconciliations", |table| {
            table.id();
            table.foreign_id("money_account_id").constrained();
            table.date("statement_date");
            table.big_integer("statement_balance_cents");
            table.big_integer("book_balance_cents");
            table.foreign_id("reconciled_by_id").nullable().references("users");
            table.timestamps();
            table.unique(["money_account_id", "statement_date"]);
        })
        .await?;

    for (code, name, account_type) in [
        ("1150", "Payment gateway clearing (PayHere)", "asset"),
        ("5520", "Cash over and short", "expense"),
    ] {
        db::query!(
            tx,
            "INSERT INTO accounts (code, name, account_type, created_at, updated_at)
             VALUES ({code}, {name}, {account_type}, now(), now())"
        )
        .insert()
        .await?;
    }

    for (key, code) in [
        ("academy.payhere_clearing", "1150"),
        ("banking.cash_over_short", "5520"),
    ] {
        db::query!(
            tx,
            "INSERT INTO ledger_account_mappings (key, account_id, created_at, updated_at)
             SELECT {key}, id, now(), now() FROM accounts WHERE code = {code}"
        )
        .insert()
        .await?;
    }

    Ok(())
}
