use app::models::{BusinessUnit, Investor, InvestorAgreement, InvestorStatement, Role, RoleAssignment, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn unit(code: &str) -> laravel::Result<BusinessUnit> {
    Ok(BusinessUnit::first_where(BusinessUnit::code.eq(code))
        .await?
        .expect("seeded"))
}

async fn user_with_role(role: &str, unit: Option<u64>) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::first_where(Role::name.eq(role)).await?.expect("seeded");
    let mut assignment = RoleAssignment::create().user_id(user.id).role_id(role.id);
    if let Some(unit) = unit {
        assignment = assignment.business_unit_id(unit);
    }
    assignment.await?;

    Ok(user)
}

fn agreement_json(unit: u64) -> serde_json::Value {
    json!({
        "reference": "AGR-001",
        "business_unit_id": unit,
        "scope_type": "unit",
        "scope_id": unit,
        "scope_name": "Marazin Academy",
        "amount": "5000000",
        "profit_share_percent": "20",
        "starts_on": "2026-04-01",
        "payout_frequency": "monthly",
        "profit_basis": "accrual",
        "minimum_payout": "advance",
        "minimum_payout_amount": "50000",
        "carries_losses_forward": true,
    })
}

async fn agreement_for(investor: &Investor, unit: u64) -> laravel::Result<InvestorAgreement> {
    let starts_on = laravel::time::civil::date(2026, 4, 1);
    create!(InvestorAgreement {
        investor,
        reference: format!("AGR-{}", investor.id),
        business_unit_id: unit,
        scope_type: app::models::ScopeType::Unit,
        scope_id: unit,
        scope_name: "Marazin Academy",
        amount: laravel::numeric::Decimal::from(5_000_000),
        profit_share_percent: laravel::numeric::Decimal::from(20),
        starts_on,
        payout_frequency: app::models::PayoutFrequency::Monthly,
        profit_basis: app::models::ProfitBasis::Accrual,
    })
    .await
}

async fn record_profit(app: &Application, user: &User, unit: u64, period: &str, profit: &str) {
    app.put("/api/period-actuals")
        .acting_as(user)
        .json(json!({
            "business_unit_id": unit,
            "scope_type": "unit",
            "scope_id": unit,
            "period": period,
            "figures": [
                { "metric": "revenue", "amount": "900000" },
                { "metric": "net_profit_accrual", "amount": profit },
            ],
        }))
        .await
        .assert_ok();
}

