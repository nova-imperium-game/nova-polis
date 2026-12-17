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
    /// The port of the administration (admin and game master) that
    /// `polis:serve` opens beside the players' port (okf/architecture/surfaces.md).
    #[env("POLIS_ADMIN_PORT")]
    pub admin_port: Option<u16>,
    /// The address that port listens on; without it only this machine
    /// (`127.0.0.1`), so the administration is reached through the proxy
    /// alone (nacht-review 2026-12-17).
    #[env("POLIS_ADMIN_HOST")]
    pub admin_host: Option<String>,
    /// Whether a reverse proxy in front of the server names the client
    /// address (`X-Forwarded-For`, `X-Real-IP`); without it only the peer
    /// counts, as any client could send those headers.
    #[env("POLIS_TRUST_PROXY", default = false)]
    pub trust_proxy: bool,
    /// The address of the administration's site, such as
    /// `https://verwaltung.example.org`; the players' port sends admins there.
    #[env("POLIS_ADMIN_URL")]
    pub admin_url: Option<String>,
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
