//! The settings of a Nova Polis instance that come from the environment, not
//! from the admin panel: what kind of instance it is and where browsers reach
//! the websocket server.

use laravel::config::Section;

/// The instance settings.
#[derive(Clone, Section)]
pub struct Polis {
    /// `production`, `demo` or `test`; fast-forward needs demo or test.
    #[env("POLIS_INSTANCE", default = "production")]
    pub instance: String,
    /// Whether `POST /api/test/seed` exists (never on production).
    #[env("POLIS_TEST_SEED", default = false)]
    pub test_seed: bool,
    /// The public key of the websocket server, shared with browsers.
    #[env("REVERB_APP_KEY")]
    pub socket_key: Option<String>,
    /// The host browsers connect to.
    #[env("REVERB_HOST")]
    pub socket_host: Option<String>,
    /// The port browsers connect to.
    #[env("REVERB_PORT")]
    pub socket_port: Option<String>,
    /// `http` or `https`.
    #[env("REVERB_SCHEME")]
    pub socket_scheme: Option<String>,
}

/// The instance kinds that may fast-forward the game clock.
pub const FAST_FORWARD_INSTANCES: &[&str] = &["demo", "test"];

impl Polis {
    /// Whether the game clock may be fast-forwarded here.
    #[must_use]
    pub fn may_fast_forward(&self) -> bool {
        FAST_FORWARD_INSTANCES.contains(&self.instance.as_str())
    }

    /// Whether test data may be seeded here.
    #[must_use]
    pub fn may_seed(&self) -> bool {
        self.test_seed && self.may_fast_forward()
    }
}

/// The settings of this instance.
#[must_use]
pub fn polis() -> Polis {
    laravel::config().section::<Polis>().clone()
}
