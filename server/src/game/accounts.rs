//! Accounts of a round. A player gets an account from an invitation of the
//! admin: a name and a login link; the first visit takes the seat under that
//! name. The first admin of a round comes from the console command
//! `polis:start` (okf/architecture/first-slice.md, „Accounts“).

use laravel::db;
use laravel::model::create;
use serde::Serialize;

use crate::models::{ROLE_PLAYER, User};

/// Makes an account of `round` with a fresh login link.
///
/// # Errors
///
/// Fails when the store does.
pub async fn open(round: i64, name: &str, role: &str, invited: Option<&str>) -> laravel::Result<User> {
    let token = laravel::str::uuid().to_string();
    let email = format!("{token}@accounts.invalid");
    let password = laravel::str::uuid().to_string();
    let user = create!(User {
        name: name,
        email: &email,
        password: &password,
        role: role,
        round_id: round,
        invited_name: invited.map(str::to_owned),
        login_token: &token,
    })
    .await?;
    Ok(user)
}

/// The login link of an account, relative to the site.
#[must_use]
pub fn link(user: &User) -> String {
    format!("/anmelden/{}", user.login_token.clone().unwrap_or_default())
}

/// An invitation as the admin sees it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Invitation {
    /// The account.
    pub id: i64,
    /// The name the player was invited under.
    pub name: String,
    /// The login link.
    pub link: String,
    /// The seat, once the player joined.
    pub seat: Option<i64>,
}

/// The invitations of a round, newest first.
///
/// # Errors
///
/// Fails when the store does.
pub async fn invitations(round: i64) -> laravel::Result<Vec<Invitation>> {
    let role = ROLE_PLAYER;
    let records = db::query!(
        "SELECT id, invited_name, login_token, seat FROM users
         WHERE round_id = {round} AND role = {role} AND invited_name IS NOT NULL ORDER BY id DESC"
    )
    .select()
    .await?;
    records
        .into_iter()
        .map(|record| {
            let token: Option<String> = record.try_get("login_token")?;
            Ok(Invitation {
                id: record.try_get("id")?,
                name: record.try_get::<Option<String>>("invited_name")?.unwrap_or_default(),
                link: format!("/anmelden/{}", token.unwrap_or_default()),
                seat: record.try_get("seat")?,
            })
        })
        .collect()
}

/// Deletes an account: the cases it is part of close (fewer than two living
/// accounts), its marks and contacts go with it.
///
/// # Errors
///
/// Fails when the store does.
pub async fn delete(account: u64) -> laravel::Result<()> {
    let account = i64::try_from(account).unwrap_or(i64::MAX);
    let moment = laravel::now().timestamp().as_millisecond();
    db::transaction(async |transaction| {
        db::query!(
            transaction,
            "UPDATE account_cases SET closed_ms = {moment}
             WHERE closed_ms IS NULL AND (account_a = {account} OR account_b = {account})"
        )
        .update()
        .await?;
        db::query!(transaction, "DELETE FROM users WHERE id = {account}")
            .update()
            .await?;
        Ok(())
    })
    .await
}
