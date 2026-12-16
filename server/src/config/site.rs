//! Where the links in mails point: players to `APP_URL`, admins and game
//! masters to the administration site (issue #169).

use laravel::config::Section;

/// The address of the administration site.
#[derive(Clone, Section)]
pub struct Site {
    /// The base of the administration site; empty uses `APP_URL`.
    #[env("POLIS_ADMIN_URL")]
    pub admin_url: Option<String>,
}
