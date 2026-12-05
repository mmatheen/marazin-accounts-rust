use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::access;
use crate::models::{Action, InvestorAgreement, Module, User};

#[model]
pub struct Investor {
    pub id: u64,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub user_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    #[has_many]
    pub agreements: HasMany<InvestorAgreement>,
}

impl Investor {
    pub async fn for_user(user: &User) -> laravel::Result<Option<Investor>> {
        Investor::first_where(Investor::user_id.eq(user.id)).await
    }
}

pub struct InvestorPolicy;

#[policy]
impl InvestorPolicy {
    /// Investor records are company-wide, so managing them needs a company-wide grant.
    pub async fn create(user: &User) -> laravel::Result<bool> {
        access::allows(user, Module::Investors, Action::Create, None).await
    }

    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(Investor::for_user(user).await?.is_none()
            && access::allows(user, Module::Investors, Action::View, None).await?)
    }

    pub async fn view(user: &User, investor: &Investor) -> laravel::Result<bool> {
        if investor.user_id == Some(user.id) {
            return Ok(true);
        }

        Self::view_any(user).await
    }
}

#[factory(Investor)]
pub struct InvestorFactory;

impl InvestorFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Investor> {
        create!(Investor {
            name: fake.name(),
            email: fake.unique().email()
        })
    }
}
