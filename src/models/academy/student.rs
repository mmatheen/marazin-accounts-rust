use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "academy_students")]
pub struct Student {
    pub id: u64,
    pub student_no: String,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub nic: Option<String>,
    #[default]
    pub email_receipts: bool,
    pub ims_id: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Student {
    pub async fn credit_balance(&self) -> laravel::Result<i64> {
        let balance: Option<i64> = StudentCredit::query()
            .filter(StudentCredit::student_id.eq(self.id))
            .sum(StudentCredit::amount_cents)
            .await?;

        Ok(balance.unwrap_or(0))
    }
}

#[model(table = "academy_student_credits")]
pub struct StudentCredit {
    pub id: u64,
    pub student_id: u64,
    pub amount_cents: i64,
    pub source_type: String,
    pub source_id: u64,
    pub memo: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
