use std::path::PathBuf;

use laravel::console::{Console, command};

use crate::actions::zoho_import;

/// Stage a folder of Zoho Books CSV exports for the cut-over.
#[command("zoho:import")]
async fn import_zoho_export(
    /// The folder holding the exported CSV files.
    directory: PathBuf,
    console: &mut Console,
) -> laravel::Result<()> {
    for file in zoho_import::import_directory(&directory).await? {
        console.line(format!("{:<24} {:>8} rows", file.entity, file.rows));
    }

    let unmapped = zoho_import::unmapped_accounts().await?;
    if unmapped.is_empty() {
        console.success("Every Zoho account is mapped.");
    } else {
        console.warn(format!(
            "{} Zoho accounts still need a mapping to the new chart of accounts.",
            unmapped.len()
        ));
    }

    Ok(())
}
