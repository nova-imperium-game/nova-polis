//! The SMTP transport: hands the mails that Laravel for Rust rendered to the
//! own mail server of the owner (issue #169).

use laravel::mail::{Address, Email, SentMessage, Transport};
use lettre::message::{Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::config::smtp::Smtp;

/// Delivers over SMTP.
pub struct SmtpTransport {
    mailer: AsyncSmtpTransport<Tokio1Executor>,
}

impl SmtpTransport {
    /// The transport for the settings.
    ///
    /// # Errors
    ///
    /// Fails for an unknown encryption, a port that is no number or a host TLS refuses.
    pub fn new(settings: &Smtp) -> laravel::Result<Self> {
        let host = settings.host.as_str();
        let mut builder = match settings.encryption.as_str() {
            "tls" => AsyncSmtpTransport::<Tokio1Executor>::relay(host)
                .map_err(|error| laravel::Error::msg(error.to_string()))?,
            "starttls" => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(host)
                .map_err(|error| laravel::Error::msg(error.to_string()))?,
            "none" => AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(host),
            other => {
                return Err(laravel::Error::msg(format!(
                    "MAIL_ENCRYPTION „{other}“: erlaubt sind tls, starttls, none"
                )));
            }
        };
        if let Some(port) = settings.port.as_deref().filter(|port| !port.trim().is_empty()) {
            let port: u16 = port
                .trim()
                .parse()
                .map_err(|_| laravel::Error::msg(format!("MAIL_PORT „{port}“ ist keine Portnummer")))?;
            builder = builder.port(port);
        }
        if let (Some(user), Some(password)) = (&settings.username, &settings.password) {
            builder = builder.credentials(Credentials::new(user.clone(), password.clone()));
        }
        Ok(Self {
            mailer: builder.build(),
        })
    }
}

/// An address of Laravel as a mailbox of lettre.
///
/// # Errors
///
/// Fails for an address lettre does not take.
pub fn mailbox(address: &Address) -> laravel::Result<Mailbox> {
    let email = address
        .email()
        .parse()
        .map_err(|error: lettre::address::AddressError| laravel::Error::msg(error.to_string()))?;
    Ok(Mailbox::new(address.name().map(str::to_owned), email))
}

/// The mail as lettre sends it.
///
/// # Errors
///
/// Fails for an address lettre does not take or a mail without a body.
pub fn message(email: &Email) -> laravel::Result<Message> {
    let mut builder = Message::builder().from(mailbox(email.from())?).subject(email.subject());
    for address in email.to() {
        builder = builder.to(mailbox(address)?);
    }
    for address in email.cc() {
        builder = builder.cc(mailbox(address)?);
    }
    for address in email.bcc() {
        builder = builder.bcc(mailbox(address)?);
    }
    for address in email.reply_to() {
        builder = builder.reply_to(mailbox(address)?);
    }
    let built = match (email.text(), email.html()) {
        (Some(text), Some(html)) => {
            builder.multipart(MultiPart::alternative_plain_html(text.to_owned(), html.to_owned()))
        }
        (None, Some(html)) => builder.singlepart(SinglePart::html(html.to_owned())),
        (Some(text), None) => builder.singlepart(SinglePart::plain(text.to_owned())),
        (None, None) => return Err(laravel::Error::msg("Mail ohne Inhalt")),
    };
    built.map_err(|error| laravel::Error::msg(error.to_string()))
}

impl Transport for SmtpTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let message = message(email)?;
        self.mailer
            .send(message)
            .await
            .map_err(|error| laravel::Error::msg(error.to_string()))?;
        Ok(SentMessage::new(email.id()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(encryption: &str, port: Option<&str>) -> Smtp {
        Smtp {
            host: "mail.example.org".to_owned(),
            port: port.map(str::to_owned),
            username: Some("polis".to_owned()),
            password: Some("geheim".to_owned()),
            encryption: encryption.to_owned(),
        }
    }

    #[test]
    fn the_encryption_and_the_port_are_checked() {
        assert!(SmtpTransport::new(&settings("tls", None)).is_ok());
        assert!(SmtpTransport::new(&settings("starttls", Some("2525"))).is_ok());
        assert!(SmtpTransport::new(&settings("none", Some(" "))).is_ok());
        assert!(SmtpTransport::new(&settings("ssl", None)).is_err());
        assert!(SmtpTransport::new(&settings("tls", Some("abc"))).is_err());
    }

    #[test]
    fn a_mailbox_keeps_name_and_address() {
        let address = Address::new("mara@example.org").with_name("Mara");
        let boxed = mailbox(&address).expect("a mailbox");
        assert_eq!(boxed.to_string(), "Mara <mara@example.org>");
        assert!(mailbox(&Address::new("kein-at")).is_err());
    }
}
