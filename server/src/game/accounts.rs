//! Accounts of a round. An account has a unique email address (stored in
//! lower case) and a password. A player gets one by an invitation of the
//! admin (a mail with a link that sets the password) or, when the admin
//! opened it, by signing up; the first login takes the seat under the
//! invited name. The first admin of a round comes from `polis:start`
//! (okf/architecture/accounts.md, issue #169).

use laravel::db;
use laravel::model::create;
use serde::Serialize;

use crate::auth::{fresh_token, links, normalize_email, now_ms};
use crate::models::{ROLE_GM, ROLE_PLAYER, User};

/// The refusal of an address that an account already uses.
pub const ADDRESS_TAKEN: &str = "Diese E-Mail-Adresse nutzt schon ein Konto";

/// The account that uses `address`, in any round.
///
/// # Errors
///
/// Fails when the store does.
pub async fn by_address(address: &str) -> laravel::Result<Option<User>> {
    User::query()
        .filter(User::email.eq(normalize_email(address)))
        .first()
        .await
}

/// Makes an account of `round` at `address` with a password nobody knows;
/// the link of the invitation or the sign-up sets the real one. An address
/// in use is refused with [`ADDRESS_TAKEN`].
///
/// # Errors
///
/// Fails when the store does.
pub async fn open(
    round: i64,
    name: &str,
    address: &str,
    role: &str,
    invited: Option<&str>,
) -> laravel::Result<Result<User, String>> {
    let email = normalize_email(address);
    if by_address(&email).await?.is_some() {
        return Ok(Err(ADDRESS_TAKEN.to_owned()));
    }
    let password = fresh_token();
    let user = create!(User {
        name: name,
        email: &email,
        password: &password,
        role: role,
        round_id: round,
        invited_name: invited.map(str::to_owned),
    })
    .await?;
    Ok(Ok(user))
}

/// Makes an account for the test seeds: a placeholder address, a login link
/// that works only where seeding is on, and for an admin or game master a
/// second factor marked as set up, so the seeded account gets in.
///
/// # Errors
///
/// Fails when the store does.
pub async fn seeded(round: i64, name: &str, role: &str, invited: Option<&str>) -> laravel::Result<User> {
    let token = laravel::str::uuid().to_string();
    let email = format!("{token}@accounts.invalid");
    let password = fresh_token();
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
    if user.needs_second_factor() {
        let id = user.id;
        let stamp = laravel::now();
        db::query!("UPDATE users SET second_factor_at = {stamp}, email_verified_at = {stamp} WHERE id = {id}")
            .update()
            .await?;
        return User::query()
            .filter(User::id.eq(id))
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg("no account"));
    }
    Ok(user)
}

/// The login link of a seeded account, relative to the site.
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
    /// The address.
    pub email: String,
    /// `offen` (link valid), `abgelaufen` (link expired, password not set) or `aktiv`.
    pub state: String,
    /// Whether the account has a second factor.
    pub second_factor: bool,
    /// The seat, once the player joined.
    pub seat: Option<i64>,
    /// `spieler` or `gm`.
    pub role: String,
}

/// The invitations of a round, players and game masters, newest first.
///
/// # Errors
///
/// Fails when the store does.
pub async fn invitations(round: i64) -> laravel::Result<Vec<Invitation>> {
    let player = ROLE_PLAYER;
    let master = ROLE_GM;
    let purpose = links::Purpose::Invite.word();
    let moment = now_ms();
    let records = db::query!(
        "SELECT id, invited_name, email, email_verified_at IS NOT NULL AS active,
                second_factor_at IS NOT NULL AS second_factor, seat, role,
                EXISTS (SELECT 1 FROM account_links WHERE account_links.user_id = users.id
                        AND purpose = {purpose} AND used_ms IS NULL AND expires_ms > {moment}) AS open
         FROM users
         WHERE round_id = {round} AND role IN ({player}, {master}) AND invited_name IS NOT NULL ORDER BY id DESC"
    )
    .select()
    .await?;
    records
        .into_iter()
        .map(|record| {
            let state = if record.try_get::<bool>("active")? {
                "aktiv"
            } else if record.try_get::<bool>("open")? {
                "offen"
            } else {
                "abgelaufen"
            };
            Ok(Invitation {
                id: record.try_get("id")?,
                name: record.try_get::<Option<String>>("invited_name")?.unwrap_or_default(),
                email: record.try_get("email")?,
                state: state.to_owned(),
                second_factor: record.try_get("second_factor")?,
                seat: record.try_get("seat")?,
                role: record.try_get("role")?,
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
