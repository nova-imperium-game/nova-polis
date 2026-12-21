//! Login with email and password, links by mail and the second factor
//! (issue #169, okf/architecture/accounts.md). The handlers live in
//! `http::handlers::{login, signup, password, factor}`.

pub mod factors;
pub mod links;
pub mod totp;

use laravel::rate_limit::{self, Limit, TooManyAttempts};
use polis_core::Param;
use sha2::{Digest, Sha256};

use crate::config::polis::polis;
use crate::game::{self, audit};
use crate::models::User;

/// An address as it is stored: trimmed and in lower case, so the unique
/// index of `users.email` holds regardless of how it was typed.
#[must_use]
pub fn normalize_email(address: &str) -> String {
    address.trim().to_lowercase()
}

/// What is wrong with a new password, if anything. Bcrypt reads at most 72
/// bytes (`account.password_max_bytes`); a longer one would be cut silently,
/// so it is refused.
#[must_use]
pub fn password_problem(password: &str, confirmation: &str, min_chars: i64, max_bytes: i64) -> Option<String> {
    let chars = i64::try_from(password.chars().count()).unwrap_or(i64::MAX);
    if chars < min_chars {
        return Some(format!("Das Passwort braucht mindestens {min_chars} Zeichen"));
    }
    if i64::try_from(password.len()).unwrap_or(i64::MAX) > max_bytes {
        return Some(format!(
            "Das Passwort darf höchstens {max_bytes} Bytes lang sein (Umlaute zählen doppelt)"
        ));
    }
    if password != confirmation {
        return Some("Die Wiederholung stimmt nicht mit dem Passwort überein".to_owned());
    }
    None
}

/// A fresh random token for a link or a secret: two UUIDs v4, 244 random bits.
#[must_use]
pub fn fresh_token() -> String {
    format!("{}{}", laravel::str::uuid().simple(), laravel::str::uuid().simple())
}

/// The SHA-256 of a token as hex: links and recovery codes are stored only so.
#[must_use]
pub fn digest(token: &str) -> String {
    hex::encode(Sha256::digest(token.trim().as_bytes()))
}

/// The wall time now in ms (follows the test clock).
#[must_use]
pub fn now_ms() -> i64 {
    laravel::now().timestamp().as_millisecond()
}

/// The base of the site an account uses: the administration site for
/// admins and game masters, the game for players.
#[must_use]
pub fn site_for(user: &User) -> String {
    let game = laravel::config().app.url.clone();
    let base = if user.needs_second_factor() {
        polis()
            .admin_url
            .clone()
            .filter(|address| !address.trim().is_empty())
            .unwrap_or(game)
    } else {
        game
    };
    base.trim_end_matches('/').to_owned()
}

/// The wall time in ms when `span` from now has passed.
///
/// # Errors
///
/// Fails for a span beyond the range of time.
pub fn later_ms(span: laravel::time::Span) -> laravel::Result<i64> {
    let moment = laravel::now().timestamp().checked_add(span)?;
    Ok(moment.as_millisecond())
}

/// The numbers of the login: those of the newest running round, else the defaults.
#[derive(Clone, Debug)]
pub struct Numbers {
    /// The newest running round, if any.
    pub round: Option<i64>,
    values: Vec<i64>,
}

impl Numbers {
    const PARAMS: &[Param] = &[
        Param::AccountSelfSignup,
        Param::AccountInviteHours,
        Param::AccountResetMinutes,
        Param::AccountVerifyHours,
        Param::AccountPasswordMinChars,
        Param::AccountLoginFailuresPerMinute,
        Param::AccountCodeFailuresPerMinute,
        Param::AccountCodeFailuresPerHour,
        Param::AccountMailsPerHour,
        Param::AccountPendingMinutes,
        Param::AccountRecoveryCodes,
        Param::AccountCodeSkewSteps,
        Param::AccountPasswordMaxBytes,
    ];

