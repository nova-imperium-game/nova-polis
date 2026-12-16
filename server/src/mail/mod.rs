//! The mails of the game: the invitation, the confirmation of a sign-up,
//! the reset of a password, the link to a new second factor and the note to
//! the owner of a known address
//! (issue #169, okf/architecture/accounts.md). They go out through the
//! mailer of `MAIL_MAILER`: `log` locally and in tests, `smtp` live.

pub mod smtp;

use laravel::mail::Mailable;
use serde::Serialize;

/// The name of the SMTP mailer.
pub const SMTP: &str = "smtp";

/// An invitation: the link sets the password of the new account.
#[derive(Clone, Debug, Serialize, Mailable)]
#[mail(subject = "Einladung zu Nova Polis", view = "mail.invite")]
pub struct InviteMail {
    /// The name the account was invited under.
    pub name: String,
    /// The link to set the password.
    pub link: String,
    /// How long the link holds, in hours.
    pub hours: i64,
}

/// The confirmation of a sign-up.
#[derive(Clone, Debug, Serialize, Mailable)]
#[mail(subject = "Bestätige deine E-Mail-Adresse für Nova Polis", view = "mail.verify")]
pub struct VerifyMail {
    /// The name the player signed up under.
    pub name: String,
    /// The link that confirms the address.
    pub link: String,
    /// How long the link holds, in hours.
    pub hours: i64,
}

/// A link to set a new password.
#[derive(Clone, Debug, Serialize, Mailable)]
#[mail(subject = "Neues Passwort für Nova Polis", view = "mail.reset")]
pub struct ResetMail {
    /// The link to set the new password.
    pub link: String,
    /// How long the link holds, in minutes.
    pub minutes: i64,
}

/// Someone signed up with an address that already has an account: the
/// owner hears of it, the form tells nothing.
#[derive(Clone, Debug, Serialize, Mailable)]
#[mail(subject = "Anmeldeversuch mit deiner Adresse bei Nova Polis", view = "mail.known")]
pub struct KnownAddressMail {
    /// Where a forgotten password is reset.
    pub link: String,
}

/// The admin reset the second factor: the link, with the password, leads to
/// the setup of a new one.
#[derive(Clone, Debug, Serialize, Mailable)]
#[mail(subject = "Neuer zweiter Faktor für Nova Polis", view = "mail.factor")]
pub struct FactorMail {
    /// The name of the account.
    pub name: String,
    /// The link to set up the new factor.
    pub link: String,
    /// How long the link holds, in hours.
    pub hours: i64,
}
