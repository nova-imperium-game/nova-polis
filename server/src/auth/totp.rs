//! Time-based one-time codes (RFC 6238) as authenticator apps make them:
//! SHA-1, six digits, steps of 30 seconds, the defaults of `totp-rs`.

use qrcode::QrCode;
use qrcode::render::svg;
use totp_rs::{Builder, Secret, Totp};

/// The issuer an app shows beside the code.
pub const ISSUER: &str = "Nova Polis";

/// A fresh secret in Base32, as an app takes it: 32 random bytes.
#[must_use]
pub fn fresh_secret() -> String {
    let bytes: Vec<u8> = [laravel::str::uuid(), laravel::str::uuid()]
        .iter()
        .flat_map(|uuid| *uuid.as_bytes())
        .collect();
    Secret::from(bytes).to_base32()
}

fn totp(secret: &str, skew: i64, account: &str) -> Option<Totp> {
    let bytes = Secret::try_from_base32(secret).ok()?;
    Builder::new()
        .with_secret(bytes)
        .with_skew(u16::try_from(skew).ok()?)
        .with_account_name(account)
        .with_issuer(Some(ISSUER))
        .build()
        .ok()
}

/// The code of `secret` at the Unix time `seconds`.
#[must_use]
pub fn code(secret: &str, seconds: i64) -> Option<String> {
    let totp = totp(secret, 0, "")?;
    Some(totp.generate(u64::try_from(seconds).ok()?).to_string())
}

/// The step a code belongs to, if it fits `secret` at `seconds` within
/// `skew` steps either way. Spaces in the code are ignored.
#[must_use]
pub fn step_of(secret: &str, entered: &str, seconds: i64, skew: i64) -> Option<i64> {
    let totp = totp(secret, skew, "")?;
    let cleaned: String = entered.chars().filter(|sign| !sign.is_whitespace()).collect();
    let step = totp.check(&cleaned, u64::try_from(seconds).ok()?)?;
    i64::try_from(step).ok()
}

/// The `otpauth://` link an app reads from the QR code.
#[must_use]
pub fn app_link(secret: &str, account: &str) -> Option<String> {
    totp(secret, 0, account)?.to_url().ok()
}

/// The QR code of the link as SVG.
#[must_use]
pub fn qr_svg(link: &str) -> Option<String> {
    let code = QrCode::new(link.as_bytes()).ok()?;
    Some(code.render::<svg::Color<'_>>().build())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 6238, appendix B: the SHA-1 secret „12345678901234567890“.
    const RFC_SECRET: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";

    #[test]
    fn the_codes_of_the_rfc_come_out() {
        assert_eq!(code(RFC_SECRET, 59).as_deref(), Some("287082"));
        assert_eq!(code(RFC_SECRET, 1_111_111_109).as_deref(), Some("081804"));
        assert_eq!(code(RFC_SECRET, 2_000_000_000).as_deref(), Some("279037"));
    }

    #[test]
    fn a_code_fits_its_step_and_the_skew_only() {
        let now = 1_111_111_109;
        let current = code(RFC_SECRET, now).expect("a code");
        assert_eq!(step_of(RFC_SECRET, &current, now, 0), Some(now / 30));
        assert_eq!(step_of(RFC_SECRET, &current, now + 30, 1), Some(now / 30));
        assert_eq!(step_of(RFC_SECRET, &current, now + 30, 0), None);
        assert_eq!(step_of(RFC_SECRET, &current, now + 90, 1), None);
        assert_eq!(step_of(RFC_SECRET, "081 804", now, 0), Some(now / 30));
        assert_eq!(step_of(RFC_SECRET, "000000", now, 1), None);
        assert_eq!(step_of("kein base32!", &current, now, 1), None);
    }

    #[test]
    fn a_fresh_secret_works_and_differs() {
        let secret = fresh_secret();
        assert_ne!(secret, fresh_secret());
        let current = code(&secret, 1_000_000).expect("a code");
        assert_eq!(current.len(), 6);
        assert!(step_of(&secret, &current, 1_000_000, 0).is_some());
    }

    #[test]
    fn the_link_and_the_qr_code_name_the_account() {
        let link = app_link(RFC_SECRET, "mara@example.org").expect("a link");
        assert!(link.starts_with("otpauth://totp/Nova%20Polis:mara%40example.org?"));
        assert!(link.contains(&format!("secret={RFC_SECRET}")));
        let svg = qr_svg(&link).expect("a QR code");
        assert!(svg.contains("<svg"));
    }
}
