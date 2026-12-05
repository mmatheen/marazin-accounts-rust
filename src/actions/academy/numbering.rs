pub const INVOICE: &str = "INV";
pub const RECEIPT: &str = "RCT";
pub const CREDIT_NOTE: &str = "CN";
pub const STUDENT: &str = "STU";

/// The next number in one of the Academy's series, like `MA-INV-0001`.
pub async fn next(series: &str) -> laravel::Result<String> {
    crate::actions::numbering::next(super::unit().await?.id, series).await
}
