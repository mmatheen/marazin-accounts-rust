//! Stages Zoho Books CSV exports for the cut-over (spec 8). Rows are stored verbatim
//! per entity; posting them into the ledger waits on the signed-off account mapping.

use std::path::Path;

use laravel::db;
use laravel::model::{create, row};
use serde_json::{Map, Value};

use crate::models::{ZohoAccountMapping, ZohoRecord};

#[derive(Debug, PartialEq)]
pub struct ImportedFile {
    pub entity: String,
    pub rows: usize,
}

/// Imports every `.csv` in `directory`, replacing anything staged earlier for the
/// same entity so the import can be re-run on a fresh export.
pub async fn import_directory(directory: &Path) -> laravel::Result<Vec<ImportedFile>> {
    let mut paths: Vec<_> = std::fs::read_dir(directory)
        .map_err(|error| laravel::Error::msg(format!("cannot read {}: {error}", directory.display())))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("csv"))
        })
        .collect();
    paths.sort();

    let mut imported = Vec::new();
    for path in paths {
        imported.push(import_file(&path).await?);
    }

    Ok(imported)
}

pub async fn import_file(path: &Path) -> laravel::Result<ImportedFile> {
    let entity = entity_name(path);
    let mut reader = csv::Reader::from_path(path)
        .map_err(|error| laravel::Error::msg(format!("cannot read {}: {error}", path.display())))?;
    let headers = reader.headers().map_err(csv_error)?.clone();
    let id_column = headers.iter().position(|header| header.ends_with(" ID"));

    let mut rows = Vec::new();
    for (index, record) in reader.records().enumerate() {
        let record = record.map_err(csv_error)?;
        let payload: Map<String, Value> = headers
            .iter()
            .zip(record.iter())
            .map(|(header, value)| (header.to_string(), Value::from(value)))
            .collect();
        let zoho_id = id_column
            .and_then(|column| record.get(column))
            .filter(|id| !id.is_empty())
            .map(str::to_string);
        rows.push((zoho_id, index as i32 + 1, Value::Object(payload)));
    }

    let count = rows.len();
    db::transaction(async |_| {
        ZohoRecord::query()
            .filter(ZohoRecord::entity.eq(&entity))
            .delete()
            .await?;

        for chunk in rows.chunks(500) {
            ZohoRecord::insert(chunk.iter().map(|(zoho_id, row_number, payload)| {
                row!(ZohoRecord {
                    entity: &entity,
                    zoho_id: zoho_id.clone(),
                    row_number: *row_number,
                    payload: payload.clone()
                })
            }))
            .await?;
        }

        if entity == "chart_of_accounts" {
            seed_account_mappings(&rows).await?;
        }

        Ok(())
    })
    .await?;

    Ok(ImportedFile { entity, rows: count })
}

/// Zoho accounts that still need a target account in the new chart.
pub async fn unmapped_accounts() -> laravel::Result<Vec<String>> {
    ZohoAccountMapping::query()
        .filter(ZohoAccountMapping::account_code.is_null())
        .order_by(ZohoAccountMapping::zoho_account_name)
        .pluck(ZohoAccountMapping::zoho_account_name)
        .await
}

async fn seed_account_mappings(rows: &[(Option<String>, i32, Value)]) -> laravel::Result<()> {
    for (_, _, payload) in rows {
        let Some(name) = payload["Account Name"].as_str().filter(|name| !name.is_empty()) else {
            continue;
        };
        let account_type = payload["Account Type"].as_str().map(str::to_string);

        ZohoAccountMapping::first_or_create(
            ZohoAccountMapping::zoho_account_name.eq(name),
            create!(ZohoAccountMapping {
                zoho_account_type: account_type,
                ..
            }),
        )
        .await?;
    }

    Ok(())
}

/// `Customer_Payment.csv` and `Customer Payments.csv` both become `customer_payment`...
fn entity_name(path: &Path) -> String {
    let stem = path.file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
    let mut name = String::new();
    for c in stem.chars() {
        if c.is_ascii_alphanumeric() {
            name.push(c.to_ascii_lowercase());
        } else if !name.ends_with('_') {
            name.push('_');
        }
    }
    let name = name.trim_matches('_');

    name.strip_suffix('s')
        .filter(|_| name != "chart_of_accounts")
        .unwrap_or(name)
        .to_string()
}

fn csv_error(error: csv::Error) -> laravel::Error {
    laravel::Error::msg(format!("bad CSV: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_become_entity_names() {
        assert_eq!(entity_name(Path::new("Customer_Payment.csv")), "customer_payment");
        assert_eq!(entity_name(Path::new("Invoices.csv")), "invoice");
        assert_eq!(entity_name(Path::new("Chart of Accounts.csv")), "chart_of_accounts");
    }
}
