//! The second factor: an authenticator app (TOTP) with one-time recovery
//! codes. Admins and game masters must have one, players may (issue #169).
//! The secret is stored encrypted with the application key; a step is
//! accepted once (RFC 6238, 5.2).

use laravel::{crypt, db};

use super::{digest, now_ms, totp};
use crate::models::User;

/// The kind of an authenticator app.
pub const KIND_TOTP: &str = "totp";

/// The secret being set up for `user`: the unconfirmed one, or a fresh one.
///
/// # Errors
///
/// Fails when the store or the encryption does.
pub async fn pending_secret(user: &User) -> laravel::Result<String> {
    let user_id = user.id;
    let kind = KIND_TOTP;
    let record = db::query!(
        "SELECT secret FROM second_factors
         WHERE user_id = {user_id} AND kind = {kind} AND confirmed_ms IS NULL ORDER BY id DESC"
    )
    .select_one()
    .await?;
    if let Some(record) = record {
        let sealed: String = record.try_get("secret")?;
        return crypt::decrypt_string(&sealed);
    }
    let secret = totp::fresh_secret();
    let sealed = crypt::encrypt_string(&secret)?;
    db::query!(
        "INSERT INTO second_factors (user_id, kind, secret, created_at, updated_at)
         VALUES ({user_id}, {kind}, {sealed}, now(), now())"
    )
    .insert()
    .await?;
    Ok(secret)
}

/// Confirms the secret being set up with a code of the app. On success the
/// account has a second factor from now on.
///
/// # Errors
///
/// Fails when the store or the encryption does.
pub async fn confirm(user: &User, entered: &str, skew: i64) -> laravel::Result<bool> {
    let user_id = user.id;
    let kind = KIND_TOTP;
    let record = db::query!(
        "SELECT id, secret FROM second_factors
         WHERE user_id = {user_id} AND kind = {kind} AND confirmed_ms IS NULL ORDER BY id DESC"
    )
    .select_one()
    .await?;
    let Some(record) = record else {
        return Ok(false);
    };
    let id: i64 = record.try_get("id")?;
    let secret = crypt::decrypt_string(&record.try_get::<String>("secret")?)?;
    let Some(step) = totp::step_of(&secret, entered, seconds_now(), skew) else {
        return Ok(false);
    };
    let moment = now_ms();
    let stamp = laravel::now();
    db::transaction(async |transaction| {
        db::query!(
            transaction,
            "UPDATE second_factors SET confirmed_ms = {moment}, last_step = {step}, updated_at = now() WHERE id = {id}"
        )
        .update()
        .await?;
        db::query!(
            transaction,
            "DELETE FROM second_factors WHERE user_id = {user_id} AND confirmed_ms IS NULL"
        )
        .delete()
        .await?;
        db::query!(
            transaction,
            "UPDATE users SET second_factor_at = {stamp} WHERE id = {user_id}"
        )
        .update()
        .await?;
        Ok(())
    })
    .await?;
    Ok(true)
}

/// Checks a code of the app at login. A step already used is refused.
///
/// # Errors
///
/// Fails when the store or the encryption does.
pub async fn verify(user: &User, entered: &str, skew: i64) -> laravel::Result<bool> {
    let user_id = user.id;
    let kind = KIND_TOTP;
    let records = db::query!(
        "SELECT id, secret, last_step FROM second_factors
         WHERE user_id = {user_id} AND kind = {kind} AND confirmed_ms IS NOT NULL"
    )
    .select()
    .await?;
    for record in records {
        let id: i64 = record.try_get("id")?;
        let last: Option<i64> = record.try_get("last_step")?;
        let secret = crypt::decrypt_string(&record.try_get::<String>("secret")?)?;
        let Some(step) = totp::step_of(&secret, entered, seconds_now(), skew) else {
            continue;
        };
        if last.is_some_and(|last| step <= last) {
            continue;
        }
        let taken = db::query!(
            "UPDATE second_factors SET last_step = {step}, updated_at = now()
             WHERE id = {id} AND (last_step IS NULL OR last_step < {step})"
        )
        .update()
        .await?;
        if taken > 0 {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Makes `count` new recovery codes for `user`; the old ones stop working.
/// Returns the codes (shown once).
///
/// # Errors
///
/// Fails when the store does.
pub async fn issue_recovery(user: &User, count: i64) -> laravel::Result<Vec<String>> {
    let user_id = user.id;
    let codes: Vec<String> = (0..count).map(|_| laravel::str::uuid().to_string()).collect();
    let hashes: Vec<String> = codes.iter().map(|code| digest(code)).collect();
    db::transaction(async |transaction| {
        db::query!(transaction, "DELETE FROM recovery_codes WHERE user_id = {user_id}")
            .delete()
            .await?;
        for hash in &hashes {
            db::query!(
                transaction,
                "INSERT INTO recovery_codes (user_id, code_hash, created_at, updated_at)
                 VALUES ({user_id}, {hash}, now(), now())"
            )
            .insert()
            .await?;
        }
        Ok(())
    })
    .await?;
    Ok(codes)
}

/// Uses up a recovery code. Returns whether it was a valid unused one.
///
/// # Errors
///
/// Fails when the store does.
pub async fn use_recovery(user: &User, entered: &str) -> laravel::Result<bool> {
    let user_id = user.id;
    let hash = digest(&entered.to_lowercase());
    let moment = now_ms();
    let taken = db::query!(
        "UPDATE recovery_codes SET used_ms = {moment}, updated_at = now()
         WHERE user_id = {user_id} AND code_hash = {hash} AND used_ms IS NULL"
    )
    .update()
    .await?;
    Ok(taken > 0)
}

/// Removes every second factor and recovery code of `user` (the admin's
/// reset after a loss). An admin or game master sets one up at the next login.
///
/// # Errors
///
/// Fails when the store does.
pub async fn reset(user: &User) -> laravel::Result<()> {
    let user_id = user.id;
    db::transaction(async |transaction| {
        db::query!(transaction, "DELETE FROM second_factors WHERE user_id = {user_id}")
            .delete()
            .await?;
        db::query!(transaction, "DELETE FROM recovery_codes WHERE user_id = {user_id}")
            .delete()
            .await?;
        db::query!(
            transaction,
            "UPDATE users SET second_factor_at = NULL WHERE id = {user_id}"
        )
        .update()
        .await?;
        Ok(())
    })
    .await
}

fn seconds_now() -> i64 {
    laravel::now().timestamp().as_second()
}
