use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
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
    /// `admin`, `gm` or `spieler`.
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
    /// The realm a game master looks at, as its player sees it.
    pub viewing_seat: Option<i64>,
    /// When the account confirmed its first second factor (issue #169).
    pub second_factor_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    /// Whether the account may use the admin panel.
    #[must_use]
    pub fn is_admin(&self) -> bool {
        self.role == ROLE_ADMIN
    }

    /// Whether the account is a game master (invited as one, never a player).
    #[must_use]
    pub fn is_gm(&self) -> bool {
        self.role == ROLE_GM
    }

    /// Whether the account may use the game-master tools in the game: a game
    /// master or an admin (#168).
    #[must_use]
    pub fn is_master(&self) -> bool {
        self.is_gm() || self.is_admin()
    }

    /// Whether the account must have a second factor: admins and game
    /// masters always (issue #169), players may.
    #[must_use]
    pub fn needs_second_factor(&self) -> bool {
        self.is_admin() || self.is_gm()
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

/// The role of an operator.
pub const ROLE_ADMIN: &str = "admin";
/// The role of a game master: no realm, invisible to the players (#168).
pub const ROLE_GM: &str = "gm";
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
