//! Where the `smtp` mailer delivers: the own mail server of the owner
//! (issue #169). Only read when `MAIL_MAILER=smtp`.

use laravel::config::Section;

/// The SMTP settings.
#[derive(Clone, Section)]
pub struct Smtp {
    /// The host of the mail server.
    #[env("MAIL_HOST", default = "localhost")]
    pub host: String,
    /// The port; empty takes the default of the encryption (465 or 587, 25 plain).
    #[env("MAIL_PORT")]
    pub port: Option<String>,
    /// The user name for the login at the server; empty sends without login.
    #[env("MAIL_USERNAME")]
    pub username: Option<String>,
    /// The password for the login.
    #[env("MAIL_PASSWORD")]
    pub password: Option<String>,
    /// `tls` (implicit TLS), `starttls` or `none` (only for a local relay).
    #[env("MAIL_ENCRYPTION", default = "starttls")]
    pub encryption: String,
}
