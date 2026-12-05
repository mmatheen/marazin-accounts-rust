use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    create_setup_tables(tx).await?;
    create_billing_tables(tx).await?;
    create_payout_tables(tx).await
}

async fn create_setup_tables(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("academy_courses", |table| {
            table.id();
            table.string("code").unique();
            table.string("name");
            table.integer("duration_months");
            table.jsonb("fees");
            table.jsonb("default_plan");
            table.boolean("active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("academy_batches", |table| {
            table.id();
            table.foreign_id("course_id").references("academy_courses");
            table.string("code").unique();
            table.foreign_id("location_id").constrained();
            table.date("starts_on");
            table.date("ends_on");
            table.integer("revenue_months");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("academy_students", |table| {
            table.id();
            table.string("student_no").unique();
            table.string("name");
            table.string("phone").nullable();
            table.string("email").nullable();
            table.string("nic").nullable();
            table.boolean("email_receipts").default(false);
            table.string("ims_id").nullable().unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("academy_sales_agents", |table| {
            table.id();
            table.string("name");
            table.big_integer("user_id").nullable();
            table.big_integer("employee_id").nullable();
            table.boolean("active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("academy_mentors", |table| {
            table.id();
            table.string("name");
            table.string("kind");
            table.big_integer("employee_id").nullable();
            table.string("phone").nullable();
            table.string("bank_account_no").nullable();
            table.boolean("active").default(true);
            table.timestamps();
        })
        .await
}

async fn create_billing_tables(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("academy_enrolments", |table| {
            table.id();
            table.foreign_id("student_id").references("academy_students");
            table.foreign_id("batch_id").references("academy_batches");
            table.foreign_id("sales_agent_id").nullable().references("academy_sales_agents");
            table.date("enrolled_on");
            table.string("status").default("active");
            table.date("dropped_on").nullable();
            table.text("drop_reason").nullable();
            table.big_integer("uncollectable_cents").default(0);
            table.big_integer("transferred_from_id").nullable();
            table.timestamps();

            table.index(["batch_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("academy_invoices", |table| {
            table.id();
            table.foreign_id("enrolment_id").unique().references("academy_enrolments");
            table.string("number").unique();
            table.date("issued_on");
            table.jsonb("lines");
            table.big_integer("gross_cents");
            table.big_integer("discount_cents").default(0);
            table.big_integer("pass_through_cents");
            table.big_integer("revenue_cents");
            table.big_integer("pass_through_billed_cents").default(0);
            table.big_integer("revenue_billed_cents").default(0);
            table.big_integer("revenue_recognised_cents").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("academy_installments", |table| {
            table.id();
            table.foreign_id("invoice_id").references("academy_invoices").cascade_on_delete();
            table.integer("sequence");
            table.date("due_on");
            table.big_integer("amount_cents");
            table.big_integer("paid_cents").default(0);
            table.big_integer("pass_through_cents").default(0);
            table.string("status").default("scheduled");
            table.date("posted_on").nullable();
            table.timestamp("reminded_at").nullable();
            table.timestamps();

            table.unique(["invoice_id", "sequence"]);
            table.index(["status", "due_on"]);
        })
        .await?;

    tx.schema()
        .create("academy_revenue_recognitions", |table| {
            table.id();
            table.foreign_id("invoice_id").references("academy_invoices").cascade_on_delete();
            table.date("month");
            table.big_integer("amount_cents");
            table.timestamps();

            table.index(["invoice_id", "month"]);
        })
        .await?;

    tx.schema()
        .create("academy_payments", |table| {
            table.id();
            table.string("number").unique();
            table.foreign_id("student_id").references("academy_students");
            table.foreign_id("enrolment_id").references("academy_enrolments");
            table.date("received_on");
            table.big_integer("amount_cents");
            table.big_integer("pass_through_cents").default(0);
            table.big_integer("credit_cents").default(0);
            table.string("method");
            table.string("reference").nullable();
            table.big_integer("bank_account_id").nullable();
            table.string("payhere_payment_id").nullable().unique();
            table.string("custody_status").nullable();
            table.big_integer("cash_handover_id").nullable();
            table.foreign_id("recorded_by").nullable().references("users");
            table.timestamps();

            table.index(["enrolment_id", "received_on"]);
        })
        .await?;

    tx.schema()
        .create("academy_payment_allocations", |table| {
            table.id();
            table.foreign_id("payment_id").references("academy_payments").cascade_on_delete();
            table.foreign_id("installment_id").references("academy_installments");
            table.big_integer("amount_cents");
            table.big_integer("pass_through_cents");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("academy_cash_handovers", |table| {
            table.id();
            table.foreign_id("handed_over_by").references("users");
            table.foreign_id("received_by").references("users");
            table.big_integer("amount_cents");
            table.jsonb("denominations");
            table.timestamp("acknowledged_at").nullable();
            table.big_integer("bank_account_id").nullable();
            table.date("deposited_on").nullable();
            table.string("deposit_reference").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("academy_discounts", |table| {
            table.id();
            table.foreign_id("enrolment_id").references("academy_enrolments");
            table.string("kind");
            table.text("description");
            table.big_integer("amount_cents");
            table.string("approval_status").default("pending");
            table.foreign_id("approval_request_id").nullable().constrained();
            table.foreign_id("requested_by").references("users");
            table.timestamp("applied_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("academy_refunds", |table| {
            table.id();
            table.foreign_id("enrolment_id").references("academy_enrolments");
            table.big_integer("amount_cents");
            table.big_integer("admin_deduction_cents").default(0);
            table.string("settlement");
            table.text("reason");
            table.string("approval_status").default("pending");
            table.foreign_id("approval_request_id").nullable().constrained();
            table.foreign_id("requested_by").references("users");
            table.string("borne_by").nullable();
            table.big_integer("mentor_assignment_id").nullable();
            table.big_integer("mentor_payout_id").nullable();
            table.string("credit_note_number").nullable().unique();
            table.date("settled_on").nullable();
            table.big_integer("paid_from_bank_account_id").nullable();
            table.boolean("paid_in_cash").default(false);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("academy_student_credits", |table| {
            table.id();
            table.foreign_id("student_id").references("academy_students");
            table.big_integer("amount_cents");
            table.string("source_type");
            table.big_integer("source_id");
            table.text("memo");
            table.timestamps();

            table.index(["student_id"]);
        })
        .await
}

async fn create_payout_tables(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("academy_mentor_assignments", |table| {
            table.id();
            table.foreign_id("batch_id").references("academy_batches");
            table.foreign_id("mentor_id").references("academy_mentors");
            table.string("model");
            table.integer("rate_bps").default(0);
            table.big_integer("amount_cents").default(0);
            table.integer("sessions_from").nullable();
            table.integer("sessions_to").nullable();
            table.string("timing");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("academy_mentor_timesheets", |table| {
            table.id();
            table.foreign_id("mentor_assignment_id").references("academy_mentor_assignments");
            table.date("worked_on");
            table.integer("minutes");
            table.text("notes").nullable();
            table.string("approval_status").default("pending");
            table.foreign_id("approval_request_id").nullable().constrained();
            table.foreign_id("submitted_by").references("users");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("academy_mentor_payouts", |table| {
            table.id();
            table.foreign_id("mentor_assignment_id").references("academy_mentor_assignments");
            table.date("through_on");
            table.string("channel");
            table.big_integer("earned_to_date_cents");
            table.big_integer("previously_paid_cents");
            table.big_integer("gross_cents");
            table.big_integer("refunds_deducted_cents");
            table.big_integer("amount_cents");
            table.jsonb("statement");
            table.string("approval_status").default("pending");
            table.foreign_id("approval_request_id").nullable().constrained();
            table.date("paid_on").nullable();
            table.big_integer("paid_from_bank_account_id").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("academy_sales_targets", |table| {
            table.id();
            table.foreign_id("sales_agent_id").references("academy_sales_agents");
            table.date("starts_on");
            table.date("ends_on");
            table.big_integer("target_cents");
            table.integer("base_rate_bps");
            table.integer("bonus_rate_bps");
            table.foreign_id("set_by").references("users");
            table.timestamps();

            table.unique(["sales_agent_id", "starts_on"]);
        })
        .await?;

    tx.schema()
        .create("academy_commission_payouts", |table| {
            table.id();
            table.foreign_id("sales_target_id").unique().references("academy_sales_targets");
            table.big_integer("collected_cents");
            table.big_integer("refunds_cents");
            table.integer("achievement_bps");
            table.big_integer("suggested_cents");
            table.big_integer("approved_cents").nullable();
            table.text("approval_note").nullable();
            table.string("approval_status").default("pending");
            table.foreign_id("approval_request_id").nullable().constrained();
            table.date("paid_on").nullable();
            table.big_integer("paid_from_bank_account_id").nullable();
            table.timestamps();
        })
        .await
}
