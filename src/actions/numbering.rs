use laravel::db;

/// Hands out the next document number in a unit's series, such as `MA-JV-0001` or `SW-INV-0042`.
/// The row lock taken by the update keeps numbers unique and gap-free within a transaction.
pub async fn next(business_unit_id: u64, kind: &str) -> laravel::Result<String> {
    db::query!(
        "INSERT INTO number_series (business_unit_id, kind, prefix, next_number, created_at, updated_at)
         SELECT id, {kind}, code || '-' || {kind} || '-', 1, now(), now() FROM business_units WHERE id = {business_unit_id}
         ON CONFLICT (business_unit_id, kind) DO NOTHING"
    )
    .insert()
    .await?;

    let row = db::query!(
        "UPDATE number_series SET next_number = next_number + 1, updated_at = now()
         WHERE business_unit_id = {business_unit_id} AND kind = {kind}
         RETURNING prefix, next_number - 1 AS number"
    )
    .update_returning()
    .await?
    .ok_or_else(|| laravel::Error::msg(format!("unit {business_unit_id} has no number series")))?;

    let prefix: String = row.try_get("prefix")?;
    let number: i64 = row.try_get("number")?;

    Ok(format!("{prefix}{number:04}"))
}
