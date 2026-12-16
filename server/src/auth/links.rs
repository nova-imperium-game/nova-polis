//! The links sent by mail: an invitation sets the first password, a reset
//! sets a new one, a confirmation proves the address of a sign-up, a factor
//! link (with the password) leads to a new second factor after an admin reset. Only the
//! digest of a token is stored; a link works once and expires (issue #169).

use laravel::db;

use laravel::time::Span;

use super::{digest, fresh_token, later_ms, now_ms};

/// What a link is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// The first password of an invited account.
    Invite,
    /// A new password after „Passwort vergessen“.
    Reset,
    /// The address of a sign-up.
    Verify,
    /// A new second factor after the admin reset the old one.
    Factor,
}

impl Purpose {
    /// The word stored in `account_links.purpose`.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Purpose::Invite => "invite",
            Purpose::Reset => "reset",
            Purpose::Verify => "verify",
            Purpose::Factor => "factor",
        }
    }

    fn named(word: &str) -> Option<Self> {
        [Purpose::Invite, Purpose::Reset, Purpose::Verify, Purpose::Factor]
            .into_iter()
            .find(|purpose| purpose.word() == word)
    }
}

/// A link that still works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    /// The row.
    pub id: i64,
    /// The account.
    pub user_id: u64,
    /// What it is for.
    pub purpose: Purpose,
}

/// Makes a link for `user_id` that holds for `valid`; earlier unused links of
/// the same purpose stop working. Returns the token (shown once, in the mail).
///
/// # Errors
///
/// Fails when the store does.
pub async fn issue(user_id: u64, purpose: Purpose, valid: Span) -> laravel::Result<String> {
    let token = fresh_token();
    let hash = digest(&token);
    let word = purpose.word();
    let moment = now_ms();
    let expires = later_ms(valid)?;
    db::transaction(async |transaction| {
        db::query!(
            transaction,
            "UPDATE account_links SET used_ms = {moment}, updated_at = now()
             WHERE user_id = {user_id} AND purpose = {word} AND used_ms IS NULL"
        )
        .update()
        .await?;
        db::query!(
            transaction,
            "INSERT INTO account_links (user_id, purpose, token_hash, expires_ms, created_at, updated_at)
             VALUES ({user_id}, {word}, {hash}, {expires}, now(), now())"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await?;
    Ok(token)
}

/// The link of `token` if it is unused and not expired.
///
/// # Errors
///
/// Fails when the store does.
pub async fn find(token: &str) -> laravel::Result<Option<Link>> {
    let hash = digest(token);
    let moment = now_ms();
    let record = db::query!(
        "SELECT id, user_id, purpose FROM account_links
         WHERE token_hash = {hash} AND used_ms IS NULL AND expires_ms > {moment}"
    )
    .select_one()
    .await?;
    let Some(record) = record else {
        return Ok(None);
    };
    let word: String = record.try_get("purpose")?;
    Ok(Purpose::named(&word).map(|purpose| Link {
        id: record.try_get("id").unwrap_or_default(),
        user_id: record.try_get("user_id").unwrap_or_default(),
        purpose,
    }))
}

/// Uses a link up. Returns false when another request used it first.
///
/// # Errors
///
/// Fails when the store does.
pub async fn consume(link: &Link) -> laravel::Result<bool> {
    let id = link.id;
    let moment = now_ms();
    let changed = db::query!(
        "UPDATE account_links SET used_ms = {moment}, updated_at = now()
         WHERE id = {id} AND used_ms IS NULL"
    )
    .update()
    .await?;
    Ok(changed > 0)
}

/// Uses a link up and sets the password hash of its account in one
/// transaction, the address counting as confirmed (the mail reached it).
/// Returns false when another request used the link first.
///
/// # Errors
///
/// Fails when the store does.
pub async fn set_password(link: &Link, hash: &str) -> laravel::Result<bool> {
    let id = link.id;
    let user_id = link.user_id;
    let moment = now_ms();
    let stamp = laravel::now();
    db::transaction(async |transaction| {
        let changed = db::query!(
            transaction,
            "UPDATE account_links SET used_ms = {moment}, updated_at = now()
             WHERE id = {id} AND used_ms IS NULL"
        )
        .update()
        .await?;
        if changed == 0 {
            return Ok(false);
        }
        db::query!(
            transaction,
            "UPDATE users SET password = {hash}, email_verified_at = COALESCE(email_verified_at, {stamp}),
                    updated_at = now()
             WHERE id = {user_id}"
        )
        .update()
        .await?;
        Ok(true)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_purpose_reads_back_from_its_word() {
        for purpose in [Purpose::Invite, Purpose::Reset, Purpose::Verify] {
            assert_eq!(Purpose::named(purpose.word()), Some(purpose));
        }
        assert_eq!(Purpose::named("other"), None);
    }
}
