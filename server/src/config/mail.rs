//! The mailers: the defaults of Laravel for Rust (`log` and the others) and
//! `smtp`, the own mail server of the owner (issue #169).

use laravel::config::mail::{Mail, MailerConfig};
use laravel::config::{self, Env};

#[config::section]
fn mail(environment: &Env) -> Mail {
    let mut mail = Mail::from_env(environment);
    mail.add_mailer(crate::mail::SMTP, MailerConfig::custom(crate::mail::SMTP));
    mail
}
