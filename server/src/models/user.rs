use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// `admin` or `spieler`.
    #[default]
    pub role: String,
    /// The round the account plays or administers.
    pub round_id: Option<i64>,
    /// The seat in the world once the player joined.
    pub seat: Option<i64>,
    /// The name the account was invited under; the first visit joins with it.
    pub invited_name: Option<String>,
    #[serde(skip)]
    pub login_token: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    /// Whether the account may use the admin panel.
    #[must_use]
    pub fn is_admin(&self) -> bool {
        self.role == ROLE_ADMIN
    }
}

/// The role of an operator.
pub const ROLE_ADMIN: &str = "admin";
/// The role of a player.
pub const ROLE_PLAYER: &str = "spieler";

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    #[must_use]
    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