    /// The numbers now.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    pub async fn current() -> laravel::Result<Self> {
        let round = game::newest_running().await?;
        let values = Self::PARAMS
            .iter()
            .map(|param| round.as_ref().map_or(param.spec().default, |round| round.value(*param)))
            .collect();
        Ok(Self {
            round: round.map(|round| round.id),
            values,
        })
    }

    /// The value of an account number.
    #[must_use]
    pub fn value(&self, param: Param) -> i64 {
        Self::PARAMS
            .iter()
            .position(|known| *known == param)
            .map_or(param.spec().default, |index| self.values[index])
    }

    /// The same number as `u32` for a rate limit (at least one).
    #[must_use]
    pub fn limit(&self, param: Param) -> u32 {
        u32::try_from(self.value(param)).unwrap_or(u32::MAX).max(1)
    }
}

/// The limits on wrong codes of the second factor of one account: per
/// minute, and per hour so a leaked password does not let anyone try codes
/// for days (nacht-review 2026-12-18).
#[derive(Clone, Debug)]
pub struct CodeThrottle {
    keys: Vec<(String, Limit)>,
}

impl CodeThrottle {
    /// The limits of the account `user_id` with the numbers now.
    #[must_use]
    pub fn for_account(numbers: &Numbers, user_id: u64) -> Self {
        Self {
            keys: vec![
                (
                    format!("code:{user_id}"),
                    Limit::per_minute(numbers.limit(Param::AccountCodeFailuresPerMinute)),
                ),
                (
                    format!("code-hour:{user_id}"),
                    Limit::per_hour(numbers.limit(Param::AccountCodeFailuresPerHour)),
                ),
            ],
        }
    }

    /// Whether another code may be tried.
    ///
    /// # Errors
    ///
    /// The first limit that is used up; fails when the store does.
    pub async fn check(&self) -> laravel::Result<Result<(), TooManyAttempts>> {
        for (name, limit) in &self.keys {
            if let Err(full) = rate_limit::check(name, *limit).await? {
                return Ok(Err(full));
            }
        }
        Ok(Ok(()))
    }

    /// Counts a wrong code against both limits.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    pub async fn count_wrong(&self) -> laravel::Result<()> {
        for (name, limit) in &self.keys {
            rate_limit::hit(name, *limit).await?;
        }
        Ok(())
    }

    /// Forgets the wrong codes after a right one.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    pub async fn clear(&self) -> laravel::Result<()> {
        for (name, _) in &self.keys {
            rate_limit::clear(name).await?;
        }
        Ok(())
    }
}

/// Logs a step of an account in the audit of its round (every account has
/// a round today; one without would not be logged).
///
/// # Errors
///
/// Fails when the store does.
pub async fn record(user: &User, action: &str, detail: &str) -> laravel::Result<()> {
    match user.round_id {
        Some(round) => audit::record(round, user, action, &user.email, detail).await,
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A password made at run time (no secret in the source).
    fn sample(length: usize) -> String {
        fresh_token().chars().take(length).collect()
    }

    #[test]
    fn an_address_is_stored_trimmed_and_in_lower_case() {
        assert_eq!(normalize_email("  Mara@Example.ORG "), "mara@example.org");
    }

    #[test]
    fn a_password_needs_length_fits_bcrypt_and_matches() {
        let short = sample(4);
        assert!(password_problem(&short, &short, 12, 72).is_some());
        let twelve = format!("{}ö", sample(11));
        assert!(
            password_problem(&twelve, &twelve, 12, 72).is_none(),
            "characters, not bytes"
        );
        let long = "ä".repeat(37);
        assert!(password_problem(&long, &long, 12, 72).is_some(), "74 bytes");
        let fits = "a".repeat(72);
        assert!(password_problem(&fits, &fits, 12, 72).is_none());
        assert!(password_problem(&sample(21), &sample(21), 12, 72).is_some());
        let exact = "a".repeat(12);
        assert!(
            password_problem(&exact, &exact, 12, 72).is_none(),
            "the minimum itself is enough"
        );
    }

    #[test]
    fn tokens_are_fresh_and_stored_as_digests() {
        let token = fresh_token();
        assert_ne!(token, fresh_token());
        assert_eq!(token.len(), 64);
        assert_eq!(digest(&token), digest(&format!(" {token} ")));
        assert_ne!(digest(&token), token);
        assert_eq!(digest("abc").len(), 64);
    }
}
