use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Client {
    pub id: u64,
    pub business_unit_id: u64,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    #[default]
    pub credit_days: i32,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub contacts: HasMany<ClientContact>,
}

#[factory(Client)]
pub struct ClientFactory;

impl ClientFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Client> {
        create!(Client {
            business_unit_id: 0_u64,
            name: fake.company(),
            email: fake.unique().email(),
        })
    }
}

#[model]
pub struct ClientContact {
    pub id: u64,
    pub client_id: u64,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A client project. Invoices and direct expenses tagged with it share its cost centre.
#[model]
pub struct Project {
    pub id: u64,
    pub business_unit_id: u64,
    pub client_id: Option<u64>,
    pub cost_centre_id: Option<u64>,
    pub name: String,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