#[laravel::test]
async fn finance_runs_an_agreement_from_set_up_to_payout(app: Application) -> laravel::Result<()> {
    let academy = unit("MA").await?;
    let finance = user_with_role("Head of Finance", None).await?;

    let investor_id = app
        .post("/api/investors")
        .acting_as(&finance)
        .json(json!({ "name": "Nimal Perera", "email": "nimal@example.com" }))
        .await
        .assert_created()
        .json()["id"]
        .as_u64()
        .unwrap();

    let agreement_id = app
        .post(format!("/api/investors/{investor_id}/agreements"))
        .acting_as(&finance)
        .json(agreement_json(academy.id))
        .await
        .assert_created()
        .json()["id"]
        .as_u64()
        .unwrap();

    record_profit(&app, &finance, academy.id, "2026-04-15", "100000").await;
    record_profit(&app, &finance, academy.id, "2026-05-15", "400000").await;

    app.post(format!("/api/investor-agreements/{agreement_id}/statements"))
        .acting_as(&finance)
        .json(json!({ "period": "2026-04-01" }))
        .await
        .assert_created()
        .assert_json(
            json!({ "share_amount": "20000.00", "payout_due": "50000.00", "advance_outstanding": "30000.00" }),
        );

    let may = app
        .post(format!("/api/investor-agreements/{agreement_id}/statements"))
        .acting_as(&finance)
        .json(json!({ "period": "2026-05-01" }))
        .await;
    may.assert_created().assert_json(json!({
        "share_amount": "80000.00",
        "advance_recovered": "30000.00",
        "payout_due": "50000.00",
        "advance_outstanding": "0.00",
    }));
    let may_id = may.json()["id"].as_u64().unwrap();

    app.post(format!("/api/investor-agreements/{agreement_id}/payouts"))
        .acting_as(&finance)
        .json(json!({ "paid_on": "2026-05-31", "amount": "50000", "reference": "BOC-7781" }))
        .await
        .assert_created();

    app.get(format!("/api/investor-agreements/{agreement_id}"))
        .acting_as(&finance)
        .await
        .assert_ok()
        .assert_json_count_at("statements", 2)
        .assert_json_path("payable_balance", "50000.00");

    app.get(format!("/api/investor-statements/{may_id}/export?format=pdf"))
        .acting_as(&finance)
        .await
        .assert_ok()
        .assert_download("investor-statement-AGR-001-2026-05.pdf");
    app.get(format!("/api/investor-statements/{may_id}/export?format=xlsx"))
        .acting_as(&finance)
        .await
        .assert_ok()
        .assert_download("investor-statement-AGR-001-2026-05.xlsx");

    app.assert_database_has("audit_logs", json!({ "action": "investor_payout.recorded" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_statement_needs_the_months_profit(app: Application) -> laravel::Result<()> {
    let academy = unit("MA").await?;
    let finance = user_with_role("Head of Finance", None).await?;
    let agreement = agreement_for(&Investor::factory().create().await?, academy.id).await?;

    app.post(format!("/api/investor-agreements/{}/statements", agreement.id))
        .acting_as(&finance)
        .json(json!({ "period": "2026-06-01" }))
        .await
        .assert_unprocessable()
        .assert_json_path(
            "message",
            "No Net profit (accrual) has been recorded for Marazin Academy in June 2026.",
        );

    Ok(())
}

#[laravel::test]
async fn a_profit_share_above_one_hundred_percent_is_rejected(app: Application) -> laravel::Result<()> {
    let academy = unit("MA").await?;
    let finance = user_with_role("Head of Finance", None).await?;
    let investor = Investor::factory().create().await?;

    let mut input = agreement_json(academy.id);
    input["profit_share_percent"] = json!("120");

    app.post(format!("/api/investors/{}/agreements", investor.id))
        .acting_as(&finance)
        .json(input)
        .await
        .assert_invalid(&["profit_share_percent"]);

    Ok(())
}

#[laravel::test]
async fn investors_see_only_their_own_agreements(app: Application) -> laravel::Result<()> {
    let academy = unit("MA").await?;
    let login = user_with_role("Investor", None).await?;
    let mine = agreement_for(
        &create!(Investor {
            name: "Mine",
            user_id: login.id
        })
        .await?,
        academy.id,
    )
    .await?;
    let theirs = agreement_for(&Investor::factory().create().await?, academy.id).await?;

    app.get("/api/my/investments")
        .acting_as(&login)
        .await
        .assert_ok()
        .assert_json_count_at("", 1)
        .assert_json_path("0.id", mine.id);

    app.get(format!("/api/investor-agreements/{}", mine.id))
        .acting_as(&login)
        .await
        .assert_ok();
    app.get(format!("/api/investor-agreements/{}", theirs.id))
        .acting_as(&login)
        .await
        .assert_not_found();
    app.get("/api/investors").acting_as(&login).await.assert_forbidden();
    app.post(format!("/api/investor-agreements/{}/statements", mine.id))
        .acting_as(&login)
        .json(json!({ "period": "2026-04-01" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn staff_without_investor_rights_cannot_manage_investors(app: Application) -> laravel::Result<()> {
    let payroll = user_with_role("Payroll officer", None).await?;

    app.post("/api/investors")
        .acting_as(&payroll)
        .json(json!({ "name": "X" }))
        .await
        .assert_forbidden();
    app.get("/api/investors").await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn regenerating_an_earlier_month_is_refused_once_a_later_one_exists(app: Application) -> laravel::Result<()> {
    let academy = unit("MA").await?;
    let finance = user_with_role("Head of Finance", None).await?;
    let agreement = agreement_for(&Investor::factory().create().await?, academy.id).await?;
    record_profit(&app, &finance, academy.id, "2026-04-01", "100000").await;
    record_profit(&app, &finance, academy.id, "2026-05-01", "100000").await;

    for period in ["2026-04-01", "2026-05-01"] {
        app.post(format!("/api/investor-agreements/{}/statements", agreement.id))
            .acting_as(&finance)
            .json(json!({ "period": period }))
            .await
            .assert_created();
    }

    app.post(format!("/api/investor-agreements/{}/statements", agreement.id))
        .acting_as(&finance)
        .json(json!({ "period": "2026-04-01" }))
        .await
        .assert_unprocessable();
    assert_eq!(
        InvestorStatement::query()
            .filter(InvestorStatement::investor_agreement_id.eq(agreement.id))
            .count()
            .await?,
        2
    );

    Ok(())
}
