use app::models::{ZohoAccountMapping, ZohoRecord};
use laravel::model::update;
use laravel::testing::prelude::*;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/zoho");

#[laravel::test]
async fn an_export_folder_is_staged_and_unmapped_accounts_are_flagged(app: Application) -> laravel::Result<()> {
    app.command_args(["zoho:import", FIXTURES])
        .await
        .assert_successful()
        .assert_output_contains("invoice")
        .assert_error_output_contains("2 Zoho accounts still need a mapping");

    let lines = ZohoRecord::query()
        .filter(ZohoRecord::entity.eq("invoice"))
        .order_by(ZohoRecord::row_number)
        .get()
        .await?;
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0].zoho_id.as_deref(), Some("460000000001001"));
    assert_eq!(lines[2].payload["Customer Name"], "Perera, Nimal");

    for mut mapping in ZohoAccountMapping::all().await? {
        update!(mapping { account_code: "4000" }).await?;
    }

    app.command_args(["zoho:import", FIXTURES])
        .await
        .assert_successful()
        .assert_error_output_contains("Every Zoho account is mapped.");
    assert_eq!(
        ZohoRecord::query()
            .filter(ZohoRecord::entity.eq("invoice"))
            .count()
            .await?,
        3
    );

    Ok(())
}
